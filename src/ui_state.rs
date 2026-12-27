use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_core::{LayoutAnimation, LayoutCurve, LayoutTransition};

use crate::db::Db;
use crate::model::{
    Collection, DupeGroup, FilterState, LayoutMode, MediaItem, ModalKind, RuleConfig, SettingsTab,
    SortKey, SortSpec, SourceDir, TaskRecord, TaskSnapshot, PageView,
};
use crate::scanner::{
    ActiveTask, WorkerEvent, start_dupe_scan, start_scan,
};

pub const PAGE_SIZE: usize = 1000;

#[derive(Clone, Copy)]
pub struct Ui {
    pub db_sig: Signal<Rc<Db>>,
    pub rev: Signal<u64>,
    pub items: Signal<Vec<MediaItem>>,
    pub total_filtered: Signal<usize>,
    pub sources: Signal<Vec<SourceDir>>,
    pub counts: Signal<HashMap<String, i64>>,
    pub collections: Signal<Vec<Collection>>,
    pub rules: Signal<Vec<RuleConfig>>,
    pub exclusions: Signal<Vec<String>>,
    pub dupes: Signal<Vec<DupeGroup>>,
    pub dupes_scanned: Signal<bool>,
    pub ignored_dupes: Signal<Vec<String>>,

    pub view: Signal<PageView>,
    pub settings_tab: Signal<SettingsTab>,
    pub dark: Signal<bool>,
    pub layout: Signal<LayoutMode>,
    pub card_min: Signal<f32>,
    pub sort: Signal<SortSpec>,
    pub sort_menu_open: Signal<bool>,
    pub search: Signal<String>,
    pub search_draft: Signal<String>,
    pub filters: Signal<FilterState>,
    pub inspector_id: Signal<Option<i64>>,
    pub selected_ids: Signal<Vec<i64>>,

    pub palette_open: Signal<bool>,
    pub palette_q: Signal<String>,
    pub modal: Signal<Option<ModalKind>>,
    pub preview_id: Signal<Option<i64>>,
    pub preview_zoom: Signal<bool>,
    pub preview_play: Signal<bool>,
    pub preview_muted: Signal<bool>,
    pub preview_pos: Signal<f32>,
    pub preview_dur: Signal<f32>,
    pub preview_err: Signal<String>,
    pub preview_doc: Signal<Option<Rc<crate::text_preview::TextPreviewData>>>,
    pub preview_md_raw: Signal<bool>,
    pub preview_font_scale: Signal<f32>,
    pub filter_drawer: Signal<bool>,
    pub task_drawer: Signal<bool>,
    pub toast: Signal<Option<(u64, String, bool)>>,

    pub form_path: Signal<String>,
    pub form_alias: Signal<String>,
    pub form_subdirs: Signal<bool>,
    pub form_watch: Signal<bool>,
    pub form_name: Signal<String>,
    pub form_note: Signal<String>,
    pub form_custom_ext: Signal<String>,
    pub form_custom_rule: Signal<String>,
    pub form_exclusion: Signal<String>,
    pub form_batch_tag: Signal<String>,
    pub tag_draft: Signal<String>,
    pub form_excl_text: Signal<String>,

    pub task: Signal<TaskSnapshot>,
    pub history: Signal<Vec<TaskRecord>>,
    pub audio_status: Signal<String>,
    pub close_to_tray: Signal<bool>,

    pub tx: Signal<mpsc::Sender<WorkerEvent>>,
    pub rx: Signal<Rc<RefCell<mpsc::Receiver<WorkerEvent>>>>,
    pub active_task: Signal<Rc<RefCell<Option<ActiveTask>>>>,
    pub sounds: Signal<Rc<RefCell<Vec<Sound>>>>,
    pub seq: Signal<u64>,
}

pub fn route_fade_layout() -> LayoutAnimation {
    LayoutAnimation { create: Some(LayoutTransition::new(LayoutCurve::EaseOut, 220.0)), update: None, delete: None }
}

/// 排序记忆键：按分类（如 sort:category:image）或视图分开保存，互不影响。
pub fn sort_pref_key(view: &PageView) -> String {
    format!("sort:{view}")
}

