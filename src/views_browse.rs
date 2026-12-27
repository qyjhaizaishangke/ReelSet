
use nsh_core::color::{rgb, rgba};
use nsh_core::prelude::*;

use crate::model::{LayoutMode, MediaItem, PageView};
use crate::theme::{Theme, cat_color, cat_glyph, cat_label};
use crate::ui_state::Ui;
use crate::widgets::{badge, btn, btn_sm, chip, text_input};

pub fn main_router(u: Ui) -> View {
    let u_ov = u;
    let u_br = u;
    let u_co = u;
    let u_du = u;
    let u_se = u;
    view()
        .flex_1()
        .h_full()
        .bg(move || Theme::of(u.dark.get()).bg)
        .transition_colors()
        .duration(220.0)
        .child(when(move || u_ov.view.get() == PageView::Overview, move || overview_view(u_ov)))
        .child(when(move || u_br.is_browsing(), move || browsing_view(u_br)))
        .child(when(move || u_co.view.get() == PageView::Collections, move || collections_view(u_co)))
        .child(when(move || u_du.view.get() == PageView::Duplicates, move || duplicates_view(u_du)))
        .child(when(move || u_se.view.get() == PageView::Settings, move || crate::views_settings::settings_view(u_se)))
}

pub fn page_scroll_pub(child: View) -> View {
    page_scroll(child)
}

fn page_scroll(child: View) -> View {
    view().flex_1().h_full().child(scroll().flex_1().smooth_wheel(true).child(child.w_full().px(px(24.0)).pt(px(20.0)).pb(px(60.0))))
}

// ---------------- 媒体总览 ----------------

fn overview_view(u: Ui) -> View {
    let d = u.dark.get();
    let t = Theme::of(d);
    let u_add = u.clone();
    let u_all = u.clone();

    let banner = view()
        .rounded(px(16.0))
        .p(px(26.0))
        .mb(px(20.0))
        .bg(rgb(0x2b2230))
        .border_1()
        .border_color(rgba(0xffffff22))
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(20.0))
        .child(
            view()
                .flex_col()
                .gap(px(9.0))
                .flex_1()
                .child(text("REELSET · 本地多媒体资产库").text_size(px(11.0)).font_weight(FontWeight(600)).text_color(rgb(0xff9b7f)))
                .child(text("把散落各处的灵感，收进一座映集。").text_size(px(25.0)).font_weight(FontWeight(700)).text_color(rgb(0xf7f3ed)))
                .child(
                    text("自动读取你指定目录里的图片、音频、视频与更多素材，按大类清晰归位。原文件始终留在原位，标签、评分与合集只写入本地索引。")
                        .text_size(px(12.5))
                        .text_color(rgba(0xf7f3edb3))
                        .line_height(px(20.0)),
                )
                .child(
                    view()
                        .flex_row()
                        .gap(px(9.0))
                        .mt(px(4.0))
                        .child(btn("＋ 添加管理目录", t.accent, rgb(0xffffff), move || u_add.open_add_dir_modal()))
                        .child(btn("浏览全部媒体 ›", rgb(0x3d3346), rgb(0xffffff), move || u_all.navigate(PageView::All))),
                )
                .child(text("✓ 非破坏式管理 · 本地离线索引 · 从不自动删除或移动原文件").text_size(px(11.0)).text_color(rgba(0xf7f3ed99))),
        )
        .child(
            view()
                .w(px(250.0))
                .h(px(150.0))
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(6.0))
                .child(fan_card("▣", rgb(0x34495e), -8.0))
                .child(fan_card("▶", rgb(0x7a3b4b), 0.0))
                .child(fan_card("♫", rgb(0x3b4f68), 8.0)),
        );

    let empty_panel = when(
        {
            let u = u.clone();
            move || u.count_of("__all") == 0
        },
        {
            let u = u.clone();
            move || {
                let ut = Theme::of(u.dark.get());
                view()
                    .mb(px(20.0))
                    .rounded(px(12.0))
                    .p(px(16.0))
                    .bg(t.accent_soft)
                    .border_1()
                    .border_color(t.accent_border)
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(16.0))
                    .child(
                        view()
                            .flex_col()
                            .gap(px(4.0))
                            .child(text("媒体库还没有索引文件").text_size(px(13.5)).font_weight(FontWeight(650)).text_color(ut.accent))
                            .child(text("在设置里添加你的真实素材目录，映集只建立索引、绝不改动或移动原始文件。").text_size(px(11.5)).text_color(ut.text2)),
                    )
                    .child(
                        view()
                            .flex_row()
                            .gap(px(8.0))
                            .child(btn_sm("添加管理目录", ut.accent, rgb(0xffffff), move || {
                                u.open_add_dir_modal();
                            }))
                            .child(btn_sm("前往设置", ut.panel2, ut.text, move || {
                                u.open_settings_tab(crate::model::SettingsTab::Directories);
                            })),
                    )
            }
        },
    );

    // 八大分类卡片（4 列 × 2 行）
    let mut cat_rows = view().flex_col().gap(px(12.0)).mb(px(22.0));
    let cat_keys: Vec<&str> = vec!["image", "audio", "video", "font", "design", "model", "doc", "subtitle", "archive"];
    for chunk in cat_keys.chunks(3) {
        let mut row = view().flex_row().gap(px(12.0)).w_full();
        for cat in chunk {
            row = row.child(category_card(&u, cat));
        }
        cat_rows = cat_rows.child(row);
    }

    // 最近添加（最多 8 张，两排各 4 张）
    let mut recent_rows = view().flex_col().gap(px(12.0)).mb(px(20.0));
    for row_i in 0..2 {
        let start = row_i * 4;
        let mut row = view().flex_row().gap(px(12.0)).w_full();
        for col_i in 0..4 {
            let u_cell = u.clone();
            let idx = start + col_i;
            row = row.child(
                view()
                    .flex_1()
                    .child(
                        when(
                            move || {
                                let items = u_cell.db().recent_items(8);
                                u_cell.rev.get();
                                items.len() > idx
                            },
                            {
                                let u_r = u.clone();
                                move || {
                                    let list = u_r.db().recent_items(8);
                                    let item = list.get(idx).cloned().unwrap_or_else(dummy_item);
                                    mini_recent_card(u_r.clone(), item)
                                }
                            },
                        ),
                    ),
            );
        }
        recent_rows = recent_rows.child(row);
    }

    let content = view()
        .flex_col()
        .child(banner)
        .child(empty_panel)
        .child(section_title(&u, "媒体分类", "按大类自动归位，点选进入专属视图"))
        .child(cat_rows)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .mt(px(4.0))
                .mb(px(12.0))
                .child(text("最近添加").text_size(px(15.0)).font_weight(FontWeight(640)).text_color(t.text))
                .child(btn_sm("查看全部 ›", t.panel2, t.text2, {
                    let u = u.clone();
                    move || u.navigate(PageView::Recent)
                })),
        )
        .child(recent_rows)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .mb(px(12.0))
                .child(text("精选合集").text_size(px(15.0)).font_weight(FontWeight(640)).text_color(t.text))
                .child(btn_sm("全部合集 ›", t.panel2, t.text2, {
                    let u = u.clone();
                    move || u.navigate(PageView::Collections)
                })),
        )
        .child(
            view()
                .flex_row()
                .gap(px(12.0))
                .child(when({
                    let u = u.clone();
                    move || u.collections.get().is_empty()
                }, {
                    let u = u.clone();
                    move || {
                        let t2 = Theme::of(u.dark.get());
                        view().flex_1().rounded(px(12.0)).p(px(18.0)).bg(t2.card).border_1().border_color(t2.border)
                            .child(text("还没有合集。进入「精选合集」新建一个，把不同目录里的灵感串在一起。").text_size(px(12.0)).text_color(t2.muted))
                    }
                }))
                .child(when({
                    let u = u.clone();
                    move || !u.collections.get().is_empty()
                }, move || {
                    let mut row = view().flex_row().gap(px(12.0)).flex_1();
                    for c in u.collections.get().into_iter().take(3) {
                        row = row.child(collection_card(u.clone(), c));
                    }
                    row
                })),
        );

    page_scroll(content)
}

