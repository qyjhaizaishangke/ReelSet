use std::collections::HashMap;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, params};

use crate::db::open_conn;
use crate::model::{DupeFile, DupeGroup, RuleConfig, TaskSnapshot};

#[derive(Clone, Debug)]
pub enum WorkerEvent {
    Progress(TaskSnapshot),
    ScanDone { title: String, summary: String, cancelled: bool, found: usize },
    DupeDone(Vec<DupeGroup>),
    /// 文件系统实时监听触发的索引同步完成
    FsChanged { removed: usize },
}

pub struct ActiveTask {
    pub cancel: Arc<AtomicBool>,
    pub pause: Arc<AtomicBool>,
}

/// 目录扫描后台任务：两遍式遍历（预计数 + 事务入库），非破坏式只读文件。
pub fn start_scan(
    db_path: PathBuf,
    source_ids: Option<Vec<i64>>,
    custom_name: Option<String>,
    rules: Vec<RuleConfig>,
    exclusions: Vec<String>,
    task: ActiveTask,
    tx: mpsc::Sender<WorkerEvent>,
) -> bool {
    let conn = match open_conn(&db_path) {
        Ok(c) => c,
        Err(e) => {
            let _ = tx.send(WorkerEvent::ScanDone {
                title: "扫描失败".into(),
                summary: format!("无法打开索引库：{e}"),
                cancelled: true,
                found: 0,
            });
            return false;
        }
    };
    let sources: Vec<(i64, String, String, bool, bool)> = {
        let mut sql = String::from("SELECT id, name, path, enabled, subdirs FROM sources WHERE 1=1");
        let mut params_vec: Vec<String> = Vec::new();
        if let Some(ids) = &source_ids {
            if ids.is_empty() {
                return false;
            }
            sql.push_str(" AND id IN (");
            for (i, id) in ids.iter().enumerate() {
                if i > 0 { sql.push(' '); sql.push(','); sql.push(' '); }
                sql.push_str(&format!("?{id}"));
                params_vec.push(id.to_string());
            }
            let _ = params_vec;
            sql.push(')');
            // 参数占位直接用安全整数拼接（id 均来自数据库 i64）
            sql = String::from("SELECT id, name, path, enabled, subdirs FROM sources WHERE id IN (");
            sql.push_str(&ids.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(","));
            sql.push(')');
        } else {
            sql.push_str(" AND enabled=1");
        }
        sql.push_str(" ORDER BY id");
        let refs: Vec<&dyn rusqlite::ToSql> = Vec::new();
        let _ = refs;
        let mut stmt = match conn.prepare(&sql) {
            Ok(s) => s,
            Err(_) => return false,
        };
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i32>(3)? != 0,
                r.get::<_, i32>(4)? != 0,
            ))
        });
        match rows {
            Ok(it) => it.filter_map(|x| x.ok()).collect(),
            Err(_) => Vec::new(),
        }
    };
    let mut per_source_excls: Vec<Vec<String>> = Vec::new();
    for (sid, _, _, _, _) in &sources {
        let mut list = exclusions.clone();
        if let Ok(extra) = conn.query_row(
            "SELECT value FROM settings WHERE key=?1",
            params![format!("src_excl_{}", sid)],
            |r| r.get::<_, String>(0),
        ) {
            for piece in extra.split(|c: char| c == '\n' || c == '\r' || c == ',' || c == ';' || c == '，') {
                let t = piece.trim();
                if !t.is_empty() && !list.iter().any(|x| x == t) {
                    list.push(t.to_owned());
                }
            }
        }
        per_source_excls.push(list);
    }
    drop(conn);

    if sources.is_empty() {
        let _ = tx.send(WorkerEvent::ScanDone {
            title: "没有可扫描的目录".into(),
            summary: "请先添加管理目录，或开启对应目录的扫描开关。".into(),
            cancelled: true,
            found: 0,
        });
        return false;
    }

    let title = custom_name.unwrap_or_else(|| {
        if sources.len() == 1 {
            format!("重新扫描 · {}", sources[0].1)
        } else {
            format!("全盘重新索引 · {} 个目录", sources.len())
        }
    });

    let mut ext_map: HashMap<String, String> = HashMap::new();
    for r in &rules {
        if r.enabled {
            for ext in &r.exts {
                ext_map.insert(ext.to_lowercase(), r.cat.clone());
            }
        }
    }

    std::thread::Builder::new()
        .name("reelset-scan".into())
        .spawn(move || {
            let cancel = &task.cancel;
            let pause = &task.pause;
            let batch_id = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(1);

            // 第一遍：快速收集匹配路径
            let mut per_source_paths: Vec<Vec<PathBuf>> = Vec::new();
            let mut total_files = 0usize;
            for (_idx, (_id, _name, path, _enabled, subdirs)) in sources.iter().enumerate() {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let root = PathBuf::from(path);
                if !root.is_dir() {
                    per_source_paths.push(Vec::new());
                    continue;
                }
                let mut out = Vec::new();
                let local_excl = &per_source_excls[_idx];
                walk_collect(&root, &root, *subdirs, &ext_map, local_excl, 0, &mut out, cancel, pause, &tx, &title, total_files);
                total_files += out.len();
                per_source_paths.push(out);

            }

            let conn = match open_conn(&db_path) {
                Ok(c) => c,
                Err(e) => {
                    let _ = tx.send(WorkerEvent::ScanDone {
                        title: title.clone(),
                        summary: format!("打开数据库失败：{e}"),
                        cancelled: true,
                        found: 0,
                    });
                    return;
                }
            };

            let mut found_total = 0usize;
            let mut removed_total = 0usize;
            let mut scanned_total = 0usize;
            let mut last_emit = Instant::now();

            for (idx, (sid, _name, path, _, _)) in sources.iter().enumerate() {
                if !root_exists(path) {
                    let _ = conn.execute("UPDATE sources SET online=0 WHERE id=?1", params![sid]);
                    continue;
                }
                let paths = &per_source_paths[idx];
                for chunk in paths.chunks(300) {
                    loop {
                        if pause.load(Ordering::Relaxed) && !cancel.load(Ordering::Relaxed) {
                            std::thread::sleep(Duration::from_millis(80));
                        } else {
                            break;
                        }
                    }
                    if cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    if conn.execute_batch("BEGIN IMMEDIATE").is_err() {
                        break;
                    }
                    if let Ok(mut stmt) = conn.prepare_cached(
                        "INSERT INTO items(source_id, path, file_name, name, ext, category, size, mtime, added_at, offline, last_seen)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, date('now', 'localtime'), 0, ?9)
                         ON CONFLICT(path) DO UPDATE SET
                           source_id=excluded.source_id, file_name=excluded.file_name, name=excluded.name,
                           ext=excluded.ext, category=excluded.category, size=excluded.size,
                           mtime=excluded.mtime, offline=0, last_seen=excluded.last_seen",
                    ) {
                        for p in chunk {
                            let cat = p.extension().and_then(|s| s.to_str()).and_then(|e| ext_map.get(&e.to_lowercase())).cloned().unwrap_or_else(|| "other".into());
                            let file_name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                            let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| file_name.clone());
                            let ext = p.extension().map(|s| s.to_string_lossy().to_uppercase()).unwrap_or_default();
                            let meta = fs::metadata(p).ok();
                            let size = meta.as_ref().map(|m| m.len() as i64).unwrap_or(0);
                            let mtime = meta.as_ref()
                                .and_then(|m| m.modified().ok())
                                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                                .map(|d| d.as_secs() as i64)
                                .unwrap_or(0);
                            let path_str = p.to_string_lossy().to_string();
                            if stmt.execute(params![sid, path_str, file_name, stem, ext, cat, size, mtime, batch_id]).is_ok() {
                                found_total += 1;
                            }
                            scanned_total += 1;
                        }
                    }
                    let _ = conn.execute_batch("COMMIT");

                    if last_emit.elapsed() >= Duration::from_millis(90) || scanned_total == total_files {
                        last_emit = Instant::now();
                        let progress = if total_files > 0 { (scanned_total as f32 / total_files as f32) * 100.0 } else { 100.0 };
                        let current_name = chunk.last().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
                        let _ = tx.send(WorkerEvent::Progress(TaskSnapshot {
                            active: true,
                            paused: false,
                            kind: "scan".into(),
                            name: title.clone(),
                            progress,
                            scanned: scanned_total,
                            found: found_total,
                            current: current_name,
                        }));
                    }
                }
                if !cancel.load(Ordering::Relaxed) {
                    // 强制重新索引：磁盘上已不存在的文件直接从索引删除
                    removed_total += purge_missing_items(&conn, *sid, batch_id);
                    let _ = conn.execute(
                        "UPDATE sources SET online=1, last_scan=strftime('%Y-%m-%d %H:%M', 'now', 'localtime') WHERE id=?1",
                        params![sid],
                    );
                }

            }

            let cancelled = cancel.load(Ordering::Relaxed);
            let summary = if cancelled {
                format!("扫描已取消，已入库的 {found_total} 项索引保留，硬盘文件未改动。")
            } else {
                let _ = conn.execute("DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM item_tags)", []);
                let extra = if removed_total > 0 { format!("，清理 {removed_total} 个已删除文件的索引") } else { String::new() };
                format!("强制重新索引完成：已同步 {found_total} 个文件{extra}，原文件保持原位。")
            };
            let _ = tx.send(WorkerEvent::ScanDone {
                title: if cancelled { format!("{title}（已取消）") } else { title },
                summary,
                cancelled,
                found: found_total,
            });
        })
        .is_ok()
}