pub fn load_saved_sort(db: &Db, view: &PageView) -> SortSpec {
    db.get_setting(&sort_pref_key(view))
        .as_deref()
        .and_then(SortSpec::from_code)
        .unwrap_or_else(|| SortSpec::new(SortKey::DateAdded))
}

impl Ui {
    pub fn new() -> Self {
        let raw_db = Db::open_default();
        let dark_init = raw_db.get_setting("theme").map(|v| v != "light").unwrap_or(true);
        let close_tray = raw_db.get_setting("close_to_tray").map(|v| v == "true").unwrap_or(false);
        let sort_init = load_saved_sort(&raw_db, &PageView::Overview);
        let (tx, rx) = mpsc::channel();
        let u = Self {
            db_sig: signal_with(Rc::new(raw_db), SignalEquals::Never),
            rev: signal(0),
            items: signal(Vec::new()),
            total_filtered: signal(0),
            sources: signal(Vec::new()),
            counts: signal(HashMap::new()),
            collections: signal(Vec::new()),
            rules: signal(Vec::new()),
            exclusions: signal(Vec::new()),
            dupes: signal(Vec::new()),
            dupes_scanned: signal(false),
            ignored_dupes: signal(Vec::new()),
            view: signal(PageView::Overview),
            settings_tab: signal(SettingsTab::Directories),
            dark: signal(dark_init),
            layout: signal(LayoutMode::Grid),
            card_min: signal(198.0),
            sort: signal(sort_init),
            sort_menu_open: signal(false),
            search: signal(String::new()),
            search_draft: signal(String::new()),
            filters: signal(FilterState::default()),
            inspector_id: signal(None),
            selected_ids: signal(Vec::new()),
            palette_open: signal(false),
            palette_q: signal(String::new()),
            modal: signal(None),
            preview_id: signal(None),
            preview_zoom: signal(false),
            preview_play: signal(true),
            preview_muted: signal(true),
            preview_pos: signal(0.0),
            preview_dur: signal(0.0),
            preview_err: signal(String::new()),
            preview_doc: signal_with(None, SignalEquals::Never),
            preview_md_raw: signal(false),
            preview_font_scale: signal(1.0),
            filter_drawer: signal(false),
            task_drawer: signal(false),
            toast: signal(None),
            form_path: signal(String::new()),
            form_alias: signal(String::new()),
            form_subdirs: signal(true),
            form_watch: signal(true),
            form_name: signal(String::new()),
            form_note: signal(String::new()),
            form_custom_ext: signal(String::new()),
            form_custom_rule: signal("image".to_owned()),
            form_exclusion: signal(String::new()),
            form_batch_tag: signal(String::new()),
            tag_draft: signal(String::new()),
            form_excl_text: signal(String::new()),
            task: signal(TaskSnapshot::default()),
            history: signal(Vec::new()),
            audio_status: signal(String::new()),
            close_to_tray: signal(close_tray),
            tx: signal_with(tx, SignalEquals::Never),
            rx: signal_with(Rc::new(RefCell::new(rx)), SignalEquals::Never),
            active_task: signal_with(Rc::new(RefCell::new(None)), SignalEquals::Never),
            sounds: signal_with(Rc::new(RefCell::new(Vec::new())), SignalEquals::Never),
            seq: signal(1),
        };

        u.refresh_lists();
        crate::watcher::start_fs_watcher(u.db().path(), u.tx.get());
        let poll_u = u.clone();
        set_interval(Duration::from_millis(80), move || poll_u.drain_worker_events());
        u
    }

    pub fn db(&self) -> Rc<Db> { self.db_sig.get() }

    pub fn next_seq(&self) -> u64 {
        let v = self.seq.get();
        self.seq.set(v + 1);
        v
    }

