use nsh_core::color::{rgb, rgba};
use nsh_core::desktop::WindowControl;
use nsh_core::prelude::*;

use crate::model::{SettingsTab, PageView};
use crate::theme::{Theme, cat_color, cat_glyph};
use crate::ui_state::Ui;
use crate::widgets::{badge, icon_btn};

fn win_btn(glyph: &'static str, control: WindowControl, is_close: bool) -> View {
    let hover_bg = if is_close { rgb(0xd8463c) } else { rgba(0x858b9830) };
    view()
        .w(px(46.0))
        .h(px(44.0))
        .flex_row()
        .items_center()
        .justify_center()
        .window_control(control)
        .hover(move |s| s.bg(hover_bg))
        .child(
            text(glyph)
                .text_size(px(14.0))
                .text_color(if is_close { rgb(0xf2f0eb) } else { rgb(0xb7bac4) })
                .text_center(),
        )
}

pub fn title_bar(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let u_scan = u.clone();

    view()
        .flex_1()
        .h(px(44.0))
        .w_full()
        .flex_row()
        .items_center()
        .justify_between()
        .pl(px(14.0))
        .bg(move || Theme::of(u.dark.get()).panel)
        .border_b_1()
        .border_color(move || Theme::of(u.dark.get()).border)
        .transition_colors()
        .duration(220.0)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(9.0))
                .child(
                    view()
                        .w(px(26.0))
                        .h(px(26.0))
                        .rounded(px(7.0))
                        .bg(t.accent)
                        .items_center()
                        .justify_center()
                        .child(text("▶".to_owned()).text_size(px(11.0)).text_color(rgb(0xffffff))),
                )
                .child(
                    view()
                        .flex_row()
                        .items_baseline()
                        .gap(px(5.0))
                        .child(text("映集").text_size(px(13.0)).font_weight(FontWeight(680)).text_color(t.text))
                        .child(text("ReelSet").text_size(px(11.5)).text_color(t.muted)),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .ml(px(6.0))
                        .px(px(8.0))
                        .h(px(24.0))
                        .rounded(px(6.0))
                        .bg(t.panel2)
                        .hover(|s| s.opacity(0.8))
                        .on_press(move || {
                            u.show_toast("当前媒体库：个人素材库（本地非破坏式单库索引）", false);
                        })
                        .child(text("● 个人素材库 ▾").text_size(px(11.0)).text_color(t.text2)),
                ),
        )
        .child(
            view()
                .w(px(370.0))
                .h(px(29.0))
                .rounded(px(8.0))
                .px(px(10.0))
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .bg(t.panel2)
                .border_1()
                .border_color(t.border)
                .hover(|s| s.opacity(0.85))
                .on_press(move || u.open_palette())
                .child(text("⌕").text_size(px(14.0)).text_color(t.muted))
                .child(
                    text("搜索文件名、标签、格式…".to_owned())
                        .text_size(px(11.5))
                        .text_color(t.muted)
                        .flex_1()
                        .truncate(),
                )
                .child(badge("Ctrl K", t.panel, t.muted)),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(5.0))
                .child(
                    view()
                        .h(px(29.0))
                        .px(px(10.0))
                        .rounded(px(7.0))
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .bg(move || if u_scan.task.get().active { Theme::of(u_scan.dark.get()).accent_soft } else { Theme::of(u_scan.dark.get()).accent })
                        .hover(|s| s.opacity(0.88))
                        .transition_colors()
                        .duration(180.0)
                        .on_press({
                            let u_click = u_scan.clone();
                            move || {
                                if u_click.task.get().active {
                                    u_click.task_drawer.set(true);
                                } else {
                                    u_click.start_all_scan();
                                }
                            }
                        })
                        .child(
                            text({
                                let u_txt = u_scan.clone();
                                move || {
                                    let tk = u_txt.task.get();
                                    if tk.active {
                                        format!("↻ {} {:.0}%", if tk.paused { "已暂停" } else { "扫描中" }, tk.progress)
                                    } else {
                                        "↻ 扫描目录".to_owned()
                                    }
                                }
                            })
                            .text_size(px(12.0))
                            .text_color({
                                let u_c = u_scan.clone();
                                move || if u_c.task.get().active { Theme::of(u_c.dark.get()).accent } else { rgb(0xffffff) }
                            }),
                        ),
                )
                .child({
                    let u_task = u.clone();
                    view()
                        .w(px(30.0))
                        .h(px(30.0))
                        .rounded(px(7.0))
                        .relative()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.opacity(0.8))
                        .on_press(move || {
                            let open = !u_task.task_drawer.get();
                            u_task.task_drawer.set(open);
                            if open {
                                u_task.filter_drawer.set(false);
                            }
                        })
                        .child(text("≡").text_size(px(17.0)).text_color(t.text2))
                        .child(
                            view()
                                .absolute()
                                .top(px(4.0))
                                .right(px(3.0))
                                .w(px(7.0))
                                .h(px(7.0))
                                .rounded(px(4.0))
                                .bg(move || {
                                    let u_dot = u_task.clone();
                                    if u_dot.task.get().active { Theme::of(u_dot.dark.get()).accent } else { rgba(0x00000000) }
                                }),
                        )
                })
                .child({
                    let u_th = u.clone();
                    icon_btn("◐", t.text2, t.panel2, move || u_th.toggle_theme())
                })
                .child(view().w(px(6.0)))
                .child(win_btn("—", WindowControl::Minimize, false))
                .child(win_btn("□", WindowControl::Maximize, false))
                .child(win_btn("×", WindowControl::Close, true)),
        )
}