fn fan_card(glyph: &str, bg: nsh_core::color::Rgba, angle_deg: f32) -> View {
    view()
        .w(px(78.0))
        .h(px(104.0))
        .rounded(px(10.0))
        .bg(bg)
        .border_2()
        .border_color(rgba(0xffffffd9))
        .rotate(nsh_core::geometry::deg(angle_deg))
        .items_center()
        .justify_center()
        .child(text(glyph.to_owned()).text_size(px(26.0)).text_color(rgba(0xffffffcc)))
}

fn dummy_item() -> MediaItem {
    MediaItem {
        id: -1, source_id: 0, path: String::new(), file_name: String::new(), name: String::new(),
        ext: String::new(), category: "image".into(), size: 0, mtime: 0, added_at: String::new(),
        rating: 0, favorite: false, color: String::new(), tags: Vec::new(), offline: false,
    }
}

fn section_title(u: &Ui, title: &str, sub: &str) -> View {
    let t = Theme::of(u.dark.get());
    view()
        .flex_row()
        .items_baseline()
        .gap(px(10.0))
        .mb(px(12.0))
        .child(text(title.to_owned()).text_size(px(15.0)).font_weight(FontWeight(640)).text_color(t.text))
        .child(text(sub.to_owned()).text_size(px(11.5)).text_color(t.muted))
}

fn category_card(u: &Ui, cat: &str) -> View {
    let t = Theme::of(u.dark.get());
    let cc = rgb(cat_color(cat));
    let glyph = cat_glyph(cat);
    let sample = match cat {
        "image" => ".JPG · .RAW · .SVG",
        "audio" => ".MP3 · .FLAC · .WAV",
        "video" => ".MP4 · .MOV · .MKV",
        "font" => ".TTF · .OTF",
        "design" => ".PSD · .AI · .SKETCH",
        "model" => ".GLB · .FBX",
        "doc" => ".PDF · .TXT · .MD · .DOCX",
        "subtitle" => ".SRT · .ASS",
        "archive" => ".ZIP · .7Z · .RAR",
        _ => ".JPG",
    };
    let cat_s = cat.to_owned();
    view()
        .flex_1()
        .h(px(122.0))
        .rounded(px(13.0))
        .p(px(14.0))
        .bg(t.card)
        .border_1()
        .border_color(t.border)
        .hover(|s| s.opacity(0.9))
        .transition_transform()
        .duration(180.0)
        .on_press({
            let u = u.clone();
            move || u.navigate_category(&cat_s)
        })
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .mb(px(14.0))
                .child(
                    view()
                        .w(px(32.0))
                        .h(px(32.0))
                        .rounded(px(9.0))
                        .bg(cat_soft(cat))
                        .items_center()
                        .justify_center()
                        .child(text(glyph).text_size(px(13.0)).text_color(cc).font_weight(FontWeight(700))),
                )
                .child(text(sample).text_size(px(9.5)).text_color(t.muted)),
        )
        .child(
            view()
                .flex_row()
                .items_baseline()
                .gap(px(8.0))
                .child(text(cat_label(cat)).text_size(px(14.0)).font_weight(FontWeight(620)).text_color(t.text))
                .child(text({
                    let u = u.clone();
                    let k = cat.to_owned();
                    move || u.count_of(&k).to_string()
                }).text_size(px(17.0)).font_weight(FontWeight(700)).text_color(cc)),
        )
        .child(text(cat_desc(cat)).text_size(px(10.5)).text_color(t.muted).mt(px(5.0)).truncate())
}

fn cat_soft(cat: &str) -> nsh_core::color::Rgba {
    let hex = cat_color(cat);
    rgba(((hex as u64) << 8 | 0x24) as u32)
}

fn cat_desc(cat: &str) -> &'static str {
    match cat {
        "image" => "照片、插画、动图与 RAW 原片",
        "audio" => "音乐、音效、播客与录音",
        "video" => "成片、素材片段与录屏",
        "font" => "字库文件与可变字体",
        "design" => "分层稿与矢量设计源文件",
        "model" => "模型、网格与材质包",
        "doc" => "PDF / EPUB 电子书与 TXT / MD / Word 文档",
        "subtitle" => "SRT / ASS 字幕与 LRC 歌词文件",
        "archive" => "ZIP / 7Z / RAR 压缩文件（仅索引不解压）",
        _ => "多媒体素材文件",
    }
}

fn collection_card(u: Ui, c: crate::model::Collection) -> View {
    let t = Theme::of(u.dark.get());
    let cid = c.id;
    view()
        .flex_1()
        .rounded(px(13.0))
        .p(px(16.0))
        .bg(t.card)
        .border_1()
        .border_color(t.border)
        .hover(|s| s.opacity(0.88))
        .on_press(move || u.navigate(PageView::CollectionDetail(cid)))
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_center()
                .mb(px(8.0))
                .child(text("▤").text_size(px(16.0)).text_color(t.accent))
                .child(badge(format!("{} 项", c.count), t.accent_soft, t.accent)),
        )
        .child(text(c.name).text_size(px(13.5)).font_weight(FontWeight(640)).text_color(t.text).truncate())
        .child(text(c.note).text_size(px(11.0)).text_color(t.muted).mt(px(4.0)).truncate())
}