fn root_exists(p: &str) -> bool {
    Path::new(p).is_dir()
}


#[allow(clippy::too_many_arguments)]
fn walk_collect(
    dir: &Path,
    root: &Path,
    subdirs: bool,
    ext_map: &HashMap<String, String>,
    exclusions: &[String],
    depth: u32,
    out: &mut Vec<PathBuf>,
    cancel: &AtomicBool,
    pause: &AtomicBool,
    tx: &mpsc::Sender<WorkerEvent>,
    title: &str,
    base_scanned: usize,
) {
    if depth > 32 || cancel.load(Ordering::Relaxed) {
        return;
    }
    if depth > 0 && !subdirs {
        return;
    }
    while pause.load(Ordering::Relaxed) && !cancel.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(80));
    }
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.filter_map(|e| e.ok()) {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let is_dir = entry.file_type().map(|t| t.is_dir() && !t.is_symlink()).unwrap_or(false);
        if is_excluded(&name, &path, root, exclusions) {
            continue;
        }
        if is_dir {
            walk_collect(&path, root, subdirs, ext_map, exclusions, depth + 1, out, cancel, pause, tx, title, base_scanned + out.len());
        } else {
            if name.starts_with("~$") || name.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                if ext_map.contains_key(&ext.to_lowercase()) {
                    out.push(path);
                    if out.len() % 500 == 0 {
                        let _ = tx.send(WorkerEvent::Progress(TaskSnapshot {
                            active: true,
                            paused: false,
                            kind: "scan".into(),
                            name: title.to_owned(),
                            progress: 1.0,
                            scanned: base_scanned + out.len(),
                            found: 0,
                            current: format!("正在快速统计目录：{}", dir.display()),
                        }));
                    }
                }
            }
        }
    }
}