fn section_label_row(title: &str, hint: &str, dark: bool) -> View {
    let t = Theme::of(dark);
    view()
        .flex_row()
        .justify_between()
        .items_center()
        .mt(px(16.0))
        .mb(px(5.0))
        .px(px(10.0))
        .child(text(title.to_owned()).text_size(px(10.5)).font_weight(FontWeight(650)).text_color(t.muted))
        .child(text(hint.to_owned()).text_size(px(9.5)).text_color(t.faint))
}

fn build_nav_row(
    u: &Ui,
    label: &str,
    glyph: &str,
    color: Option<u32>,
    count: Option<Box<dyn Fn() -> String + 'static>>,
    pred: Box<dyn Fn(&PageView) -> bool>,
    nav: Box<dyn Fn()>,
) -> View {
    let t = Theme::of(u.dark.get());
    let u_bg = u.clone();
    let u_txt = u.clone();
    let u_bar = u.clone();
    let pred = std::rc::Rc::new(pred);
    let p_bg = pred.clone();
    let p_txt = pred.clone();
    let gc = color.map(rgb).unwrap_or(t.muted);
    let mut row = view()
        .w_full()
        .h(px(32.0))
        .px(px(9.0))
        .rounded(px(7.0))
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .bg(move || {
            let t2 = Theme::of(u_bg.dark.get());
            if p_bg(&u_bg.view.get()) { t2.accent_soft } else { rgba(0x00000000) }
        })
        .transition_colors()
        .duration(170.0)
        .on_press(move || nav())
        .child(
            view()
                .w(px(3.0))
                .h(px(14.0))
                .rounded(px(2.0))
                .bg(move || {
                    if pred(&u_bar.view.get()) { Theme::of(u_bar.dark.get()).accent } else { rgba(0x00000000) }
                }),
        )
        .child(text(glyph.to_owned()).w(px(16.0)).text_size(px(12.5)).text_color(gc).text_center())
        .child(
            text(label.to_owned())
                .text_size(px(12.5))
                .text_color(move || {
                    let t2 = Theme::of(u_txt.dark.get());
                    if p_txt(&u_txt.view.get()) { t2.accent } else { t2.text2 }
                })
                .flex_1()
                .truncate(),
        );
    if let Some(cf) = count {
        row = row.child(text(move || cf()).text_size(px(10.5)).text_color(t.muted));
    }
    row
}