    pub fn drain_worker_events(&self) {
        let mut events = Vec::new();
        {
            let rx_rc = self.rx.get();
            let rx = rx_rc.borrow();
            while let Ok(ev) = rx.try_recv() {
                events.push(ev);
            }
        }
        for ev in events {
            match ev {
                WorkerEvent::Progress(snap) => {
                    self.task.set(snap);
                }
                WorkerEvent::ScanDone { title, summary, cancelled, found } => {
                    let mut t = self.task.get();
                    t.active = false;
                    t.progress = 100.0;
                    self.task.set(t);
                    *self.active_task.get().borrow_mut() = None;
                    let mut h = self.history.get();
                    h.insert(0, TaskRecord {
                        title,
                        detail: summary.clone(),
                        time: crate::db::local_time_from_secs(chrono_now_secs()),
                        ok: !cancelled,
                    });
                    h.truncate(30);
                    self.history.set(h);
                    self.show_toast(summary, cancelled && found == 0);
                    self.refresh_lists();
                }
                WorkerEvent::DupeDone(groups) => {
                    let count = groups.len();
                    let mut t = self.task.get();
                    t.active = false;
                    t.progress = 100.0;
                    self.task.set(t);
                    *self.active_task.get().borrow_mut() = None;
                    self.dupes.set(groups);
                    self.dupes_scanned.set(true);
                    let mut h = self.history.get();
                    h.insert(0, TaskRecord {
                        title: "重复文件精确比对".into(),
                        detail: format!("发现 {count} 组字节完全一致的重复文件（SHA-256）"),
                        time: crate::db::local_time_from_secs(chrono_now_secs()),
                        ok: true,
                    });
                    self.history.set(h);
                    self.show_toast(format!("重复检测完成：发现 {count} 组完全重复文件"), false);
                },
                WorkerEvent::FsChanged { .. } => {
                    self.refresh_lists();
                    // 当前详情/预览的文件已被删除时，干净地关闭对应面板
                    if let Some(id) = self.inspector_id.get() {
                        if self.db().item_by_id(id).is_none() {
                            self.inspector_id.set(None);
                        }
                    }
                    if let Some(pid) = self.preview_id.get() {
                        if self.db().item_by_id(pid).is_none() {
                            self.close_preview();
                        }
                    }
                    let sel = self.selected_ids.get();
                    let alive: Vec<i64> = sel.into_iter().filter(|id| self.db().item_by_id(*id).is_some()).collect();
                    if alive.len() != self.selected_ids.get().len() {
                        self.selected_ids.set(alive);
                    }
                }
            }
        }
    }

    pub fn show_toast(&self, msg: impl Into<String>, warn: bool) {
        let id = self.next_seq();
        self.toast.set(Some((id, msg.into(), warn)));
        let u = self.clone();
        set_timeout(Duration::from_millis(3400), move || {
            if u.toast.get().map(|t| t.0) == Some(id) {
                u.toast.set(None);
            }
        });
    }

    pub fn bump_rev(&self) {
        self.rev.set(self.rev.get() + 1);
    }

    pub fn refresh_lists(&self) {
        self.sources.set(self.db().list_sources());
        self.counts.set(self.db().category_counts());
        self.collections.set(self.db().list_collections());
        self.rules.set(self.db().get_rules());
        self.exclusions.set(self.db().list_exclusions());
        self.bump_rev();
        self.reload_items_preserving();
    }

    /// 分页单页条数：控制单次查询与内存驻留条数，滚动接近底部自动续载。
    pub fn reload_items(&self) {
        // 切换视图 / 筛选 / 搜索 / 排序时回到第一页
        self.load_page_reset();
    }

    fn load_page_reset(&self) {
        let v = self.view.get();
        if is_browsing_view(&v) {
            let search = self.search.get();
            let filters = self.filters.get();
            let sort = self.sort.get();
            let db = self.db();
            self.total_filtered.set(db.count_items(&v, &search, &filters));
            self.items.set(db.query_items_page(&v, &search, &filters, sort, 0, PAGE_SIZE));
        } else {
            self.total_filtered.set(0);
            self.items.set(Vec::new());
        }
    }

    /// 保留当前已加载条数刷新列表（实时文件变动、评分/标签编辑时不清空已翻页内容）。
    pub fn reload_items_preserving(&self) {
        let v = self.view.get();
        if is_browsing_view(&v) {
            let keep = self.items.with(|it| it.len()).max(PAGE_SIZE);
            let search = self.search.get();
            let filters = self.filters.get();
            let sort = self.sort.get();
            let db = self.db();
            self.total_filtered.set(db.count_items(&v, &search, &filters));
            self.items.set(db.query_items_page(&v, &search, &filters, sort, 0, keep));
        }
    }