fn is_excluded(name: &str, path: &Path, root: &Path, exclusions: &[String]) -> bool {
    if name.starts_with('.') && name != "." && name != ".." {
        return true;
    }
    let rel = path.strip_prefix(root).map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|_| name.to_owned());
    for pat in exclusions {
        let p = pat.trim();
        if p.is_empty() {
            continue;
        }
        if wildcard_match(p, name) || wildcard_match(p, &rel) || rel.contains(p.trim_matches('*')) && p.contains('/') {
            return true;
        }
    }
    false
}

/// 不区分大小写的通配符匹配（支持 * 与 ?）。
pub fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    let t: Vec<char> = text.to_lowercase().chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star, mut mark) = (usize::MAX, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = pi;
            mark = ti;
            pi += 1;
        } else if star != usize::MAX {
            pi = star + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// 后台 SHA-256 精确重复扫描：先按文件大小分组，只对同尺寸候选文件做流式哈希。
pub fn start_dupe_scan(
    db_path: PathBuf,
    cancel: Arc<AtomicBool>,
    tx: mpsc::Sender<WorkerEvent>,
) -> bool {
    std::thread::Builder::new()
        .name("reelset-dupe".into())
        .spawn(move || {
            let conn = match open_conn(&db_path) {
                Ok(c) => c,
                Err(_) => {
                    let _ = tx.send(WorkerEvent::DupeDone(Vec::new()));
                    return;
                }
            };
            let mut stmt = match conn.prepare("SELECT id, file_name, path, size, offline FROM items WHERE size > 0 ORDER BY size") {
                Ok(s) => s,
                Err(_) => {
                    let _ = tx.send(WorkerEvent::DupeDone(Vec::new()));
                    return;
                }
            };
            let all: Vec<(i64, String, String, i64, bool)> = match stmt.query_map([], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get::<_, i32>(4)? != 0))
            }) {
                Ok(it) => it.filter_map(|x| x.ok()).collect(),
                Err(_) => Vec::new(),
            };
            drop(stmt);
            drop(conn);

            let mut by_size: HashMap<i64, Vec<(i64, String, String, i64, bool)>> = HashMap::new();
            for row in all {
                by_size.entry(row.3).or_default().push(row);
            }
            let candidates: Vec<(i64, String, String, i64, bool)> = by_size
                .into_values()
                .filter(|g| g.len() > 1)
                .flatten()
                .collect();
            let total = candidates.len();
            let mut by_hash: HashMap<String, Vec<(i64, String, String, i64, bool)>> = HashMap::new();

            for (idx, item) in candidates.iter().enumerate() {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let hash = file_sha256_hex(Path::new(&item.2)).unwrap_or_default();
                if !hash.is_empty() {
                    by_hash.entry(hash).or_default().push(item.clone());
                }
                if idx % 4 == 0 || idx + 1 == total {
                    let _ = tx.send(WorkerEvent::Progress(TaskSnapshot {
                        active: true,
                        paused: false,
                        kind: "dupe".into(),
                        name: "重复文件 SHA-256 精确比对".into(),
                        progress: if total > 0 { (idx + 1) as f32 * 100.0 / total as f32 } else { 100.0 },
                        scanned: idx + 1,
                        found: total,
                        current: item.1.clone(),
                    }));
                }
            }

            let mut groups: Vec<DupeGroup> = by_hash
                .into_iter()
                .filter(|(_, v)| v.len() >= 2)
                .map(|(hash, v)| {
                    let size = v[0].3;
                    // 推荐保留：优先在线文件，其次路径层级浅、文件名规范的原文件
                    let mut files: Vec<DupeFile> = v
                        .into_iter()
                        .map(|(id, name, path, size, offline)| DupeFile { item_id: id, name, path, size, online: !offline })
                        .collect();
                    files.sort_by_key(|f| (if f.online { 0 } else { 1 }, f.path.len()));
                    DupeGroup { hash, size, files }
                })
                .collect();
            groups.sort_by_key(|g| std::cmp::Reverse(g.size));
            let _ = tx.send(WorkerEvent::DupeDone(groups));
        })
        .is_ok()
}