pub fn sidebar(u: Ui) -> View {
    let d = u.dark.get();
    let t = Theme::of(d);
    let mk = |label: &'static str,
              glyph: &str,
              color: Option<u32>,
              count: Option<Box<dyn Fn() -> String + 'static>>,
              pred: Box<dyn Fn(&PageView) -> bool>,
              nav: Box<dyn Fn()>|
     -> View { build_nav_row(&u, label, glyph, color, count, pred, nav) };

    let mut nav = view()
        .flex_col()
        .px(px(8.0))
        .pt(px(10.0))
        .pb(px(12.0))
        .w_full()
        .child(mk("媒体总览", "▦", None, None, Box::new(|v| *v == PageView::Overview), Box::new({ let u = u.clone(); move || u.navigate(PageView::Overview) })))
        .child(mk("全部媒体", "⊞", None, Some(Box::new({ let u = u.clone(); move || u.count_of("__all").to_string() })), Box::new(|v| *v == PageView::All), Box::new({ let u = u.clone(); move || u.navigate(PageView::All) })))
        .child(section_label_row("核心分类", "默认开启", d));

    for (cat, label) in [("image", "图片"), ("audio", "音频"), ("video", "视频")] {
        let cc = cat_color(cat);
        let cl = cat.to_owned();
        nav = nav.child(mk(
            label,
            cat_glyph(cat),
            Some(cc),
            Some(Box::new({ let u = u.clone(); let k = cat.to_owned(); move || u.count_of(&k).to_string() })),
            Box::new(move |v| matches!(v, PageView::Category(c) if c == &cl)),
            Box::new({ let u = u.clone(); move || u.navigate_category(cat) }),
        ));
    }

    nav = nav.child(section_label_row("扩展分类", "可配置", d));
    for (cat, label) in [
        ("font", "字体"),
        ("design", "设计源文件"),
        ("model", "3D 模型"),
        ("doc", "文档与电子书"),
        ("subtitle", "字幕"),
        ("archive", "压缩文件"),
    ] {
        let cc = cat_color(cat);
        let cl = cat.to_owned();
        nav = nav.child(mk(
            label,
            cat_glyph(cat),
            Some(cc),
            Some(Box::new({ let u = u.clone(); let k = cat.to_owned(); move || u.count_of(&k).to_string() })),
            Box::new(move |v| matches!(v, PageView::Category(c) if c == &cl)),
            Box::new({ let u = u.clone(); move || u.navigate_category(cat) }),
        ));
    }

    nav = nav
        .child(section_label_row("智能视图", "", d))
        .child(mk("最近添加", "◷", None, None, Box::new(|v| *v == PageView::Recent), Box::new({ let u = u.clone(); move || u.navigate(PageView::Recent) })))
        .child(mk("我的收藏", "♡", None, Some(Box::new({ let u = u.clone(); move || u.count_of("__fav").to_string() })), Box::new(|v| *v == PageView::Favorites), Box::new({ let u = u.clone(); move || u.navigate(PageView::Favorites) })))
        .child(mk("精选合集", "▤", None, Some(Box::new({ let u = u.clone(); move || u.collections.get().len().to_string() })), Box::new(|v| matches!(v, PageView::Collections | PageView::CollectionDetail(_))), Box::new({ let u = u.clone(); move || u.navigate(PageView::Collections) })))
        .child(mk("重复与相似", "⧉", None, None, Box::new(|v| *v == PageView::Duplicates), Box::new({ let u = u.clone(); move || u.navigate(PageView::Duplicates) })))
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_center()
                .mt(px(16.0))
                .mb(px(5.0))
                .px(px(10.0))
                .child(text("来源目录").text_size(px(10.5)).font_weight(FontWeight(650)).text_color(t.muted))
                .child(icon_btn("+", t.muted, t.panel2, { let u = u.clone(); move || u.open_add_dir_modal() }).w(px(22.0)).h(px(22.0))),
        )
        .child(
            each(
                move || u.sources.get(),
                |s| s.id,
                move |item, _idx| source_nav_row(u.clone(), item),
            ),
        );

    view()
        .w(px(236.0))
        .h_full()
        .flex_col()
        .bg(move || Theme::of(u.dark.get()).panel)
        .border_r_1()
        .border_color(move || Theme::of(u.dark.get()).border)
        .transition_colors()
        .duration(220.0)
        .child(scroll().flex_1().child(nav))
        .child(
            view()
                .p(px(10.0))
                .border_t_1()
                .border_color(t.border)
                .child(
                    view()
                        .rounded(px(8.0))
                        .p(px(9.0))
                        .mb(px(6.0))
                        .bg(t.panel2)
                        .border_1()
                        .border_color(t.border)
                        .on_press({
                            let u = u.clone();
                            move || u.open_settings_tab(SettingsTab::Performance)
                        })
                        .child(
                            view()
                                .flex_row()
                                .justify_between()
                                .child(text("▤ 本地索引").text_size(px(11.5)).text_color(t.text2))
                                .child(text({ let u = u.clone(); move || format!("{} 个文件", u.count_of("__all")) }).text_size(px(11.0)).text_color(t.accent)),
                        ),
                )
                .child(
                    view()
                        .h(px(32.0))
                        .rounded(px(7.0))
                        .px(px(8.0))
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .bg({
                            let u_bg = u.clone();
                            move || if u_bg.view.get() == PageView::Settings { Theme::of(u_bg.dark.get()).accent_soft } else { rgba(0x00000000) }
                        })
                        .on_press(move || u.navigate(PageView::Settings))
                        .child(
                            text("⚙ 设置")
                                .text_size(px(12.5))
                                .text_color(move || {
                                    let t = Theme::of(u.dark.get());
                                    if u.view.get() == PageView::Settings { t.accent } else { t.text2 }
                                }),
                        ),
                ),
        )
}