    /// 向下滑动时追加下一页；已加载完全部匹配项时为空操作，可安全重复调用。
    pub fn load_more_items(&self) {
        let cur_len = self.items.with(|it| it.len());
        let total = self.total_filtered.get();
        if cur_len >= total || !is_browsing_view(&self.view.get()) {
            return;
        }
        let v = self.view.get();
        let page = self.db().query_items_page(&v, &self.search.get(), &self.filters.get(), self.sort.get(), cur_len, PAGE_SIZE);
        if page.is_empty() {
            self.total_filtered.set(cur_len);
            return;
        }
        let mut next = self.items.with_untracked(|items| items.clone());
        next.extend(page);
        self.items.set(next);
    }

    pub fn navigate(&self, v: PageView) {
        if self.view.get() != v {
            animate_layout(route_fade_layout());
        }
        let saved_sort = load_saved_sort(&self.db(), &v);
        self.view.set(v);
        self.sort.set(saved_sort);
        self.sort_menu_open.set(false);
        self.search.set(String::new());
        self.search_draft.set(String::new());
        self.filters.set(FilterState::default());
        self.selected_ids.set(Vec::new());
        self.reload_items();
    }

    /// 修改当前分类/视图的排序（字段 + 方向）并立即持久化到数据库，重启后保持。
    pub fn set_sort(&self, spec: SortSpec) {
        self.sort.set(spec);
        let v = self.view.get();
        self.db().set_setting(&sort_pref_key(&v), &spec.code());
        self.reload_items();
    }

    /// 切换排序字段：切到不同字段时使用该字段的自然默认方向，重复点当前字段保持方向不变。
    pub fn set_sort_field(&self, key: SortKey) {
        let cur = self.sort.get();
        let asc = if cur.key == key { cur.asc } else { key.default_asc() };
        self.set_sort(SortSpec { key, asc });
    }

    pub fn set_sort_dir(&self, asc: bool) {
        self.set_sort(SortSpec { key: self.sort.get().key, asc });
    }

    pub fn navigate_category(&self, cat: &str) {
        self.navigate(PageView::Category(cat.to_owned()));
    }

    pub fn open_settings_tab(&self, tab: SettingsTab) {
        self.settings_tab.set(tab);
        self.navigate(PageView::Settings);
    }

    pub fn is_browsing(&self) -> bool {
        is_browsing_view(&self.view.get())
    }

    pub fn count_of(&self, key: &str) -> i64 {
        self.counts.get().get(key).copied().unwrap_or(0)
    }

    pub fn selected_item(&self) -> Option<MediaItem> {
        self.rev.get();
        self.inspector_id.get().and_then(|id| self.db().item_by_id(id))
    }

    pub fn preview_item(&self) -> Option<MediaItem> {
        self.preview_id.get().and_then(|id| self.db().item_by_id(id))
    }

    pub fn toggle_theme(&self) {
        animate_layout(route_fade_layout());
        let next = !self.dark.get();
        self.dark.set(next);
        self.db().set_setting("theme", if next { "dark" } else { "light" });
    }

    pub fn set_dark(&self, dark: bool) {
        if self.dark.get() != dark {
            animate_layout(route_fade_layout());
        }
        self.dark.set(dark);
        self.db().set_setting("theme", if dark { "dark" } else { "light" });
    }

    pub fn toggle_select(&self, id: i64) {
        let mut s = self.selected_ids.get();
        if let Some(pos) = s.iter().position(|x| *x == id) {
            s.remove(pos);
        } else {
            s.push(id);
        }
        self.selected_ids.set(s);
    }

    pub fn is_selected(&self, id: i64) -> bool {
        self.selected_ids.get().contains(&id)
    }

    pub fn clear_selection(&self) {
        self.selected_ids.set(Vec::new());
    }

    pub fn toggle_favorite(&self, id: i64) {
        if let Some(it) = self.db().item_by_id(id) {
            self.db().set_favorite(id, !it.favorite);
            self.refresh_lists();
        }
    }

    pub fn rate_item(&self, id: i64, n: i32) {
        if let Some(it) = self.db().item_by_id(id) {
            let next = if it.rating == n { 0 } else { n };
            self.db().set_rating(id, next);
            self.refresh_lists();
        }
    }

    pub fn set_color(&self, id: i64, color: &str) {
        self.db().set_color(id, color);
        self.bump_rev();
    }