// ---------------- 纯 Rust SHA-256（流式，零外部依赖） ----------------

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub struct Sha256 {
    state: [u32; 8],
    buf: [u8; 64],
    buf_len: usize,
    total_len: u64,
}

impl Sha256 {
    pub fn new() -> Self {
        Self {
            state: [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19],
            buf: [0u8; 64],
            buf_len: 0,
            total_len: 0,
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.total_len = self.total_len.wrapping_add(data.len() as u64);
        while !data.is_empty() {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                self.compress(&block);
                self.buf_len = 0;
            }
        }
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let bit_len = self.total_len.wrapping_mul(8);
        self.update_no_count(&[0x80]);
        while self.buf_len != 56 {
            self.update_no_count(&[0x00]);
        }
        self.update_no_count(&bit_len.to_be_bytes());
        let mut out = [0u8; 32];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }

    fn update_no_count(&mut self, data: &[u8]) {
        for &b in data {
            self.buf[self.buf_len] = b;
            self.buf_len += 1;
            if self.buf_len == 64 {
                let block = self.buf;
                self.compress(&block);
                self.buf_len = 0;
            }
        }
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([block[i * 4], block[i * 4 + 1], block[i * 4 + 2], block[i * 4 + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            h = g; g = f; f = e; e = d.wrapping_add(t1);
            d = c; c = b; b = a; a = t1.wrapping_add(t2);
        }
        let vals = [a, b, c, d, e, f, g, h];
        for i in 0..8 {
            self.state[i] = self.state[i].wrapping_add(vals[i]);
        }
    }
}

pub fn file_sha256_hex(path: &Path) -> io::Result<String> {
    let mut f = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex_encode(&hasher.finalize()))
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

// ---------------- 测试专用素材生成器（仅在 cargo test 编译，发布版不包含） ----------------

#[cfg(test)]
pub fn create_sample_library(base_dir: &Path) -> io::Result<PathBuf> {
    let root = base_dir.join("映集示例素材库");
    let dirs = ["风光摄影/山与海", "风光摄影/城市夜色", "音频与试听", "视频片段", "设计参考", "字幕与清单"];
    for d in dirs {
        fs::create_dir_all(root.join(d))?;
    }

    write_svg(&root.join("风光摄影/山与海/ICELAND_RIDGE_01.svg"), svg_art(1, "冰岛 · 黑沙滩山脊", "#1d3145", "#f07b5c", "#f6d6a8", true))?;
    write_svg(&root.join("风光摄影/山与海/COAST_AERIAL_02.svg"), svg_art(2, "海岸晨雾航拍", "#0e3b46", "#3fc1c9", "#e8f6ef", true))?;
    write_svg(&root.join("风光摄影/山与海/DESERT_ARCH_03.svg"), svg_art(3, "赤陶拱门光影", "#4c1d24", "#d97745", "#f9d29d", false))?;
    write_svg(&root.join("风光摄影/城市夜色/TOKYO_NEON_04.svg"), svg_art(4, "新宿雨夜霓虹", "#16132b", "#e63e8b", "#5ee7ff", false))?;
    write_svg(&root.join("风光摄影/城市夜色/FOREST_MIST_05.svg"), svg_art(5, "晨雾针叶林", "#142b2a", "#4e9d7c", "#dcecdf", true))?;
    write_svg(&root.join("设计参考/STUDIO_CHAIR_06.svg"), svg_art(6, "珊瑚色休闲椅", "#2b2633", "#f06b4f", "#ffe2cc", false))?;
    write_svg(&root.join("设计参考/LEAF_MACRO_07.svg"), svg_art(7, "叶脉微距质感", "#13291e", "#58b26f", "#d7f5c8", false))?;

    write_sample_wav(&root.join("音频与试听/Warm_Pad_和弦试听.wav"), 440.0, 3.5)?;
    write_sample_wav(&root.join("音频与试听/Dawn_Chorus_清晨氛围.wav"), 523.25, 3.0)?;

    let mp4_bytes: &[u8] = include_bytes!("../tests/fixtures/sample-clip.mp4");
    fs::write(root.join("视频片段/Aurora_Broll_样片.mp4"), mp4_bytes)?;

    fs::write(
        root.join("字幕与清单/Aurora_Broll_样片.zh-CN.srt"),
        "1\n00:00:00,000 --> 00:00:02,000\n映集 ReelSet：本地多媒体资产管理\n\n2\n00:00:02,000 --> 00:00:05,000\n只索引原文件，标签与评分存于本地。\n",
    )?;
    fs::write(
        root.join("字幕与清单/歌词字幕示例.lrc"),
        "[00:00.00]映集 ReelSet\n[00:01.00]把散落的灵感收进一座映集\n[00:03.00]非破坏式索引\n",
    )?;
    fs::write(
        root.join("设计参考/设计规范摘要.pdf"),
        b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Count 0>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n",
    )?;
    // 放置一个应被排除规则忽略的目录，验证规则有效性
    fs::create_dir_all(root.join("node_modules"))?;
    fs::write(root.join("node_modules/should_be_excluded.jpg"), b"excluded")?;

    Ok(root)
}

#[cfg(test)]
fn write_svg(path: &Path, content: String) -> io::Result<()> {
    fs::write(path, content.as_bytes())
}

#[cfg(test)]
fn svg_art(kind: u32, title: &str, bg: &str, c1: &str, c2: &str, mountains: bool) -> String {
    let extra = if mountains {
        format!("<polygon points='0,430 220,210 360,330 560,150 800,420 800,500 0,500' fill='{c1}' opacity='.85'/><polygon points='0,460 260,300 430,390 650,250 800,360 800,500 0,500' fill='{bg}' opacity='.9'/>")
    } else {
        format!("<rect x='120' y='110' width='280' height='320' rx='36' fill='{c1}' opacity='.85'/><circle cx='560' cy='250' r='120' fill='{c2}' opacity='.9'/><circle cx='120' cy='95' r='60' fill='{c2}' opacity='.35'/>")
    };
    format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='800' height='500' viewBox='0 0 800 500'><defs><linearGradient id='g' x1='0' y1='0' x2='1' y2='1'><stop offset='0' stop-color='{bg}'/><stop offset='1' stop-color='{c1}' stop-opacity='.55'/></linearGradient></defs><rect width='800' height='500' fill='url(#g)'/>{extra}<text x='40' y='455' fill='#ffffff' font-family='sans-serif' font-size='26' font-weight='700'>#{kind:02}  {title}</text></svg>"
    )
}

#[cfg(test)]
fn write_sample_wav(path: &Path, base_freq: f64, seconds: f32) -> io::Result<()> {
    use std::io::Write;
    let sample_rate: u32 = 44_100;
    let total = (sample_rate as f32 * seconds) as usize;
    let data_bytes = (total * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());

    let notes = [1.0, 1.25, 1.5, 2.0, 1.5, 1.25];
    let mut file = fs::File::create(path)?;
    let mut samples = Vec::with_capacity(total * 2);
    for i in 0..total {
        let t = i as f64 / sample_rate as f64;
        let note = notes[((t * 3.0) as usize) % notes.len()];
        let env = (1.0 - (t / seconds as f64) * 0.6).min(1.0);
        let v = ((2.0 * std::f64::consts::PI * base_freq * note * t).sin() * 0.45
            + (2.0 * std::f64::consts::PI * base_freq * note * 0.5 * t).sin() * 0.25)
            * env;
        let s = (v * 12000.0) as i16;
        samples.extend_from_slice(&s.to_le_bytes());
    }
    out.extend_from_slice(&samples);
    file.write_all(&out)
}

/// 对账统计结果：本次写入/更新的条目数与被移除的已删除文件条目数。
#[derive(Clone, Copy, Debug, Default)]
pub struct ReconcileStats {
    pub upserted: usize,
    pub removed: usize,
}

/// 删除指定来源下“数据库有记录但磁盘文件已不存在”的索引行（不依赖 last_seen 单独判断，双重保险）。
fn purge_missing_items(conn: &Connection, source_id: i64, min_last_seen: i64) -> usize {
    let candidates: Vec<(i64, String)> = conn
        .prepare("SELECT id, path FROM items WHERE source_id=?1 AND last_seen < ?2")
        .ok()
        .and_then(|mut stmt| stmt.query_map(params![source_id, min_last_seen], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))).ok().map(|rows| rows.flatten().collect()))
        .unwrap_or_default();
    let stale: Vec<i64> = candidates
        .into_iter()
        .filter(|(_, p)| !Path::new(p).exists())
        .map(|(id, _)| id)
        .collect();
    if stale.is_empty() {
        return 0;
    }
    if conn.execute_batch("BEGIN IMMEDIATE").is_err() {
        return 0;
    }
    for id in &stale {
        // 外键 ON DELETE CASCADE 会同时清理 item_tags 与 collection_items 关联
        let _ = conn.execute("DELETE FROM items WHERE id=?1", params![id]);
    }
    let _ = conn.execute("DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM item_tags)", []);
    let _ = conn.execute_batch("COMMIT");
    stale.len()
}

