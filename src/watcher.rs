//! Windows 实时文件变更监听：基于 ReadDirectoryChangesW（overlapped I/O）解析
//! FILE_NOTIFY_INFORMATION 事件动作，分流处理：
//! - 纯删除事件：按路径直接执行索引 SQL 删除，不遍历来源目录树；
//! - 新增/改名/修改事件：防抖合并后调用 reconcile_source 批量写入（保留用户标签评分）。

use std::path::PathBuf;
use std::sync::mpsc;

use crate::scanner::WorkerEvent;

#[cfg(target_os = "windows")]
mod imp {
    use super::*;
    use std::collections::{HashMap, HashSet};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::{Duration, Instant};

    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{CreateFileW, ReadDirectoryChangesW};
    use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
    use windows_sys::Win32::System::Threading::{CreateEventW, ResetEvent, WaitForSingleObject};

    use crate::db::{open_conn, query_rules};
    use crate::scanner::{reconcile_source, remove_paths_from_index};

    struct SourcePending {
        first: Instant,
        last: Instant,
        /// 是否需要一次目录遍历（新增/改名/修改或解析异常时置 true）
        needs_walk: bool,
        /// 已收到的删除/旧名路径，可独立于目录遍历提前从索引删除
        removed_paths: HashSet<String>,
    }

    pub fn start(db_path: PathBuf, tx: mpsc::Sender<WorkerEvent>) {
        thread::Builder::new()
            .name("reelset-fs-watch-mgr".into())
            .spawn(move || manager_loop(db_path, tx))
            .ok();
    }

    fn record_events(
        dirty: &Arc<Mutex<HashMap<i64, SourcePending>>>,
        sid: i64,
        records: Vec<(u32, String)>,
        force_walk: bool,
    ) {
        if let Ok(mut map) = dirty.lock() {
            let now = Instant::now();
            let entry = map.entry(sid).or_insert_with(|| SourcePending {
                first: now,
                last: now,
                needs_walk: false,
                removed_paths: HashSet::new(),
            });
            entry.last = now;
            if force_walk {
                entry.needs_walk = true;
            }
            for (action, path) in records {
                match action {
                    2 | 4 => {
                        // 2 = FILE_ACTION_REMOVED, 4 = FILE_ACTION_RENAMED_OLD_NAME
                        entry.removed_paths.insert(path);
                    }
                    _ => {
                        // 1 = ADDED, 3 = MODIFIED, 5 = RENAMED_NEW_NAME
                        entry.needs_walk = true;
                    }
                }
            }
        }
    }

    fn manager_loop(db_path: PathBuf, tx: mpsc::Sender<WorkerEvent>) {
        let dirty: Arc<Mutex<HashMap<i64, SourcePending>>> = Arc::new(Mutex::new(HashMap::new()));
        let mut watchers: HashMap<i64, (String, Arc<AtomicBool>)> = HashMap::new();
        let conn = match open_conn(&db_path) {
            Ok(c) => c,
            Err(_) => return,
        };
        let mut last_sync_sources = Instant::now() - Duration::from_secs(10);

        loop {
            thread::sleep(Duration::from_millis(120));

            // 1. 每 1s 对齐监听来源列表（新来源自动监听、移除来源自动停线程）
            if last_sync_sources.elapsed() >= Duration::from_secs(1) {
                last_sync_sources = Instant::now();
                let mut alive: HashMap<i64, (String, bool)> = HashMap::new();
                if let Ok(mut stmt) = conn.prepare("SELECT id, path, subdirs FROM sources") {
                    if let Ok(rows) = stmt.query_map([], |r| {
                        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i32>(2)? != 0))
                    }) {
                        for row in rows.flatten() {
                            alive.insert(row.0, (row.1, row.2));
                        }
                    }
                }

                let to_stop: Vec<i64> = watchers
                    .keys()
                    .filter(|k| {
                        alive.get(k)
                            .map(|(p, _)| watchers.get(k).map(|(wp, _)| wp != p).unwrap_or(true))
                            .unwrap_or(true)
                    })
                    .copied()
                    .collect();
                for sid in to_stop {
                    if let Some((_, stop)) = watchers.remove(&sid) {
                        stop.store(true, Ordering::Relaxed);
                    }
                }

                for (sid, (path, subdirs)) in &alive {
                    if watchers.contains_key(sid) {
                        continue;
                    }
                    let root = PathBuf::from(path);
                    let sid_val = *sid;
                    if root.is_dir() {
                        let stop = Arc::new(AtomicBool::new(false));
                        let stop_c = stop.clone();
                        let dirty_c = dirty.clone();
                        let root_c = root.clone();
                        let subdirs_c = *subdirs;
                        thread::Builder::new()
                            .name(format!("reelset-watch-{sid_val}"))
                            .spawn(move || watch_one(sid_val, root_c, subdirs_c, stop_c, dirty_c))
                            .ok();
                        watchers.insert(*sid, (path.clone(), stop));
                    } else {
                        watchers.insert(*sid, (format!("__offline_root__:{path}"), Arc::new(AtomicBool::new(true))));
                    }
                }
            }