fn mini_recent_card(u: Ui, item: MediaItem) -> View {
    let t = Theme::of(u.dark.get());
    let id = item.id;
    let name = item.file_name.clone();
    let meta = format!("{} · {}", item.ext, item.format_size());
    view()
        .h(px(158.0))
        .rounded(px(11.0))
        .bg(t.card)
        .border_1()
        .border_color(t.border)
        .overflow_hidden()
        .hover(|s| s.opacity(0.92))
        .on_press(move |e: &PressEvent| {
            u.inspector_id.set(Some(id));
            if e.clicks >= 2 {
                u.open_preview(id);
            }
        })
        .child(thumb_view(&item, 104.0))
        .child(
            view()
                .p(px(9.0))
                .child(text(name).text_size(px(11.5)).font_weight(FontWeight(550)).text_color(t.text).truncate())
                .child(text(meta).text_size(px(10.0)).text_color(t.muted).mt(px(3.0)).truncate()),
        )
}

// ---------------- 缩略图渲染 ----------------

fn thumb_view(item: &MediaItem, height: f32) -> View {
    let cc = rgb(cat_color(&item.category));
    let box_v = view().w_full().h(px(height)).overflow_hidden().bg(rgb(0x151720)).relative();
    if item.can_image_preview() {
        box_v.child(image(item.path.clone()).w_full().h_full().object_fit(ResizeMode::Cover))
    } else {
        box_v
            .bg(cat_soft(&item.category))
            .items_center()
            .justify_center()
            .child(text(cat_glyph(&item.category)).text_size(px(30.0)).text_color(cc).font_weight(FontWeight(700)))
    }
}

// ---------------- 分类浏览 / 全部媒体 / 来源 / 智能视图 ----------------

fn view_header_info(u: &Ui) -> (String, String, String, u32) {
    match u.view.get() {
        PageView::All => ("全部媒体".into(), "所有已纳入索引的媒体文件，原文件始终保留在磁盘原位".into(), "▦".into(), 0xf06b4f),
        PageView::Category(c) => {
            let count = u.count_of(&c);
            (
                cat_label(&c).to_owned(),
                format!("{} · 已索引 {} 个文件", cat_desc(&c), count),
                cat_glyph(&c).to_owned(),
                cat_color(&c),
            )
        }
        PageView::Recent => ("最近添加".into(), "按收录进映集的时间倒序排列，文件修改日期保持不变".into(), "◷".into(), 0xf06b4f),
        PageView::Favorites => ("我的收藏".into(), "你在任意目录或分类中标记为心形的媒体".into(), "♡".into(), 0xef6461),
        PageView::Source(id) => {
            let s = u.db().list_sources().into_iter().find(|s| s.id == id);
            match s {
                Some(s) => (s.name.clone(), format!("{} · {}", s.path, if s.online { "在线" } else { "磁盘未挂载（恢复后自动同步）" }), "▰".into(), 0x63b3ff),
                None => ("来源目录".into(), "目录已移除".into(), "▰".into(), 0x63b3ff),
            }
        }
        PageView::CollectionDetail(cid) => {
            let c = u.db().list_collections().into_iter().find(|c| c.id == cid);
            match c {
                Some(c) => (c.name, format!("{} · 只保存引用关系，不复制文件", c.note), "▤".into(), 0xf06b4f),
                None => ("合集".into(), "".into(), "▤".into(), 0xf06b4f),
            }
        }
        _ => ("媒体库".into(), String::new(), "▦".into(), 0xf06b4f),
    }
}

fn browsing_view(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let header = view()
        .flex_row()
        .items_center()
        .justify_between()
        .mb(px(14.0))
        .child(
            view()
                .flex_col()
                .gap(px(5.0))
                .flex_1()
                .child(when({
                    move || matches!(u.view.get(), PageView::CollectionDetail(_) | PageView::Source(_))
                }, {
                    move || view().flex_row().w_full().child(btn_sm("‹ 返回", Theme::of(u.dark.get()).panel2, Theme::of(u.dark.get()).text2, {
                        move || {
                            if matches!(u.view.get(), PageView::CollectionDetail(_)) {
                                u.navigate(PageView::Collections);
                            } else {
                                u.navigate(PageView::All);
                            }
                        }
                    }).w(px(76.0)))
                }))
                .child(text({
                    let u = u.clone();
                    move || view_header_info(&u).0
                }).text_size(px(23.0)).font_weight(FontWeight(680)).text_color(t.text))
                .child(text({
                    let u = u.clone();
                    move || view_header_info(&u).1
                }).text_size(px(12.0)).text_color(t.muted)),
        )
        .child(
            view()
                .flex_row()
                .gap(px(8.0))
                .child(btn_sm("＋ 添加目录", t.accent, rgb(0xffffff), {
                    let u = u.clone();
                    move || u.open_add_dir_modal()
                }))
                .child(btn_sm("↻ 重新扫描", t.panel2, t.text, {
                    let u = u.clone();
                    move || u.start_all_scan()
                })),
        );

    let disabled_banner = when(
        move || {
            if let PageView::Category(c) = u.view.get() {
                let rules = u.rules.get();
                let matching: Vec<_> = rules.iter().filter(|r| r.cat == c).collect();
                !matching.is_empty() && !matching.iter().any(|r| r.enabled)
            } else {
                false
            }
        },
        move || {
            let t2 = Theme::of(u.dark.get());
            view()
                .mb(px(12.0))
                .rounded(px(10.0))
                .p(px(11.0))
                .bg(t2.accent_soft)
                .border_1()
                .border_color(t2.accent_border)
                .flex_row()
                .items_center()
                .justify_between()
                .child(text("此分类当前未开启自动扫描规则；下方仅展示已索引的历史文件（已索引内容不会被删除）。").text_size(px(11.5)).text_color(t2.text))
                .child(btn_sm("开启此分类扫描", t2.accent, rgb(0xffffff), {
                    let u = u.clone();
                    move || {
                        if let PageView::Category(c) = u.view.get() {
                            for r in u.db().get_rules().iter().filter(|r| r.cat == c) {
                                u.db().set_rule_enabled(&r.key, true);
                            }
                            u.refresh_lists();
                            u.show_toast("已开启该分类的扫描规则", false);
                        }
                    }
                }))
        },
    );

    view()
        .flex_1()
        .h_full()
        .flex_col()
        .relative()
        .px(px(24.0))
        .pt(px(20.0))
        .pb(px(10.0))
        .child(header)
        .child(disabled_banner)
        .child(toolbar(u.clone()))
        .child(active_filters_bar(u.clone()))
        .child(results_region(u.clone()))
        .child(when(move || !u.selected_ids.get().is_empty(), move || selection_bar(u)))
        .child(when(
            move || u.sort_menu_open.get(),
            move || {
                view()
                    .absolute()
                    .inset_0()
                    .z_index(60)
                    .bg(rgba(0x00000000))
                    .on_press(move || u.sort_menu_open.set(false))
            },
        ))
        .child(when(
            move || u.sort_menu_open.get(),
            move || sort_dropdown_panel(u),
        ))
}