    pub fn add_tag(&self, id: i64, tag: &str) {
        let t = tag.trim().trim_start_matches('#');
        if t.is_empty() {
            return;
        }
        self.db().add_tag(id, t);
        self.refresh_lists();
    }

    pub fn remove_tag(&self, id: i64, tag: &str) {
        self.db().remove_tag(id, tag);
        self.refresh_lists();
    }

    pub fn toggle_batch_tag(&self, tag: &str) {
        let ids = self.selected_ids.get();
        for id in &ids {
            self.db().add_tag(*id, tag);
        }
        let count = ids.len();
        self.selected_ids.set(Vec::new());
        self.modal.set(None);
        self.refresh_lists();
        self.show_toast(format!("已为 {count} 个项目添加标签 #{tag}"), false);
    }

    pub fn favorite_selected(&self) {
        for id in self.selected_ids.get() {
            self.db().set_favorite(id, true);
        }
        let n = self.selected_ids.get().len();
        self.selected_ids.set(Vec::new());
        self.refresh_lists();
        self.show_toast(format!("已将 {n} 个项目加入收藏"), false);
    }

    pub fn add_selected_to_collection(&self, cid: i64) {
        let ids = self.selected_ids.get();
        self.db().add_to_collection(cid, &ids);
        let n = ids.len();
        self.selected_ids.set(Vec::new());
        self.refresh_lists();
        self.show_toast(format!("已将 {n} 个项目加入合集（未复制原文件）"), false);
    }

    pub fn on_search_input(&self, text: &str) {
        self.search_draft.set(text.to_owned());
        let seq = self.next_seq();
        let u = self.clone();
        set_timeout(Duration::from_millis(180), move || {
            if u.seq.get() <= seq + 1 {
                u.search.set(u.search_draft.get());
                u.reload_items();
            }
        });
    }

    pub fn reset_filters(&self) {
        self.filters.set(FilterState::default());
        self.search.set(String::new());
        self.search_draft.set(String::new());
        self.reload_items();
    }

    pub fn open_palette(&self) {
        self.palette_q.set(String::new());
        self.palette_open.set(true);
    }

    pub fn close_top_layer(&self) -> bool {
        if self.sort_menu_open.get() {
            self.sort_menu_open.set(false);
            return true;
        }
        if self.modal.get().is_some() {
            self.modal.set(None);
            return true;
        }
        if self.palette_open.get() {
            self.palette_open.set(false);
            return true;
        }
        if self.preview_id.get().is_some() {
            self.close_preview();
            return true;
        }
        if self.task_drawer.get() {
            self.task_drawer.set(false);
            return true;
        }
        if self.filter_drawer.get() {
            self.filter_drawer.set(false);
            return true;
        }
        if self.inspector_id.get().is_some() {
            self.inspector_id.set(None);
            return true;
        }
        false
    }

    pub fn open_preview(&self, id: i64) {
        self.stop_sounds_silent();
        self.preview_pos.set(0.0);
        self.preview_dur.set(0.0);
        self.preview_err.set(String::new());
        self.preview_zoom.set(false);
        self.preview_play.set(false);
        self.preview_md_raw.set(false);
        self.preview_font_scale.set(1.0);
        self.preview_doc.set(None);
        if let Some(item) = self.db().item_by_id(id) {
            if item.can_text_preview() {
                let data = crate::text_preview::load_text_preview(&item.path, &item.ext);
                self.preview_doc.set(Some(Rc::new(data)));
            }
        }
        self.preview_id.set(Some(id));
        // NSH 仅在 paused 发生 toggled 时调用 Media Engine Play()，故延迟 160ms 从暂停切到播放
        let this = *self;
        set_timeout(Duration::from_millis(160), move || {
            if this.preview_id.get().is_some() {
                this.preview_play.set(true);
            }
        });
    }

    pub fn step_preview(&self, delta: i64) {
        let list = self.items.get();
        if list.is_empty() {
            return;
        }
        let cur = self.preview_id.get().unwrap_or(list[0].id);
        let idx = list.iter().position(|i| i.id == cur).unwrap_or(0) as i64;
        let len = list.len() as i64;
        let next_idx = (idx + delta).rem_euclid(len) as usize;
        self.open_preview(list[next_idx].id);
    }