/// 以磁盘真实文件为准同步单个来源目录的索引（供实时监听与手动重新扫描共用）。
/// - 写入启用规则命中的现有文件，保留评分、收藏、颜色、标签与首次收录日期。
/// - 删除磁盘上已不存在的文件索引；如果整个来源根目录不可访问则只标记来源离线、不删条目。
pub fn reconcile_source(
    conn: &Connection,
    source_id: i64,
    root: &Path,
    subdirs: bool,
    rules: &[crate::model::RuleConfig],
    exclusions: &[String],
) -> ReconcileStats {
    if !root.is_dir() {
        let _ = conn.execute("UPDATE sources SET online=0 WHERE id=?1", params![source_id]);
        return ReconcileStats::default();
    }

    let mut ext_map: HashMap<String, String> = HashMap::new();
    for r in rules.iter().filter(|r| r.enabled) {
        for ext in &r.exts {
            ext_map.insert(ext.to_lowercase(), r.cat.clone());
        }
    }

    let mut local_excl = exclusions.to_vec();
    if let Ok(extra) = conn.query_row("SELECT value FROM settings WHERE key=?1", params![format!("src_excl_{source_id}")], |r| r.get::<_, String>(0)) {
        for piece in extra.split(|c: char| c == '\n' || c == '\r' || c == ',' || c == ';' || c == '，') {
            let t = piece.trim();
            if !t.is_empty() && !local_excl.iter().any(|x| x == t) {
                local_excl.push(t.to_owned());
            }
        }
    }

    let batch_id = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(1);
    let cancel = AtomicBool::new(false);
    let pause = AtomicBool::new(false);
    let (dummy_tx, _rx) = mpsc::channel();
    let mut paths = Vec::new();
    walk_collect(root, root, subdirs, &ext_map, &local_excl, 0, &mut paths, &cancel, &pause, &dummy_tx, "实时同步", 0);

    let mut stats = ReconcileStats::default();
    if conn.execute_batch("BEGIN IMMEDIATE").is_err() {
        return stats;
    }
    if let Ok(mut stmt) = conn.prepare_cached(
        "INSERT INTO items(source_id, path, file_name, name, ext, category, size, mtime, added_at, offline, last_seen)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, date('now', 'localtime'), 0, ?9)
         ON CONFLICT(path) DO UPDATE SET
           source_id=excluded.source_id, file_name=excluded.file_name, name=excluded.name,
           ext=excluded.ext, category=excluded.category, size=excluded.size,
           mtime=excluded.mtime, offline=0, last_seen=excluded.last_seen",
    ) {
        for p in &paths {
            let cat = p.extension().and_then(|s| s.to_str()).and_then(|e| ext_map.get(&e.to_lowercase())).cloned().unwrap_or_else(|| "other".into());
            let file_name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| file_name.clone());
            let ext = p.extension().map(|s| s.to_string_lossy().to_uppercase()).unwrap_or_default();
            let meta = fs::metadata(p).ok();
            let size = meta.as_ref().map(|m| m.len() as i64).unwrap_or(0);
            let mtime = meta.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0);
            let path_str = p.to_string_lossy().to_string();
            if stmt.execute(params![source_id, path_str, file_name, stem, ext, cat, size, mtime, batch_id]).is_ok() {
                stats.upserted += 1;
            }
        }
    }
    let _ = conn.execute_batch("COMMIT");

    let _ = conn.execute("UPDATE sources SET online=1 WHERE id=?1", params![source_id]);
    stats.removed = purge_missing_items(conn, source_id, batch_id);
    stats
}