fn sort_option_row(
    label: &'static str,
    is_active: impl Fn() -> bool + 'static,
    on_click: impl Fn() + 'static,
    t: Theme,
) -> View {
    let is_active = std::rc::Rc::new(is_active);
    let active_for_bg = is_active.clone();
    let active_for_fg = is_active.clone();
    view()
        .w_full()
        .h(px(32.0))
        .px(px(10.0))
        .rounded(px(7.0))
        .flex_row()
        .items_center()
        .justify_between()
        .bg(move || if active_for_bg() { t.accent_soft } else { rgba(0x00000000) })
        .hover(move |s| s.opacity(0.85))
        .on_press(move || on_click())
        .child(text(label).text_size(px(12.0)).text_color(move || if active_for_fg() { t.accent } else { t.text }))
        .child(text(move || if is_active() { "✓" } else { "" }).text_size(px(12.0)).font_weight(FontWeight(700)).text_color(t.accent))
}

fn sort_dropdown_panel(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let banner_on = match u.view.get() {
        PageView::Category(ref c) => {
            let rules = u.rules.get();
            let matching: Vec<_> = rules.iter().filter(|r| r.cat == *c).collect();
            !matching.is_empty() && !matching.iter().any(|r| r.enabled)
        }
        _ => false,
    };
    let has_back_btn = matches!(u.view.get(), PageView::Source(_) | PageView::CollectionDetail(_));
    let top_px = 118.0 + if banner_on { 63.0 } else { 0.0 } + if has_back_btn { 34.0 } else { 0.0 };

    let mut panel = view()
        .absolute()
        .top(px(top_px))
        .right(px(172.0))
        .z_index(70)
        .w(px(236.0))
        .flex_col()
        .rounded(px(12.0))
        .bg(t.bg_elev)
        .border_1()
        .border_color(t.border_strong)
        .p(px(6.0))
        .on_press(move || {});

    panel = panel
        .child(text("排序字段").text_size(px(10.5)).text_color(t.muted).px(px(10.0)).pt(px(4.0)).pb(px(4.0)));

    for key in [crate::model::SortKey::DateAdded, crate::model::SortKey::Modified, crate::model::SortKey::Name, crate::model::SortKey::Size, crate::model::SortKey::Rating] {
        panel = panel.child(sort_option_row(
            key.short_label(),
            move || u.sort.get().key == key,
            move || u.set_sort_field(key),
            t,
        ));
    }

    panel = panel
        .child(view().h(px(1.0)).bg(t.border).my(px(6.0)).mx(px(4.0)))
        .child(text("排序方向").text_size(px(10.5)).text_color(t.muted).px(px(10.0)).pb(px(4.0)))
        .child(sort_option_row("↑ 正序（升序）", move || u.sort.get().asc, move || u.set_sort_dir(true), t))
        .child(sort_option_row("↓ 倒序（降序）", move || !u.sort.get().asc, move || u.set_sort_dir(false), t))
        .child(text("按当前分类独立记忆").text_size(px(10.0)).text_color(t.muted).px(px(10.0)).pt(px(6.0)).pb(px(4.0)));

    panel
}

fn quick_formats(u: &Ui) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let v = u.view.get();
    // 从当前视图样本里挑最常见扩展名，避免每次大查询：用 items 或查询结果前几项
    for it in u.items.get() {
        if !out.contains(&it.ext) {
            out.push(it.ext);
            if out.len() >= 4 {
                break;
            }
        }
    }
    if out.is_empty() {
        match v {
            PageView::Category(c) => {
                if let Some(rule) = u.rules.get().into_iter().find(|r| r.cat == c) {
                    for e in rule.exts.iter().take(4) {
                        out.push(e.to_uppercase());
                    }
                }
            }
            _ => {
                for e in ["JPG", "RAW", "PNG", "MP4"] {
                    out.push(e.to_string());
                }
            }
        }
    }
    out
}

fn toolbar(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let u_search = u.clone();
    let u_sort = u.clone();
    let u_plus = u.clone();
    let u_minus = u.clone();

    let left_chips = view()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .flex_wrap()
        .child(chip("全部", {
            let u = u.clone();
            move || {
                let f = u.filters.get();
                f.format == "all" && !f.fav_only
            }
        }, u.dark.get(), {
            let u = u.clone();
            move || u.reset_filters()
        }))
        .child(
            each(
                {
                    let u = u.clone();
                    move || {
                        u.rev.get();
                        quick_formats(&u)
                    }
                },
                |f| f.clone(),
                {
                    let u = u.clone();
                    move |f_sig: ReadSignal<String>, _| {
                        let f_val = f_sig.get();
                        let f_cmp = f_val.clone();
                        let u2 = u;
                        let u3 = u;
                        chip(
                            format!(".{f_val}"),
                            move || u2.filters.get().format == f_cmp,
                            u.dark.get(),
                            move || {
                                let mut f = u3.filters.get();
                                f.format = if f.format == f_val { "all".to_owned() } else { f_val.clone() };
                                u3.filters.set(f);
                                u3.reload_items();
                            },
                        )
                    }
                },
            ),
        )
        .child(chip("♡ 收藏", {
            let u = u.clone();
            move || u.filters.get().fav_only
        }, d(u.dark.get()), {
            let u = u.clone();
            move || {
                let mut f = u.filters.get();
                f.fav_only = !f.fav_only;
                u.filters.set(f);
                u.reload_items();
            }
        }))
        .child({
            let u_f = u.clone();
            view()
                .h(px(29.0))
                .px(px(11.0))
                .rounded(px(15.0))
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .bg(t.panel2)
                .border_1()
                .border_color(t.border)
                .on_press(move || {
                    let open = !u_f.filter_drawer.get();
                    u_f.filter_drawer.set(open);
                    u_f.sort_menu_open.set(false);
                    if open { u_f.task_drawer.set(false); }
                })
                .child(text(move || {
                    let n = u_f.filters.get().active_count();
                    if n > 0 { format!("⧩ 高级筛选 ({n})") } else { "⧩ 高级筛选".to_owned() }
                }).text_size(px(11.5)).text_color(move || {
                    if u_f.filters.get().active_count() > 0 { Theme::of(u_f.dark.get()).accent } else { Theme::of(u_f.dark.get()).text2 }
                }))
        });

    let right = view()
        .flex_row()
        .items_center()
        .gap(px(7.0))
        .child(
            text_input(u.search_draft.clone(), "在当前区域筛选…（支持 type:）", d(u.dark.get()), {
                let u = u_search.clone();
                move |s| u.on_search_input(s)
            }, {
                let u = u_search.clone();
                move |s| {
                    u.search.set(s.to_owned());
                    u.reload_items();
                }
            })
            .w(px(210.0))
            .h(px(31.0))
            .text_size(px(11.5)),
        )
        .child(btn_sm(
            move || format!("↕ {} ▾", u_sort.sort.get().label()),
            t.panel2,
            t.text2,
            {
                let u = u_sort.clone();
                move || {
                    let next = !u.sort_menu_open.get();
                    u.sort_menu_open.set(next);
                    if next {
                        u.filter_drawer.set(false);
                        u.task_drawer.set(false);
                    }
                }
            },
        ))
        .child(btn_sm("－", t.panel2, t.text2, move || u_minus.card_min.set((u_minus.card_min.get() - 14.0).max(164.0))))
        .child(btn_sm("＋", t.panel2, t.text2, move || u_plus.card_min.set((u_plus.card_min.get() + 14.0).min(280.0))))
        .child(
            view()
                .flex_row()
                .rounded(px(8.0))
                .p(px(2.0))
                .bg(t.panel2)
                .border_1()
                .border_color(t.border)
                .child(layout_seg_btn("⊞", LayoutMode::Grid, u.layout, u.dark.get()))
                .child(layout_seg_btn("☰", LayoutMode::List, u.layout, u.dark.get())),
        );

    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .mb(px(14.0))
        .child(left_chips)
        .child(right)
}