    pub fn close_preview(&self) {
        self.preview_play.set(false);
        if self.preview_item().map(|i| i.is_audio()).unwrap_or(false) {
            self.stop_sounds();
        }
        self.preview_id.set(None);
        self.preview_doc.set(None);
    }

    pub fn play_audio(&self, path: &str) {
        self.stop_sounds();
        let url = media_file_uri(path);
        let sounds = self.sounds;
        let u = *self;
        u.audio_status.set("正在解码音频…".to_owned());
        spawn(async move {
            match load_sound(url).await {
                Ok(snd) => {
                    let d = snd.duration().as_secs_f32();
                    snd.play(0.35, 1.0);
                    let s_rc = sounds.get();
                    s_rc.borrow_mut().push(snd);
                    u.audio_status.set(format!("正在播放试听（XAudio2 输出）· 时长 {d:.1} 秒"));
                }
                Err(e) => {
                    u.audio_status.set(format!("音频解码失败：{e}"));
                }
            }
        });
    }

    pub fn stop_sounds_silent(&self) {
        let s_rc = self.sounds.get();
        let mut s = s_rc.borrow_mut();
        for snd in s.iter() { snd.stop(); }
        s.clear();
    }

    pub fn stop_sounds(&self) {
        self.stop_sounds_silent();
        self.audio_status.set("已停止播放".to_owned());
    }

    pub fn start_all_scan(&self) {
        self.start_scan_for_source(None);
    }

    pub fn start_scan_for_source(&self, source_id: Option<i64>) {
        if self.task.get().active {
            self.show_toast("已有扫描任务正在运行，可在任务中心查看进度", true);
            self.task_drawer.set(true);
            return;
        }
        let ids = source_id.map(|id| vec![id]);
        let rules = self.db().get_rules();
        let excls = self.db().list_exclusions();
        let task_handle = ActiveTask {
            cancel: Arc::new(AtomicBool::new(false)),
            pause: Arc::new(AtomicBool::new(false)),
        };
        let started = start_scan(
            self.db().path(),
            ids,
            None,
            rules,
            excls,
            ActiveTask { cancel: task_handle.cancel.clone(), pause: task_handle.pause.clone() },
            self.tx.get(),
        );
        if started {
            *self.active_task.get().borrow_mut() = Some(task_handle);
            self.task.set(TaskSnapshot {
                active: true,
                paused: false,
                kind: "scan".into(),
                name: "目录扫描".into(),
                progress: 0.0,
                scanned: 0,
                found: 0,
                current: "正在遍历目录…".into(),
            });
            self.show_toast("已开始后台目录扫描，原文件保持只读不变", false);
        }
    }

    pub fn cancel_task(&self) {
        let at_rc = self.active_task.get();
        if let Some(t) = at_rc.borrow().as_ref() {
            t.cancel.store(true, Ordering::Relaxed);
        }
    }

    pub fn toggle_pause_task(&self) {
        let next = !self.task.get().paused;
        let at_rc = self.active_task.get();
        if let Some(t) = at_rc.borrow().as_ref() {
            t.pause.store(next, Ordering::Relaxed);
        }
        let mut snap = self.task.get();
        snap.paused = next;
        self.task.set(snap);
    }

