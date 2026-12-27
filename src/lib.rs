//! 映集 ReelSet · NSH 纯 Rust 原生桌面客户端
//! 本地优先、非破坏式索引：图片 / 音频 / 视频 / 字体 / 设计源文件 / 3D / 文档 / 字幕与素材包。

mod db;
mod model;
mod panels;
mod scanner;
mod shell;
mod text_preview;
mod theme;
mod ui_state;
mod views_browse;
mod views_settings;
pub mod watcher;
mod widgets;

use std::path::{Path, PathBuf};

use nsh_base::title_bar;
use nsh_core::desktop::{
    TitleBarControls, TitleBarOptions, TitleBarStyle, WindowAttributes,
};
use nsh_core::element::desktop::{
    MenuItem, current_window, quit, set_tray, tray, window as app_window,
};
use nsh_core::prelude::*;

use crate::model::{ModalKind, PageView};
use crate::theme::Theme;
use crate::ui_state::Ui;

#[native_module("reelset/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

fn decode_file_uri(uri: &str) -> String {
    let s = uri.strip_prefix("file:///").unwrap_or(uri);
    let s = s.replace('/', "\\");
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[component]
pub fn App() -> impl IntoElement {
    let u = Ui::new();

    // 全局快捷键
    on_key("mod+k", {
        let u = u;
        move |_| {
            if u.palette_open.get() {
                u.palette_open.set(false);
            } else {
                u.open_palette();
            }
        }
    });
    on_key("escape", {
        let u = u;
        move |_| {
            u.close_top_layer();
        }
    });
    on_key("left", {
        let u = u;
        move |_| {
            if u.preview_id.get().is_some() && u.modal.get().is_none() && !u.palette_open.get() {
                u.step_preview(-1);
            }
        }
    });
    on_key("right", {
        let u = u;
        move |_| {
            if u.preview_id.get().is_some() && u.modal.get().is_none() && !u.palette_open.get() {
                u.step_preview(1);
            }
        }
    });
    on_key("space", {
        let u = u;
        move |_| {
            if u.preview_id.get().is_some() && u.modal.get().is_none() && !u.palette_open.get() {
                let item = u.preview_item();
                if item.as_ref().map(|i| i.category == "video").unwrap_or(false) {
                    u.preview_play.set(!u.preview_play.get());
                } else if let Some(it) = item {
                    u.play_audio(&it.path);
                }
            }
        }
    });

    // 系统托盘
    {
        let win_show = current_window();
        let win_show2 = win_show.clone();
        // 内嵌托盘图标字节并释放到应用数据目录，确保安装到其他电脑后也能正常显示
        let tray_icon_path = {
            let app_dir = std::env::var_os("APPDATA")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join("ReelSet");
            let _ = std::fs::create_dir_all(&app_dir);
            let target = app_dir.join("tray-icon.png");
            let bytes: &[u8] = include_bytes!("../assets/tray-icon.png");
            match std::fs::write(&target, bytes) {
                Ok(_) => target.to_string_lossy().to_string(),
                Err(_) => concat!(env!("CARGO_MANIFEST_DIR"), "/assets/tray-icon.png").to_owned(),
            }
        };
        set_tray(
            tray()
                .icon(tray_icon_path)
                .tooltip("映集 ReelSet · 本地多媒体资产库")
                .menu([
                    MenuItem::new("显示映集主窗口").on_select(move || {
                        win_show.show();
                        win_show.focus();
                    }),
                    MenuItem::new("退出映集").on_select(move || {
                        quit();
                    }),
                ])
                .on_click(move |_| {
                    win_show2.show();
                    win_show2.focus();
                }),
        );
    }

    // 自定义窗口框架（隐藏原生标题栏，右上角三个按钮完全自绘）
    let mut title_opts = TitleBarOptions::default();
    title_opts.style = TitleBarStyle::Hidden;
    title_opts.height = Some(px(44.0));
    title_opts.controls = TitleBarControls::App;

    let mut base_attrs = WindowAttributes::default();
    base_attrs.title_bar = Some(title_opts);
    base_attrs.close_on_press = Some(false);

    let u_close = u;
    let u_drop = u;

    let content_view = move || {
        let chrome = title_bar()
            .h(px(44.0))
            .w_full()
            .bg(move || Theme::of(u.dark.get()).panel)
            .border_b_1()
            .border_color(move || Theme::of(u.dark.get()).border)
            .transition_colors()
            .duration(200.0)
            .child(shell::title_bar(u));
    
        let workspace = view()
            .flex_1()
            .w_full()
            .flex_row()
            .min_h(px(0.0))
            .on_file_drop(move |e: &FileDropEvent| {
                let mut dirs_to_add: Vec<String> = Vec::new();
                for uri in &e.uris {
                    let p_str = decode_file_uri(uri);
                    let p = PathBuf::from(&p_str);
                    if p.is_dir() {
                        dirs_to_add.push(p_str);
                    } else if let Some(parent) = Path::new(&p_str).parent() {
                        dirs_to_add.push(parent.to_string_lossy().to_string());
                    }
                }
                dirs_to_add.sort();
                dirs_to_add.dedup();
                if let Some(first_dir) = dirs_to_add.first() {
                    let name = Path::new(first_dir)
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| first_dir.clone());
                    if let Ok(sid) = u_drop.db().add_source(&name, first_dir, true, true) {
                        u_drop.refresh_lists();
                        u_drop.navigate(PageView::Source(sid));
                        u_drop.start_scan_for_source(Some(sid));
                        u_drop.show_toast(format!("已从拖放导入目录「{name}」并开始扫描（只读索引）"), false);
                    }
                }
            })
            .child(shell::sidebar(u))
            .child(views_browse::main_router(u))
            .child(
                when(
                    move || u.inspector_id.get().is_some(),
                    move || panels::inspector_slot(u),
                ),
            );
    
        let root = view()
            .flex_1()
            .w_full()
            .flex_col()
            .bg(move || Theme::of(u.dark.get()).bg)
            .child(chrome)
            .child(workspace)
            // 所有浮层直接作为根节点的绝对定位子层，避免被中间容器裁切
            .child(when(move || u.palette_open.get(), move || panels::palette_layer(u)))
            .child(when(move || u.preview_id.get().is_some(), move || panels::preview_layer(u)))
            .child(when(move || u.filter_drawer.get(), move || panels::filter_drawer_layer(u)))
            .child(when(move || u.task_drawer.get(), move || panels::task_drawer_layer(u)))
            .child(when(move || u.modal.get() == Some(ModalKind::AddDir), move || panels::add_dir_modal(u)))
            .child(when(move || u.modal.get() == Some(ModalKind::NewCollection), move || panels::new_collection_modal(u)))
            .child(when(move || u.modal.get() == Some(ModalKind::BatchTag), move || panels::batch_tag_modal(u)))
            .child(when(
                move || matches!(u.modal.get(), Some(ModalKind::RemoveSource(_, _))),
                move || panels::remove_source_modal(u),
            ))
            .child(when(
                move || matches!(u.modal.get(), Some(ModalKind::EditExclusions(_, _))),
                move || panels::edit_excl_modal(u),
            ))
            .child(panels::toast_layer(u));
    
        root
    };

    app_window()
        .id("main")
        .title("映集 ReelSet")
        .attributes(move || {
            let mut a = base_attrs.clone();
            a.close_on_press = Some(!u_close.close_to_tray.get());
            a
        })
        .on_close_press(move |_| {
            if u_close.close_to_tray.get() {
                current_window().hide();
            }
        })
        .default_size(Size::new(px(1440.0), px(900.0)))
        .content(move || {
            when(move || u.dark.get(), content_view).otherwise(content_view)
        })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, mpsc};
    use std::time::{Duration, Instant};

    use rusqlite::params;

    use crate::db::{Db, open_conn};
    use crate::model::{FilterState, MediaItem, PageView, SortKey};
    use crate::scanner::{Sha256, WorkerEvent, create_sample_library, start_scan, wildcard_match};

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("reelset-test-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn test_item() -> MediaItem {
        MediaItem {
            id: 1, source_id: 1, path: r"D:\素材\冰岛 RAW.RAF".into(),
            file_name: "冰岛 RAW.RAF".into(), name: "冰岛".into(), ext: "RAF".into(),
            category: "image".into(), size: 1024, mtime: 0, added_at: "2026-12-25".into(),
            rating: 5, favorite: true, color: "orange".into(), tags: vec!["冰岛".into()], offline: false,
        }
    }

    #[test]
    fn search_query_syntax_supports_chinese_and_operators() {
        let mut item = test_item();
        item.tags = vec!["冰岛".into(), "风光".into()];
        assert!(crate::model::matches_query(&item, "冰岛"));
        assert!(crate::model::matches_query(&item, "type:image ext:raw"));
        assert!(crate::model::matches_query(&item, "tag:冰岛 fav:true"));
        assert!(!crate::model::matches_query(&item, "type:video"));
        item.ext = "MP4".into();
        item.category = "video".into();
        assert!(crate::model::matches_query(&item, "type:video ext:mp4"));
    }

    #[test]
    fn sort_preference_persists_per_category_across_reopen() {
        use crate::model::SortSpec;
        use crate::ui_state::{load_saved_sort, sort_pref_key};
        let dir = temp_dir("sort-pref");
        let path = dir.join("sort.db");
        let cat_img = PageView::Category("image".into());
        let cat_vid = PageView::Category("video".into());
        assert_ne!(sort_pref_key(&cat_img), sort_pref_key(&cat_vid));
        let spec_name_asc = SortSpec { key: SortKey::Name, asc: true };
        let spec_size_desc = SortSpec { key: SortKey::Size, asc: false };
        {
            let db = Db::open(path.clone());
            assert_eq!(load_saved_sort(&db, &cat_img), SortSpec::new(SortKey::DateAdded));
            db.set_setting(&sort_pref_key(&cat_img), &spec_name_asc.code());
            db.set_setting(&sort_pref_key(&cat_vid), &spec_size_desc.code());
            assert_eq!(load_saved_sort(&db, &PageView::All), SortSpec::new(SortKey::DateAdded));
        }
        // 重新打开数据库模拟重启软件（字段与方向都恢复）
        {
            let db2 = Db::open(path.clone());
            assert_eq!(load_saved_sort(&db2, &cat_img), spec_name_asc);
            assert_eq!(load_saved_sort(&db2, &cat_vid), spec_size_desc);
            assert_eq!(load_saved_sort(&db2, &PageView::All), SortSpec::new(SortKey::DateAdded));
        }
        // 兼容旧版只存字段名的格式
        assert_eq!(SortSpec::from_code("name"), Some(SortSpec { key: SortKey::Name, asc: true }));
        assert_eq!(SortSpec::from_code("date_added"), Some(SortSpec { key: SortKey::DateAdded, asc: false }));
        assert_eq!(SortSpec::from_code("modified:desc"), Some(SortSpec { key: SortKey::Modified, asc: false }));
        assert_eq!(SortSpec::from_code("modified:asc"), Some(SortSpec { key: SortKey::Modified, asc: true }));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sort_direction_and_modified_sql_ordering_work() {
        use crate::model::SortSpec;
        let dir = temp_dir("sort-dir");
        let path = dir.join("test.db");
        let db = Db::open(path.clone());
        let sid = db.add_source("测试", r"D:\排序测试", true, false).unwrap();
        let conn = open_conn(&path).unwrap();
        // (文件名, 大小, mtime, 评分)
        let rows = [
            ("b_中.txt", 30, 2000, 1),
            ("a_小.txt", 10, 1000, 5),
            ("c_大.txt", 50, 3000, 3),
            ("d_最新.txt", 20, 4000, 2),
        ];
        for (idx, (name, size, mtime, rating)) in rows.iter().enumerate() {
            conn.execute(
                "INSERT INTO items(source_id,path,file_name,name,ext,category,size,mtime,rating,offline,last_seen) VALUES (?1,?2,?3,?4,'TXT','doc',?5,?6,?7,0,1)",
                params![sid, format!(r"D:\排序测试\{}", name), name, format!("n{idx}"), size, mtime, rating],
            ).unwrap();
        }
        drop(conn);

        let names = |spec: SortSpec| -> Vec<String> {
            db.query_items_page(&PageView::All, "", &FilterState::default(), spec, 0, 100).into_iter().map(|i| i.file_name).collect()
        };
        let modified_desc = names(SortSpec { key: SortKey::Modified, asc: false });
        assert_eq!(modified_desc, vec!["d_最新.txt", "c_大.txt", "b_中.txt", "a_小.txt"]);
        let modified_asc = names(SortSpec { key: SortKey::Modified, asc: true });
        assert_eq!(modified_asc, vec!["a_小.txt", "b_中.txt", "c_大.txt", "d_最新.txt"]);
        assert_eq!(names(SortSpec { key: SortKey::Name, asc: true })[0], "a_小.txt");
        assert_eq!(names(SortSpec { key: SortKey::Name, asc: false })[0], "d_最新.txt");
        assert_eq!(names(SortSpec { key: SortKey::Size, asc: true })[0], "a_小.txt");
        assert_eq!(names(SortSpec { key: SortKey::Size, asc: false })[0], "c_大.txt");
        assert_eq!(names(SortSpec { key: SortKey::Rating, asc: true })[0], "b_中.txt");

        // 分页与方向组合不重复、不漏项
        let page1 = db.query_items_page(&PageView::All, "", &FilterState::default(), SortSpec { key: SortKey::Modified, asc: false }, 0, 2);
        let page2 = db.query_items_page(&PageView::All, "", &FilterState::default(), SortSpec { key: SortKey::Modified, asc: false }, 2, 2);
        assert_eq!(page1[0].file_name, "d_最新.txt");
        assert_eq!(page2[0].file_name, "b_中.txt");
        assert_eq!(page2[1].file_name, "a_小.txt");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wildcard_and_sha256_vectors_are_exact() {
        assert!(wildcard_match("*.tmp", "Draft_01.TMP"));
        assert!(wildcard_match("node_modules", "node_modules"));
        assert!(wildcard_match("*.cr?", "a.cr3"));
        assert!(!wildcard_match("*.tmp", "photo.jpg"));

        // 已知 SHA-256 测试向量
        let mut h = Sha256::new();
        h.update(b"");
        let empty_hex = hex_string(&h.finalize());
        assert_eq!(empty_hex, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");

        let mut h2 = Sha256::new();
        h2.update(b"a");
        h2.update(b"b");
        h2.update(b"c");
        assert_eq!(hex_string(&h2.finalize()), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    fn hex_string(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }

    #[test]
    fn db_preserves_user_metadata_across_rescan() {
        let dir = temp_dir("db");
        let db = Db::open(dir.join("test.db"));
        let sid = db.add_source("摄影", r"D:\素材", true, false).unwrap();
        let conn = open_conn(&dir.join("test.db")).unwrap();
        let insert = "INSERT INTO items(source_id,path,file_name,name,ext,category,size,mtime,added_at,offline,last_seen) VALUES (?1,?2,?3,?4,'RAF','image',1024,0,date('now','localtime'),0,10)
                      ON CONFLICT(path) DO UPDATE SET size=excluded.size, last_seen=excluded.last_seen, offline=0";
        conn.execute(insert, params![sid, r"D:\素材\冰岛 RAW.RAF", "冰岛 RAW.RAF", "冰岛"]).unwrap();
        let id: i64 = conn.query_row("SELECT id FROM items WHERE path=?1", params![r"D:\素材\冰岛 RAW.RAF"], |r| r.get(0)).unwrap();
        drop(conn);

        db.set_rating(id, 5);
        db.set_favorite(id, true);
        db.set_color(id, "orange");
        db.add_tag(id, "冰岛");

        // 再次扫描写入新文件大小（模拟文件修改）
        let conn = open_conn(&dir.join("test.db")).unwrap();
        conn.execute(insert, params![sid, r"D:\素材\冰岛 RAW.RAF", "冰岛 RAW.RAF", "冰岛"]).unwrap();
        drop(conn);

        let it = db.item_by_id(id).expect("item exists");
        assert_eq!(it.rating, 5);
        assert!(it.favorite);
        assert_eq!(it.color, "orange");
        assert_eq!(it.tags, vec!["冰岛".to_string()]);

        let found = db.query_items(&PageView::Category("image".into()), "tag:冰岛", &FilterState::default(), SortKey::DateAdded);
        assert_eq!(found.len(), 1);
        drop(db);
        std::thread::sleep(Duration::from_millis(150));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn end_to_end_sample_generation_and_real_scan() {
        let dir = temp_dir("scan");
        let sample_root = create_sample_library(&dir).expect("generate sample library");
        assert!(sample_root.join("视频片段/Aurora_Broll_样片.mp4").is_file());
        assert!(sample_root.join("node_modules/should_be_excluded.jpg").is_file());

        let db_path = dir.join("reelset.db");
        let db = Db::open(db_path.clone());
        let sid = db.add_source("示例测试库", &sample_root.to_string_lossy(), true, false).unwrap();
        let rules = db.get_rules();
        let excls = db.list_exclusions();
        drop(db);

        let (tx, rx) = mpsc::channel();
        let started = start_scan(
            db_path.clone(),
            Some(vec![sid]),
            None,
            rules,
            excls,
            crate::scanner::ActiveTask { cancel: Arc::new(AtomicBool::new(false)), pause: Arc::new(AtomicBool::new(false)) },
            tx,
        );
        assert!(started, "background scan thread should start");

        let deadline = Instant::now() + Duration::from_secs(20);
        let mut done = false;
        while Instant::now() < deadline {
            match rx.recv_timeout(Duration::from_millis(300)) {
                Ok(WorkerEvent::ScanDone { found, cancelled, .. }) => {
                    assert!(!cancelled);
                    assert_eq!(found, 10, "default rules should index exactly 7 SVG + 2 WAV + 1 MP4 = 10 files (subtitles/pdf rules off), got {found}");
                    done = true;
                    break;
                }
                Ok(WorkerEvent::Progress(_)) => {}
                Ok(_) => {}
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(_) => break,
            }
        }
        assert!(done, "scan should complete within 20s");

        let db2 = Db::open(db_path.clone());
        let items = db2.query_items(&PageView::All, "", &FilterState::default(), SortKey::DateAdded);
        assert!(items.iter().any(|i| i.ext == "MP4" && i.category == "video"), "scanned mp4 present");
        assert!(items.iter().any(|i| i.ext == "WAV" && i.category == "audio"), "scanned wav present");
        assert!(items.iter().any(|i| i.ext == "SVG" && i.category == "image"), "scanned svg present");
        assert!(items.iter().all(|i| !i.path.contains("node_modules")), "excluded node_modules never indexed");

        // 重扫且删除一个文件 -> 旧索引不删除而是标记离线（非破坏策略）
        std::fs::remove_file(sample_root.join("字幕与清单/歌词字幕示例.lrc")).ok();
        // LRC 在字幕规则关闭时本就不会入库；改为检查删除一个已索引 SVG 后标为离线
        let target = sample_root.join("设计参考/LEAF_MACRO_07.svg");
        std::fs::remove_file(&target).ok();
        let rules2 = db2.get_rules();
        let (tx2, rx2) = mpsc::channel();
        start_scan(db_path.clone(), Some(vec![sid]), None, rules2, vec!["node_modules".into()], crate::scanner::ActiveTask { cancel: Arc::new(AtomicBool::new(false)), pause: Arc::new(AtomicBool::new(false)) }, tx2);
        let deadline2 = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline2 {
            if let Ok(WorkerEvent::ScanDone { .. }) = rx2.recv_timeout(Duration::from_millis(300)) {
                break;
            }
        }
        let db3 = Db::open(db_path.clone());
        let all_after = db3.query_items(&PageView::All, "", &FilterState::default(), SortKey::DateAdded);
        assert!(!all_after.iter().any(|i| i.path.contains("LEAF_MACRO_07.svg")), "deleted source file must be removed from index on forced rescan");
        assert_eq!(all_after.len(), 9, "remaining 9 existing files stay indexed after deletion");
        // 同时验证 reconcile_source 实时对账逻辑也能直接删除不存在的文件并保留标签
        let target_id2 = all_after[0].id;
        db3.set_rating(target_id2, 4);
        db3.add_tag(target_id2, "保留标签测试");
        let first_path = all_after[0].path.clone();
        std::fs::remove_file(&first_path).ok();
        let _ = crate::scanner::reconcile_source(&open_conn(&db_path).unwrap(), sid, &sample_root, true, &db3.get_rules(), &db3.list_exclusions());
        let after_reconcile = db3.query_items(&PageView::All, "", &FilterState::default(), SortKey::DateAdded);
        assert!(!after_reconcile.iter().any(|i| i.id == target_id2), "reconcile_source must remove deleted file immediately");
        assert_eq!(after_reconcile.len(), 8, "8 remaining files indexed after second deletion");

        drop((db2, db3));
        std::thread::sleep(Duration::from_millis(250));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pagination_pages_and_search_counts_are_exact() {
        let dir = temp_dir("page");
        let db_path = dir.join("page.db");
        let db = Db::open(db_path);
        let sid = db.add_source("分页源", r"D:/测试/分页", true, true).unwrap();
        let conn = open_conn(&dir.join("page.db")).unwrap();
        // 25 个文件故意设置相同 added_at，验证二级排序键 i.id 保证翻页稳定不重复
        for i in 0..25u32 {
            conn.execute(
                "INSERT INTO items(source_id,path,file_name,name,ext,category,size,mtime,added_at,offline,last_seen) VALUES (?1,?2,?3,?4,'JPG','image',100,0,'2026-12-25',0,1)",
                params![sid, format!(r"D:/测试/分页/photo_{i:02}.jpg"), format!("photo_{i:02}.jpg"), format!("photo_{i:02}")],
            ).unwrap();
        }
        drop(conn);

        assert_eq!(db.count_items(&PageView::All, "", &FilterState::default()), 25);
        let p1 = db.query_items_page(&PageView::All, "", &FilterState::default(), SortKey::Name, 0, 10);
        let p2 = db.query_items_page(&PageView::All, "", &FilterState::default(), SortKey::Name, 10, 10);
        let p3 = db.query_items_page(&PageView::All, "", &FilterState::default(), SortKey::Name, 20, 10);
        assert_eq!((p1.len(), p2.len(), p3.len()), (10, 10, 5));
        let ids: std::collections::HashSet<i64> = p1.iter().chain(p2.iter()).chain(p3.iter()).map(|i| i.id).collect();
        assert_eq!(ids.len(), 25, "no duplicates across pages despite identical added_at");
        assert_eq!(p1[0].file_name, "photo_00.jpg");
        assert_eq!(p3.last().unwrap().file_name, "photo_24.jpg");

        // 关键词搜索后分页与计数一致（经过 Rust matches_query 过滤）
        let target_id = p1[3].id;
        db.add_tag(target_id, "冰岛");
        assert_eq!(db.count_items(&PageView::All, "tag:冰岛", &FilterState::default()), 1);
        let sp = db.query_items_page(&PageView::All, "tag:冰岛", &FilterState::default(), SortKey::Name, 0, 10);
        assert_eq!(sp.len(), 1);
        assert_eq!(sp[0].id, target_id);
        // 分页第 2 页对仅 1 条结果应为空
        assert!(db.query_items_page(&PageView::All, "tag:冰岛", &FilterState::default(), SortKey::Name, 1, 10).is_empty());

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn targeted_remove_deletes_files_and_dir_children_not_sibling_prefix() {
        let dir = temp_dir("del");
        let db_path = dir.join("del.db");
        let db = Db::open(db_path.clone());
        let root = dir.join("素材");
        let photos = root.join("photos");
        let photos2 = root.join("photos2");
        std::fs::create_dir_all(&photos).unwrap();
        std::fs::create_dir_all(&photos2).unwrap();
        let sid = db.add_source("删除源", &root.to_string_lossy(), true, true).unwrap();
        let conn = open_conn(&db_path).unwrap();
        for p in [photos.join("a.jpg"), photos.join("b.jpg"), photos2.join("c.jpg")] {
            // 不在磁盘写入文件（模拟已被删除的文件）
            conn.execute(
                "INSERT INTO items(source_id,path,file_name,name,ext,category,size,mtime,added_at,offline,last_seen) VALUES (?1,?2,'x.jpg','x','JPG','image',10,0,'2026-12-25',0,1)",
                params![sid, p.to_string_lossy().to_string()],
            ).unwrap();
        }
        drop(conn);
        let items_before = db.query_items(&PageView::All, "", &FilterState::default(), SortKey::Name);
        assert_eq!(items_before.len(), 3);
        let a_item = items_before.iter().find(|i| i.path.contains("photos\\a.jpg")).unwrap();
        db.add_tag(a_item.id, "临时标签X");

        // 按目录 photos 删除：只应删掉 photos 下 2 个文件，绝不能误删同前缀的 photos2\c.jpg
        let mut set = std::collections::HashSet::new();
        set.insert(photos.to_string_lossy().to_string());
        let removed = crate::scanner::remove_paths_from_index(&open_conn(&db_path).unwrap(), &set);
        assert_eq!(removed, 2, "two files under deleted folder removed");

        let after = db.query_items(&PageView::All, "", &FilterState::default(), SortKey::Name);
        assert_eq!(after.len(), 1);
        assert!(after[0].path.contains("photos2"), "sibling folder photos2 must not be affected");
        // 孤儿标签已清理
        assert_eq!(db.query_items(&PageView::All, "tag:临时标签X", &FilterState::default(), SortKey::Name).len(), 0);

        let _ = std::fs::remove_dir_all(dir);
    }

}