fn d(v: bool) -> bool { v }

fn layout_seg_btn(glyph: &str, mode: LayoutMode, sig: Signal<LayoutMode>, dark: bool) -> View {
    let t = Theme::of(dark);
    view()
        .w(px(30.0))
        .h(px(26.0))
        .rounded(px(6.0))
        .items_center()
        .justify_center()
        .bg(move || if sig.get() == mode { t.card_active } else { rgba(0x00000000) })
        .on_press(move || sig.set(mode))
        .child(text(glyph.to_owned()).text_size(px(12.0)).text_color(if dark { t.text } else { t.text }).text_center())
}

fn active_filters_bar(u: Ui) -> AnyElement {
    let t = Theme::of(u.dark.get());
    when(
        move || {
            let f = u.filters.get();
            f.active_count() > 0 || !u.search.get().is_empty()
        },
        move || {
            let mut row = view().flex_row().flex_wrap().items_center().gap(px(6.0)).mb(px(12.0));
            let f = u.filters.get();
            if f.format != "all" {
                row = row.child(filter_tag(&u, format!("格式：{}", f.format), "format"));
            }
            if f.min_rating > 0 {
                row = row.child(filter_tag(&u, format!("评分 ≥ {}★", f.min_rating), "rating"));
            }
            if f.fav_only {
                row = row.child(filter_tag(&u, "仅收藏".into(), "fav"));
            }
            if let Some(sid) = f.source_id {
                let sname = u.db().list_sources().into_iter().find(|s| s.id == sid).map(|s| s.name).unwrap_or_else(|| sid.to_string());
                row = row.child(filter_tag(&u, format!("来源：{sname}"), "source"));
            }
            if !u.search.get().is_empty() {
                row = row.child(filter_tag(&u, format!("搜索：{}", u.search.get()), "search"));
            }
            row = row.child(btn_sm("清除全部", t.accent_soft, t.accent, {
                let u = u.clone();
                move || u.reset_filters()
            }));
            row
        },
    ).into_element()
}

fn filter_tag(u: &Ui, label: String, kind: &'static str) -> View {
    let t = Theme::of(u.dark.get());
    view()
        .h(px(25.0))
        .px(px(8.0))
        .rounded(px(6.0))
        .bg(t.accent_soft)
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(text(label).text_size(px(11.0)).text_color(t.accent))
        .child(text("×".to_owned()).text_size(px(11.0)).text_color(t.accent))
        .on_press({
            let u = u.clone();
            move || {
                let mut f = u.filters.get();
                match kind {
                    "format" => f.format = "all".into(),
                    "rating" => f.min_rating = 0,
                    "fav" => f.fav_only = false,
                    "source" => f.source_id = None,
                    "search" => { u.search.set(String::new()); u.search_draft.set(String::new()); }
                    _ => {}
                }
                u.filters.set(f);
                u.reload_items();
            }
        })
}

fn results_region(u: Ui) -> View {
    view()
        .flex_1()
        .flex_col()
        .min_h(px(0.0))
        .w_full()
        .child(
            when(
                move || u.items.get().is_empty(),
                move || view().flex_1().w_full().flex_col().justify_start().pt(px(16.0)).child(empty_results(u)),
            )
            .otherwise(move || -> View {
                view()
                    .flex_1()
                    .w_full()
                    .flex_col()
                    .child(
                        when(
                            move || u.layout.get() == LayoutMode::Grid,
                            move || -> View {
                                view().flex_1().flex_col().child(
                                    list(
                                        move || u.items.with(|it| it.len()),
                                        move |at: Position| grid_cell(u, at),
                                    )
                                    .on_scroll(move |e: &ScrollEvent| {
                                        let ahead = (e.size.height.0 * 2.5).max(1600.0);
                                        if e.content_size.height.0 > 0.0 && e.offset.y.0 + e.size.height.0 >= e.content_size.height.0 - ahead {
                                            u.load_more_items();
                                        }
                                    })
                                    .columns(move || {
                                        let cm = u.card_min.get();
                                        (4.0 * 198.0 / cm).round().clamp(2.0, 8.0) as u32
                                    })
                                    .estimated_item_size(px(230.0))
                                    .flex_1()
                                    .w_full(),
                                )
                            },
                        )
                        .otherwise(move || -> View {
                            view().flex_1().flex_col().child(
                                list(
                                    move || u.items.with(|it| it.len()),
                                    move |at: Position| list_row(u, at),
                                )
                                .on_scroll(move |e: &ScrollEvent| {
                                    let ahead = (e.size.height.0 * 2.5).max(1600.0);
                                    if e.content_size.height.0 > 0.0 && e.offset.y.0 + e.size.height.0 >= e.content_size.height.0 - ahead {
                                        u.load_more_items();
                                    }
                                })
                                .estimated_item_size(px(54.0))
                                .flex_1()
                                .w_full(),
                            )
                        }),
                    )
            }),
        )
}