/// 按具体文件或目录路径精准删除数据库中“磁盘上已不存在”的索引（纯删除事件免整目录遍历）。
/// 支持目录路径：若某路径本身不再存在，也会删除其下所有子路径记录；不会误伤同前缀兄弟目录（如 photos 与 photos2）。
pub fn remove_paths_from_index(conn: &Connection, paths: &std::collections::HashSet<String>) -> usize {
    if paths.is_empty() {
        return 0;
    }
    let mut candidate_ids: std::collections::HashSet<i64> = std::collections::HashSet::new();
    let mut id_path: HashMap<i64, String> = HashMap::new();
    if let Ok(mut stmt) = conn.prepare_cached(
        "SELECT id, path FROM items WHERE path = ?1 COLLATE NOCASE OR substr(path, 1, length(?1) + 1) = (?1 || '\\') COLLATE NOCASE",
    ) {
        for p in paths {
            if let Ok(rows) = stmt.query_map(params![p], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))) {
                for (id, row_path) in rows.flatten() {
                    id_path.entry(id).or_insert(row_path);
                    candidate_ids.insert(id);
                }
            }
        }
    }
    let stale: Vec<i64> = id_path
        .into_iter()
        .filter(|(_, rp)| !Path::new(rp).exists())
        .map(|(id, _)| id)
        .collect();
    if stale.is_empty() {
        return 0;
    }
    if conn.execute_batch("BEGIN IMMEDIATE").is_err() {
        return 0;
    }
    for id in &stale {
        let _ = conn.execute("DELETE FROM items WHERE id=?1", params![id]);
    }
    let _ = conn.execute("DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM item_tags)", []);
    let _ = conn.execute_batch("COMMIT");
    stale.len()
}