fn source_nav_row(u: Ui, item: ReadSignal<crate::model::SourceDir>) -> View {
    let t = Theme::of(u.dark.get());
    let u_bg = u.clone();
    let u_txt = u.clone();
    let u_bar = u.clone();
    view()
        .w_full()
        .h(px(31.0))
        .px(px(10.0))
        .rounded(px(7.0))
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .bg(move || {
            if u_bg.view.get() == PageView::Source(item.get().id) { Theme::of(u_bg.dark.get()).accent_soft } else { rgba(0x00000000) }
        })
        .transition_colors()
        .duration(170.0)
        .on_press({
            let u_nav = u.clone();
            move || {
                let sid = item.get().id;
                u_nav.navigate(PageView::Source(sid));
            }
        })
        .child(
            view().w(px(2.0)).h(px(13.0)).rounded(px(1.0)).bg(move || {
                if u_bar.view.get() == PageView::Source(item.get().id) { Theme::of(u_bar.dark.get()).accent } else { rgba(0x00000000) }
            }),
        )
        .child(text(move || if item.get().online { "▰" } else { "▰" }).text_size(px(11.5)).text_color(move || {
            if item.get().online { t.muted } else { t.warning }
        }))
        .child(
            text(move || item.get().name)
                .text_size(px(12.0))
                .text_color(move || {
                    let t2 = Theme::of(u_txt.dark.get());
                    if u_txt.view.get() == PageView::Source(item.get().id) { t2.accent } else { t2.text2 }
                })
                .flex_1()
                .truncate(),
        )
        .child(text(move || if item.get().online { String::new() } else { "离".to_owned() }).text_size(px(9.5)).text_color(t.warning))
}