fn empty_results(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    view()
        .w_full()
        .rounded(px(14.0))
        .p(px(36.0))
        .bg(t.panel)
        .border_1()
        .border_color(t.border)
        .items_center()
        .gap(px(9.0))
        .child(text("⌕").text_size(px(30.0)).text_color(t.accent))
        .child(text("这里还没有可展示的媒体文件").text_size(px(15.0)).font_weight(FontWeight(650)).text_color(t.text))
        .child(text("可以添加管理目录，或放宽筛选条件后再试试。").text_size(px(12.0)).text_color(t.muted))
        .child(
            view()
                .flex_row()
                .gap(px(8.0))
                .mt(px(6.0))
                .child(btn("清除筛选条件", t.panel2, t.text, move || u.reset_filters()))
                .child(btn("添加管理目录", t.accent, rgb(0xffffff), move || u.open_add_dir_modal())),
        )
}


fn selection_bar(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let cols = u.collections.get();
    view()
        .mt(px(12.0))
        .rounded(px(12.0))
        .p(px(10.0))
        .bg(t.bg_elev)
        .border_1()
        .border_color(t.border_strong)
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .flex_wrap()
        .child(
            text(move || format!("已选 {} 项", u.selected_ids.get().len()))
                .text_size(px(12.5))
                .font_weight(FontWeight(600))
                .text_color(t.accent),
        )
        .child(btn_sm("♡ 收藏所选", t.panel2, t.text, {
            let u = u.clone();
            move || u.favorite_selected()
        }))
        .child(btn_sm("＃ 批量加标签", t.panel2, t.text, {
            let u = u.clone();
            move || {
                u.form_batch_tag.set(String::new());
                u.modal.set(Some(crate::model::ModalKind::BatchTag));
            }
        }))
        .child(when(
            move || u.collections.get().is_empty(),
            move || text("（先在精选合集创建一个合集即可批量加入）").text_size(px(11.0)).text_color(t.muted),
        ))
        .child({
            if cols.is_empty() {
                view()
            } else {
                view().child(btn_sm("▤ 加入第一个合集", t.panel2, t.text, {
                    let u = u.clone();
                    move || {
                        let cid = u.collections.get().first().map(|c| c.id).unwrap_or(0);
                        if cid > 0 {
                            u.add_selected_to_collection(cid);
                        }
                    }
                }))
            }
        })
        .child(btn_sm("取消选择", rgba(0x00000000), t.text2, {
            let u = u.clone();
            move || u.clear_selection()
        }))
}

fn current_item_at(u: &Ui, at: Position) -> Option<MediaItem> {
    let idx = at.index();
    u.items.with(|it| it.get(idx).cloned())
}

fn thumb_h_for(cm: f32) -> f32 {
    (cm * 0.62).clamp(96.0, 176.0)
}
fn cell_h_for(cm: f32) -> f32 {
    thumb_h_for(cm) + 78.0
}

fn grid_cell(u: Ui, at: Position) -> View {
    view()
        .w_full()
        .h(move || px(cell_h_for(u.card_min.get())))
        .p(px(6.0))
        .child(
            view()
                .w_full()
                .h(move || px(cell_h_for(u.card_min.get()) - 12.0))
                .rounded(px(12.0))
                .bg(move || Theme::of(u.dark.get()).card)
                .border_1()
                .border_color(move || {
                    let it = current_item_at(&u, at);
                    let insp_id = u.inspector_id.get();
                    if it.as_ref().map(|i| i.id) == insp_id && insp_id.is_some() {
                        Theme::of(u.dark.get()).accent
                    } else {
                        Theme::of(u.dark.get()).border
                    }
                })
                .overflow_hidden()
                .on_press(move |e: &PressEvent| {
                    if let Some(it) = current_item_at(&u, at) {
                        u.inspector_id.set(Some(it.id));
                        if e.clicks >= 2 {
                            u.open_preview(it.id);
                        }
                    }
                })
                .child(
                    view()
                        .w_full()
                        .h(move || px(thumb_h_for(u.card_min.get())))
                        .relative()
                        .overflow_hidden()
                        .bg(rgb(0x151720))
                        .child(when(
                            move || current_item_at(&u, at).map(|i| i.can_image_preview()).unwrap_or(false),
                            move || image(move || current_item_at(&u, at).map(|i| i.path).unwrap_or_default()).w_full().h_full().object_fit(ResizeMode::Cover),
                        ))
                        .child(when(
                            move || current_item_at(&u, at).map(|i| !i.can_image_preview()).unwrap_or(true),
                            move || {
                                view()
                                    .w_full()
                                    .h_full()
                                    .items_center()
                                    .justify_center()
                                    .bg(move || {
                                        let c = current_item_at(&u, at).map(|i| cat_color(&i.category)).unwrap_or(0x9aa1ad);
                                        rgba(((c as u64) << 8 | 0x2a) as u32)
                                    })
                                    .child(
                                        view()
                                            .flex_col()
                                            .items_center()
                                            .gap(px(3.0))
                                            .child(text(move || current_item_at(&u, at).map(|i| cat_glyph(&i.category)).unwrap_or("▣")).text_size(px(28.0)).text_color(move || rgb(cat_color(&current_item_at(&u, at).map(|i| i.category).unwrap_or_default()))))
                                            .child(text(move || current_item_at(&u, at).map(|i| format!(".{}", i.ext)).unwrap_or_default()).text_size(px(10.5)).font_weight(FontWeight(600)).text_color(rgb(0xd8dce6)))
                                    )
                            },
                        ))
                        .child(
                            view()
                                .absolute()
                                .top(px(7.0))
                                .left(px(7.0))
                                .z_index(4)
                                .child(badge(move || current_item_at(&u, at).map(|i| i.ext).unwrap_or_default(), rgba(0x0f1018c9), rgb(0xf4f1ec))),
                        )
                        .child(
                            view()
                                .absolute()
                                .top(px(6.0))
                                .right(px(6.0))
                                .z_index(5)
                                .child(
                                    view()
                                        .w(px(22.0))
                                        .h(px(22.0))
                                        .rounded(px(6.0))
                                        .items_center()
                                        .justify_center()
                                        .border_1()
                                        .border_color(rgba(0xffffff99))
                                        .bg(move || {
                                            if let Some(it) = current_item_at(&u, at) {
                                                if u.is_selected(it.id) { return Theme::of(u.dark.get()).accent; }
                                            }
                                            rgba(0x0f101899)
                                        })
                                        .on_press(move || {
                                            if let Some(it) = current_item_at(&u, at) {
                                                u.toggle_select(it.id);
                                            }
                                        })
                                        .child(text(move || {
                                            if let Some(it) = current_item_at(&u, at) {
                                                if u.is_selected(it.id) { return "✓"; }
                                            }
                                            ""
                                        }).text_size(px(12.0)).text_color(rgb(0xffffff))),
                                ),
                        )
                        .child(
                            view()
                                .absolute()
                                .bottom(px(5.0))
                                .right(px(8.0))
                                .z_index(4)
                                .child(text(move || current_item_at(&u, at).filter(|i| i.favorite).map(|_| "♥").unwrap_or("")).text_size(px(12.0)).text_color(rgb(0xf06b4f))),
                        ),
                )
                .child(
                    view()
                        .w_full()
                        .h(px(64.0))
                        .px(px(10.0))
                        .pt(px(9.0))
                        .child(
                            text(move || current_item_at(&u, at).map(|i| i.name).unwrap_or_default())
                                .text_size(px(12.0))
                                .font_weight(FontWeight(560))
                                .text_color(move || Theme::of(u.dark.get()).text)
                                .truncate(),
                        )
                        .child(
                            view()
                                .flex_row()
                                .justify_between()
                                .items_center()
                                .mt(px(5.0))
                                .child(text(move || current_item_at(&u, at).map(|i| format!("{} · {}", i.ext, i.format_size())).unwrap_or_default()).text_size(px(10.0)).text_color(move || Theme::of(u.dark.get()).muted).truncate())
                                .child(text(move || current_item_at(&u, at).filter(|i| i.rating > 0).map(|i| format!("★{}", i.rating)).unwrap_or_default()).text_size(px(10.0)).text_color(rgb(0xeab356))),
                        ),
                ),
        )
}