            // 2. 双通道防抖调度：纯删除走精准 SQL 删除（零目录遍历）；新增/修改走目录对账
            let now = Instant::now();
            let mut del_jobs: Vec<HashSet<String>> = Vec::new();
            let mut walk_ids: Vec<i64> = Vec::new();
            if let Ok(mut map) = dirty.lock() {
                let keys: Vec<i64> = map.keys().copied().collect();
                for sid in keys {
                    let del_due = map.get(&sid).map(|e| {
                        !e.removed_paths.is_empty()
                            && (now.duration_since(e.last) >= Duration::from_millis(150)
                                || now.duration_since(e.first) >= Duration::from_millis(500))
                    }).unwrap_or(false);
                    if del_due {
                        if let Some(entry) = map.get_mut(&sid) {
                            let paths = std::mem::take(&mut entry.removed_paths);
                            if !paths.is_empty() {
                                del_jobs.push(paths);
                            }
                        }
                    }
                    let walk_due = map.get(&sid).map(|e| {
                        e.needs_walk
                            && (now.duration_since(e.last) >= Duration::from_millis(600)
                                || now.duration_since(e.first) >= Duration::from_millis(2500))
                    }).unwrap_or(false);
                    if walk_due {
                        if let Some(mut entry) = map.remove(&sid) {
                            if !entry.removed_paths.is_empty() {
                                del_jobs.push(std::mem::take(&mut entry.removed_paths));
                            }
                            walk_ids.push(sid);
                        }
                    } else if del_due && map.get(&sid).map(|e| !e.needs_walk && e.removed_paths.is_empty()).unwrap_or(false) {
                        map.remove(&sid);
                    }
                }
            }

            let mut removed_total = 0usize;
            for batch in del_jobs {
                removed_total += remove_paths_from_index(&conn, &batch);
            }