    pub fn start_dupe_scan(&self) {
        if self.task.get().active {
            self.show_toast("当前有后台任务正在执行，请稍候", true);
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.task.set(TaskSnapshot {
            active: true,
            paused: false,
            kind: "dupe".into(),
            name: "重复文件精确比对".into(),
            progress: 0.0,
            scanned: 0,
            found: 0,
            current: "正在读取索引中的文件大小分组…".into(),
        });
        *self.active_task.get().borrow_mut() = Some(ActiveTask { cancel: cancel.clone(), pause: Arc::new(AtomicBool::new(false)) });
        start_dupe_scan(self.db().path(), cancel, self.tx.get());
    }

    pub fn open_add_dir_modal(&self) {
        self.form_path.set(String::new());
        self.form_alias.set(String::new());
        self.form_subdirs.set(true);
        self.form_watch.set(true);
        self.modal.set(Some(ModalKind::AddDir));
    }

    pub fn open_new_collection_modal(&self) {
        self.form_name.set(String::new());
        self.form_note.set(String::new());
        self.modal.set(Some(ModalKind::NewCollection));
    }

    pub fn browse_folder_into_form(&self) {
        let u = self.clone();
        spawn(async move {
            match file_dialog().title("选择映集管理目录").open_folder().await {
                Ok(Some(path)) => {
                    let p_str = path.to_string_lossy().to_string();
                    if u.form_alias.get().trim().is_empty() {
                        if let Some(name) = path.file_name().map(|s| s.to_string_lossy().to_string()) {
                            u.form_alias.set(name);
                        }
                    }
                    u.form_path.set(p_str);
                }
                Ok(None) => {}
                Err(e) => u.show_toast(format!("目录选择未完成：{e}"), true),
            }
        });
    }

    pub fn confirm_add_dir(&self) {
        let p = self.form_path.get().trim().to_string();
        if p.is_empty() {
            self.show_toast("请填写目录路径，或点击「浏览…」选择文件夹", true);
            return;
        }
        if !Path::new(&p).is_dir() {
            self.show_toast("该路径不存在或不是文件夹，请检查后重试", true);
            return;
        }
        let alias = self.form_alias.get().trim().to_string();
        let name = if alias.is_empty() {
            Path::new(&p).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| p.clone())
        } else {
            alias
        };
        match self.db().add_source(&name, &p, self.form_subdirs.get(), self.form_watch.get()) {
            Ok(sid) => {
                self.modal.set(None);
                self.refresh_lists();
                self.navigate(PageView::Source(sid));
                self.start_scan_for_source(Some(sid));
            }
            Err(e) => self.show_toast(format!("添加目录失败：{e}"), true),
        }
    }

    pub fn remove_source(&self, id: i64) {
        self.db().remove_source(id);
        self.modal.set(None);
        if self.view.get() == PageView::Source(id) {
            self.navigate(PageView::All);
        }
        self.refresh_lists();
        self.show_toast("已从映集移除该目录索引，磁盘原文件完整保留", false);
    }

    pub fn toggle_close_to_tray(&self) {
        let next = !self.close_to_tray.get();
        self.close_to_tray.set(next);
        self.db().set_setting("close_to_tray", if next { "true" } else { "false" });
    }

    pub fn reveal_item(&self, path: String) {
        spawn(async move {
            let _ = reveal_path(Path::new(&path)).await;
        });
    }

    pub fn open_external_item(&self, path: String) {
        spawn(async move {
            let _ = open_path(Path::new(&path)).await;
        });
    }

    pub fn export_metadata(&self) {
        let items = self.db().query_items(&PageView::All, "", &FilterState::default(), SortKey::DateAdded);
        let mut json = String::from("{\n  \"app\": \"ReelSet / 映集\",\n  \"items\": [\n");
        for (i, it) in items.iter().enumerate() {
            let tags = it.tags.iter().map(|t| format!("\"{}\"", json_escape(t))).collect::<Vec<_>>().join(", ");
            json.push_str(&format!(
                "    {{\"id\":{},\"fileName\":\"{}\",\"path\":\"{}\",\"category\":\"{}\",\"ext\":\"{}\",\"size\":{},\"rating\":{},\"favorite\":{},\"tags\":[{}]}}{}\n",
                it.id, json_escape(&it.file_name), json_escape(&it.path), it.category, it.ext, it.size, it.rating, it.favorite, tags,
                if i + 1 < items.len() { "," } else { "" }
            ));
        }
        json.push_str("  ]\n}\n");
        let dir = self.db().path().parent().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        let file = dir.join("reelset-metadata-export.json");
        match std::fs::write(&file, json.as_bytes()) {
            Ok(_) => self.show_toast(format!("已导出 {} 条索引到 {}", items.len(), file.display()), false),
            Err(e) => self.show_toast(format!("导出失败：{e}"), true),
        }
    }
}

pub fn is_browsing_view(v: &PageView) -> bool {
    matches!(
        v,
        PageView::All | PageView::Category(_) | PageView::Recent | PageView::Favorites | PageView::Source(_) | PageView::CollectionDetail(_)
    )
}

pub fn media_file_uri(path: &str) -> String {
    let norm = path.replace('\\', "/");
    let mut out = String::from("file:///");
    for b in norm.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' | b':' => out.push(*b as char),
            c => out.push_str(&format!("%{c:02X}")),
        }
    }
    out
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

fn chrono_now_secs() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}