fn list_row(u: Ui, at: Position) -> View {
    let t = Theme::of(u.dark.get());
    let row_bg = t.card;
    let hover_bg = t.card_hover;
    view()
        .w_full()
        .h(px(52.0))
        .px(px(10.0))
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .bg(move || {
            let it = current_item_at(&u, at);
            if let Some(it) = &it {
                if u.inspector_id.get() == Some(it.id) {
                    return Theme::of(u.dark.get()).accent_soft;
                }
            }
            row_bg
        })
        .border_b_1()
        .border_color(t.border)
        .hover(move |s| s.bg(hover_bg))
        .on_press({
            let u = u.clone();
            move |e: &PressEvent| {
                if let Some(it) = current_item_at(&u, at) {
                    u.inspector_id.set(Some(it.id));
                    if e.clicks >= 2 {
                        u.open_preview(it.id);
                    }
                }
            }
        })
        .child(
            view()
                .w(px(24.0))
                .h(px(22.0))
                .items_center()
                .justify_center()
                .child(
                    text(move || if current_item_at(&u, at).map(|i| u.is_selected(i.id)).unwrap_or(false) { "☑" } else { "☐" })
                        .text_size(px(13.0))
                        .text_color(t.text2),
                )
                .on_press({
                    let u = u.clone();
                    move || {
                        if let Some(it) = current_item_at(&u, at) {
                            u.toggle_select(it.id);
                        }
                    }
                }),
        )
        .child(
            text(move || current_item_at(&u, at).map(|i| i.ext.clone()).unwrap_or_default())
                .w(px(42.0))
                .text_size(px(10.0))
                .font_weight(FontWeight(700))
                .text_color(t.accent),
        )
        .child(
            view()
                .flex_1()
                .child(text(move || current_item_at(&u, at).map(|i| i.file_name).unwrap_or_default()).text_size(px(12.0)).font_weight(FontWeight(550)).text_color(t.text).truncate())
                .child(text(move || current_item_at(&u, at).map(|i| i.path).unwrap_or_default()).text_size(px(10.0)).text_color(t.muted).truncate()),
        )
        .child(text(move || current_item_at(&u, at).map(|i| cat_label(&i.category).to_string()).unwrap_or_default()).w(px(92.0)).text_size(px(11.0)).text_color(t.text2))
        .child(text(move || current_item_at(&u, at).map(|i| i.format_size()).unwrap_or_default()).w(px(76.0)).text_size(px(11.0)).text_color(t.text2))
        .child(text(move || current_item_at(&u, at).map(|i| i.added_at.clone()).unwrap_or_default()).w(px(88.0)).text_size(px(11.0)).text_color(t.muted))
        .child(
            btn_sm("预览", t.panel2, t.text2, {
                let u = u.clone();
                move || {
                    if let Some(it) = current_item_at(&u, at) {
                        u.open_preview(it.id);
                    }
                }
            }),
        )
}

// ---------------- 精选合集 ----------------

fn collections_view(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let list_view = when(
        move || u.collections.get().is_empty(),
        {
            let u = u.clone();
            move || {
                view()
                    .rounded(px(12.0))
                    .p(px(30.0))
                    .bg(Theme::of(u.dark.get()).panel)
                    .border_1()
                    .border_color(Theme::of(u.dark.get()).border)
                    .items_center()
                    .gap(px(8.0))
                    .child(text("还没有精选合集").text_size(px(15.0)).font_weight(FontWeight(640)).text_color(Theme::of(u.dark.get()).text))
                    .child(text("合集只保存文件引用，可以跨目录收纳同一项目的灵感素材。").text_size(px(12.0)).text_color(Theme::of(u.dark.get()).muted))
            }
        },
    )
    .otherwise(move || {
        view()
            .flex_row()
            .flex_wrap()
            .gap(px(14.0))
            .children(
                u.collections.get().into_iter().map(|c| collection_card_wide(u.clone(), c).into_element()).collect::<Vec<_>>(),
            )
    });

    page_scroll(
        view()
            .flex_col()
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .mb(px(18.0))
                    .child(
                        view()
                            .flex_col()
                            .gap(px(6.0))
                            .child(text("SMART & MANUAL COLLECTIONS").text_size(px(11.0)).font_weight(FontWeight(600)).text_color(t.accent))
                            .child(text("精选合集").text_size(px(23.0)).font_weight(FontWeight(680)).text_color(t.text))
                            .child(text("像相册一样跨目录组织文件，只保存引用关系，不在硬盘里复制或移动素材。").text_size(px(12.0)).text_color(t.muted)),
                    )
                    .child(btn("＋ 新建合集", t.accent, rgb(0xffffff), {
                        let u = u.clone();
                        move || u.open_new_collection_modal()
                    })),
            )
            .child(list_view),
    )
}