            let mut walked = false;
            if !walk_ids.is_empty() {
                let rules = query_rules(&conn);
                let mut excls: Vec<String> = Vec::new();
                if let Ok(mut stmt) = conn.prepare("SELECT pattern FROM exclusions ORDER BY pattern") {
                    if let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(0)) {
                        for r in rows.flatten() {
                            excls.push(r);
                        }
                    }
                }
                for sid in walk_ids {
                    let row: Option<(String, bool)> = conn
                        .query_row("SELECT path, subdirs FROM sources WHERE id=?1", rusqlite::params![sid], |r| {
                            Ok((r.get::<_, String>(0)?, r.get::<_, i32>(1)? != 0))
                        })
                        .ok();
                    if let Some((path, subdirs)) = row {
                        let root = PathBuf::from(&path);
                        if root.is_dir() {
                            let stats = reconcile_source(&conn, sid, &root, subdirs, &rules, &excls);
                            removed_total += stats.removed;
                            walked = true;
                        }
                    }
                }
            }

            if walked || removed_total > 0 {
                let _ = tx.send(WorkerEvent::FsChanged { removed: removed_total });
            }
        }
    }

    fn parse_notify_records(buf: &[u64], byte_len: usize, root: &Path) -> (Vec<(u32, String)>, bool) {
        let mut out = Vec::new();
        let mut off = 0usize;
        unsafe {
            while off + 12 <= byte_len {
                let base = buf.as_ptr() as *const u8;
                let next_off = (base.add(off) as *const u32).read_unaligned() as usize;
                let action = (base.add(off + 4) as *const u32).read_unaligned();
                let name_bytes = (base.add(off + 8) as *const u32).read_unaligned() as usize;
                if name_bytes % 2 != 0 || off + 12 + name_bytes > byte_len {
                    return (out, false);
                }
                let ptr = base.add(off + 12) as *const u16;
                let slice = std::slice::from_raw_parts(ptr, name_bytes / 2);
                let rel = String::from_utf16_lossy(slice);
                if !rel.is_empty() {
                    out.push((action, root.join(rel).to_string_lossy().to_string()));
                }
                if next_off == 0 {
                    return (out, true);
                }
                if next_off < 12 {
                    return (out, false);
                }
                off += next_off;
            }
        }
        (out, false)
    }

    fn watch_one(
        sid: i64,
        root: PathBuf,
        subdirs: bool,
        stop: Arc<AtomicBool>,
        dirty: Arc<Mutex<HashMap<i64, SourcePending>>>,
    ) {
        let wide: Vec<u16> = root
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();

        const GENERIC_READ: u32 = 0x8000_0000;
        const SHARE_ALL: u32 = 0x0000_0007;
        const OPEN_EXISTING: u32 = 3;
        const FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        const FLAG_OVERLAPPED: u32 = 0x4000_0000;
        const NOTIFY_FILTER: u32 = 0x01 | 0x02 | 0x04 | 0x08 | 0x10 | 0x40;
        const ERROR_IO_PENDING: u32 = 997;
        const WAIT_TIMEOUT: u32 = 258;
        const WAIT_FAILED: u32 = 0xFFFF_FFFF;

        while !stop.load(Ordering::Relaxed) {
            let h_dir: HANDLE = unsafe {
                CreateFileW(
                    wide.as_ptr(),
                    GENERIC_READ,
                    SHARE_ALL,
                    std::ptr::null(),
                    OPEN_EXISTING,
                    FLAG_BACKUP_SEMANTICS | FLAG_OVERLAPPED,
                    std::ptr::null_mut(),
                )
            };
            if h_dir.is_null() || h_dir == INVALID_HANDLE_VALUE {
                sleep_interruptible(&stop, Duration::from_millis(1500));
                continue;
            }

            let ev: HANDLE = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
            if ev.is_null() || ev == INVALID_HANDLE_VALUE {
                unsafe { CloseHandle(h_dir) };
                sleep_interruptible(&stop, Duration::from_millis(1000));
                continue;
            }

            let mut buf: Vec<u64> = vec![0u64; 2048];
            let mut io_broken = false;

            while !stop.load(Ordering::Relaxed) {
                unsafe { ResetEvent(ev) };
                let mut ov: OVERLAPPED = unsafe { std::mem::zeroed() };
                ov.hEvent = ev;

                let ok = unsafe {
                    ReadDirectoryChangesW(
                        h_dir,
                        buf.as_mut_ptr() as *mut core::ffi::c_void,
                        (buf.len() * 8) as u32,
                        if subdirs { 1 } else { 0 },
                        NOTIFY_FILTER,
                        std::ptr::null_mut(),
                        &mut ov,
                        None,
                    )
                };

                if ok == 0 {
                    let err = unsafe { GetLastError() };
                    if err != ERROR_IO_PENDING {
                        io_broken = true;
                        break;
                    }
                }

                let w = unsafe { WaitForSingleObject(ev, 800) };
                if stop.load(Ordering::Relaxed) {
                    unsafe { CancelIoEx(h_dir, &mut ov) };
                    break;
                }
                if w == WAIT_TIMEOUT {
                    unsafe { CancelIoEx(h_dir, &mut ov) };
                    unsafe { WaitForSingleObject(ev, 200) };
                    continue;
                }
                if w == WAIT_FAILED {
                    unsafe { CancelIoEx(h_dir, &mut ov) };
                    io_broken = true;
                    break;
                }

                let mut transferred: u32 = 0;
                let got = unsafe { GetOverlappedResult(h_dir, &ov, &mut transferred, 0) };
                if got != 0 && transferred > 0 {
                    let (records, complete) = parse_notify_records(&buf, transferred as usize, &root);
                    record_events(&dirty, sid, records, !complete);
                } else {
                    record_events(&dirty, sid, Vec::new(), true);
                }
            }

            unsafe {
                CancelIoEx(h_dir, std::ptr::null());
                CloseHandle(ev);
                CloseHandle(h_dir);
            }

            if io_broken {
                sleep_interruptible(&stop, Duration::from_millis(1500));
            }
        }
    }

    fn sleep_interruptible(stop: &AtomicBool, dur: Duration) {
        let mut left = dur.as_millis() as u64;
        while left > 0 && !stop.load(Ordering::Relaxed) {
            let step = left.min(100);
            thread::sleep(Duration::from_millis(step));
            left -= step;
        }
    }
}

#[cfg(target_os = "windows")]
pub fn start_fs_watcher(db_path: PathBuf, tx: mpsc::Sender<WorkerEvent>) {
    imp::start(db_path, tx);
}

#[cfg(not(target_os = "windows"))]
pub fn start_fs_watcher(_db_path: PathBuf, _tx: mpsc::Sender<WorkerEvent>) {
    // 非 Windows 平台暂未接入原生目录监听，手动重新扫描同样支持完整索引对账
}