fn collection_card_wide(u: Ui, c: crate::model::Collection) -> View {
    let t = Theme::of(u.dark.get());
    let cid = c.id;
    view()
        .w(px(310.0))
        .rounded(px(13.0))
        .p(px(16.0))
        .bg(t.card)
        .border_1()
        .border_color(t.border)
        .hover(|s| s.opacity(0.88))
        .on_press(move || u.navigate(PageView::CollectionDetail(cid)))
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_center()
                .mb(px(10.0))
                .child(text("▤ 合集").text_size(px(11.5)).text_color(t.accent))
                .child(badge(format!("{} 项", c.count), t.accent_soft, t.accent)),
        )
        .child(text(c.name).text_size(px(14.5)).font_weight(FontWeight(650)).text_color(t.text).truncate())
        .child(text(c.note).text_size(px(11.5)).text_color(t.muted).mt(px(5.0)).truncate())
}

// ---------------- 重复与相似 ----------------

fn duplicates_view(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let body = when(
        move || !u.dupes_scanned.get(),
        {
            let u = u.clone();
            move || {
                let t2 = Theme::of(u.dark.get());
                view()
                    .rounded(px(14.0))
                    .p(px(34.0))
                    .bg(t2.card)
                    .border_1()
                    .border_color(t2.border)
                    .items_center()
                    .gap(px(10.0))
                    .child(text("⧉").text_size(px(34.0)).text_color(t2.accent))
                    .child(text("尚未进行本轮精确比对").text_size(px(15.0)).font_weight(FontWeight(650)).text_color(t2.text))
                    .child(text("映集先按文件字节大小分组，再对候选文件计算完整 SHA-256 哈希；结果完全准确，不会误判相似图。").text_size(px(12.0)).text_color(t2.muted).text_center())
                    .child(btn("开始精确比对", t2.accent, rgb(0xffffff), {
                        let u = u.clone();
                        move || u.start_dupe_scan()
                    }))
            }
        },
    )
    .otherwise({
        let u = u.clone();
        move || {
            let u_e = u.clone();
            view().flex_col().child(
                when(
                    move || {
                        let ignored = u_e.ignored_dupes.get();
                        u_e.dupes.get().iter().filter(|g| !ignored.contains(&g.hash)).count() == 0
                    },
                    move || {
                        let t2 = Theme::of(u.dark.get());
                        view().rounded(px(14.0)).p(px(30.0)).bg(t2.card).border_1().border_color(t2.border).items_center().gap(px(8.0))
                            .child(text("✓ 没有待处理的完全重复文件").text_size(px(14.5)).font_weight(FontWeight(650)).text_color(t2.success))
                            .child(text("所有文件内容哈希均唯一，或剩余候选组已被你暂时忽略。").text_size(px(11.5)).text_color(t2.muted))
                    },
                ),
            )
            .child(each(
                move || {
                    let ignored = u.ignored_dupes.get();
                    u.dupes.get().into_iter().filter(|g| !ignored.contains(&g.hash)).collect::<Vec<_>>()
                },
                |g| g.hash.clone(),
                move |g_sig, _| dupe_group_card(u, g_sig.get()),
            ))
        }
    });

    page_scroll(
        view()
            .flex_col()
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .mb(px(16.0))
                    .child(
                        view()
                            .flex_col()
                            .gap(px(6.0))
                            .child(text("DEDUPLICATION & HEALTH").text_size(px(11.0)).font_weight(FontWeight(600)).text_color(t.accent))
                            .child(text("重复与相似").text_size(px(23.0)).font_weight(FontWeight(680)).text_color(t.text))
                            .child(text("用真实内容哈希查找完全重复文件。映集从不替你擅自删除文件。").text_size(px(12.0)).text_color(t.muted)),
                    )
                    .child(btn("↻ 开始精确比对", t.accent, rgb(0xffffff), {
                        let u = u.clone();
                        move || u.start_dupe_scan()
                    })),
            )
            .child(
                view()
                    .rounded(px(12.0))
                    .p(px(14.0))
                    .mb(px(16.0))
                    .bg(t.success_soft)
                    .border_1()
                    .border_color(rgba(0x48c78e44))
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(text("✓ 安全策略：只展示重复证据与文件位置，是否处理完全由你决定；不在映集内执行任何删除。").text_size(px(12.0)).text_color(t.text))
                    .child(badge("从不永久删除", t.success_soft, t.success)),
            )
            .child(body),
    )
}

fn dupe_group_card(u: Ui, g: crate::model::DupeGroup) -> View {
    let t = Theme::of(u.dark.get());
    let hash_short = g.hash.chars().take(12).collect::<String>();
    let group_len = g.files.len();
    let mut files_col = view().flex_col().gap(px(8.0));
    for f in g.files {
        let path = f.path.clone();
        files_col = files_col.child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .rounded(px(9.0))
                .p(px(10.0))
                .bg(t.panel2)
                .border_1()
                .border_color(t.border)
                .child(
                    view()
                        .flex_col()
                        .gap(px(3.0))
                        .flex_1()
                        .child(text(f.name).text_size(px(12.0)).font_weight(FontWeight(560)).text_color(t.text).truncate())
                        .child(text(f.path).text_size(px(10.5)).text_color(t.muted).truncate()),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(badge(if f.online { "在线" } else { "离线" }, if f.online { t.success_soft } else { t.warning_soft }, if f.online { t.success } else { t.warning }))
                        .child(text(format_bytes_short(f.size)).text_size(px(11.0)).text_color(t.text2))
                        .child(btn_sm("定位", t.card, t.text2, {
                            let u = u.clone();
                            let p = path.clone();
                            move || u.reveal_item(p.clone())
                        })),
                ),
        );
    }

    view()
        .mt(px(12.0))
        .rounded(px(13.0))
        .p(px(15.0))
        .bg(t.card)
        .border_1()
        .border_color(t.border)
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_center()
                .mb(px(10.0))
                .child(text(format!("完全重复组 · {} 份相同内容", group_len)).text_size(px(13.0)).font_weight(FontWeight(640)).text_color(t.text))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(badge(format!("sha256:{hash_short}…"), t.accent_soft, t.accent))
                        .child(btn_sm("暂时忽略此组", t.panel2, t.muted, {
                            let u = u.clone();
                            let h = g.hash.clone();
                            move || {
                                let mut ig = u.ignored_dupes.get();
                                ig.push(h.clone());
                                u.ignored_dupes.set(ig);
                            }
                        })),
                ),
        )
        .child(files_col)
}

fn format_bytes_short(b: i64) -> String {
    crate::model::format_bytes(b)
}

