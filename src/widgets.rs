use std::rc::Rc;

use nsh_core::color::{Rgba, rgb, rgba};
use nsh_core::element::input;
use nsh_core::prelude::*;

use crate::theme::Theme;

pub fn btn(label: impl IntoReactive<SharedString>, bg: Rgba, fg: Rgba, on_press: impl Fn() + 'static) -> View {
    view()
        .h(px(34.0))
        .px(px(13.0))
        .rounded(px(8.0))
        .flex_row()
        .items_center()
        .justify_center()
        .bg(bg)
        .hover(|s| s.opacity(0.88))
        .active(|s| s.opacity(0.72))
        .transition_opacity()
        .duration(150.0)
        .on_press(move || on_press())
        .child(text(label).text_size(px(12.5)).text_color(fg).truncate())
}

pub fn btn_sm(label: impl IntoReactive<SharedString>, bg: Rgba, fg: Rgba, on_press: impl Fn() + 'static) -> View {
    view()
        .h(px(29.0))
        .px(px(10.0))
        .rounded(px(7.0))
        .flex_row()
        .items_center()
        .justify_center()
        .bg(bg)
        .hover(|s| s.opacity(0.86))
        .active(|s| s.opacity(0.7))
        .transition_opacity()
        .duration(140.0)
        .on_press(move || on_press())
        .child(text(label).text_size(px(11.5)).text_color(fg).truncate())
}

pub fn icon_btn(glyph: &str, color: Rgba, hover_bg: Rgba, on_press: impl Fn() + 'static) -> View {
    view()
        .w(px(30.0))
        .h(px(30.0))
        .rounded(px(7.0))
        .flex_row()
        .items_center()
        .justify_center()
        .hover(|s| s.bg(hover_bg))
        .on_press(move || on_press())
        .child(text(glyph.to_owned()).text_size(px(15.0)).text_color(color).text_center())
}

pub fn chip(label: impl IntoReactive<SharedString>, active: impl Fn() -> bool + 'static, dark: bool, on_press: impl Fn() + 'static) -> View {
    let active = Rc::new(active);
    let a1 = active.clone();
    let a2 = active.clone();
    let a3 = active.clone();
    let t = Theme::of(dark);
    view()
        .h(px(29.0))
        .px(px(11.0))
        .rounded(px(15.0))
        .flex_row()
        .items_center()
        .justify_center()
        .border_1()
        .bg(move || if a1() { t.accent_soft } else { t.panel2 })
        .border_color(move || if a2() { t.accent_border } else { t.border })
        .hover(|s| s.opacity(0.88))
        .transition_colors()
        .duration(170.0)
        .on_press(move || on_press())
        .child(
            text(label)
                .text_size(px(11.5))
                .text_color(move || if a3() { t.accent } else { t.text2 })
                .truncate(),
        )
}

pub fn switch_btn(on: impl Fn() -> bool + 'static, on_toggle: impl Fn() + 'static) -> View {
    let on = Rc::new(on);
    let on_bg = on.clone();
    view()
        .w(px(36.0))
        .h(px(20.0))
        .rounded(px(10.0))
        .relative()
        .cursor_pointer()
        .bg(move || if on_bg() { rgb(0xf06b4f) } else { rgba(0x878e9e4d) })
        .transition_colors()
        .duration(200.0)
        .on_press(move || on_toggle())
        .child(
            view()
                .w(px(14.0))
                .h(px(14.0))
                .rounded(px(7.0))
                .bg(rgb(0xffffff))
                .absolute()
                .top(px(3.0))
                .left(move || if on() { px(19.0) } else { px(3.0) })
                .transition_all()
                .duration(200.0),
        )
}

pub fn badge(label: impl IntoReactive<SharedString>, bg: Rgba, fg: Rgba) -> View {
    view()
        .h(px(20.0))
        .px(px(6.0))
        .rounded(px(6.0))
        .flex_row()
        .items_center()
        .justify_center()
        .bg(bg)
        .child(text(label).text_size(px(10.0)).text_color(fg).whitespace_nowrap())
}

pub fn text_input(
    value: Signal<String>,
    placeholder: &str,
    dark: bool,
    on_change_cb: impl Fn(&str) + 'static,
    on_submit_cb: impl Fn(&str) + 'static,
) -> Input {
    let t = Theme::of(dark);
    input()
        .value(value)
        .placeholder(placeholder.to_owned())
        .placeholder_color(t.muted)
        .h(px(34.0))
        .w_full()
        .px(px(10.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(t.border_strong)
        .bg(t.panel2)
        .text_color(t.text)
        .text_size(px(12.5))
        .on_change(move |s: &str| {
            value.set(s.to_owned());
            on_change_cb(s);
        })
        .on_submit(move |s: &str| on_submit_cb(s))
}

pub fn modal_frame(
    dark: bool,
    width: f32,
    title: &str,
    subtitle: &str,
    body: Vec<AnyElement>,
    footer: Vec<AnyElement>,
    on_close: impl Fn() + 'static,
) -> View {
    let t = Theme::of(dark);
    let title_s = title.to_owned();
    let sub_s = subtitle.to_owned();
    view()
        .absolute()
        .inset_0()
        .z_index(120)
        .bg(rgba(0x06070ba8))
        .items_center()
        .justify_center()
        .child(
            view()
                .w(px(width))
                .max_w(px(720.0))
                .max_h(px(780.0))
                .rounded(px(15.0))
                .border_1()
                .border_color(t.border_strong)
                .bg(t.bg_elev)
                .overflow_hidden()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px(px(20.0))
                        .py(px(15.0))
                        .border_b_1()
                        .border_color(t.border)
                        .child(
                            view()
                                .flex_col()
                                .gap(px(4.0))
                                .flex_1()
                                .child(text(title_s).text_size(px(15.0)).text_color(t.text).font_weight(FontWeight(650)))
                                .child(text(sub_s).text_size(px(11.5)).text_color(t.muted)),
                        )
                        .child(icon_btn("×", t.text2, t.panel2, on_close)),
                )
                .child(
                    view()
                        .flex_col()
                        .gap(px(10.0))
                        .px(px(20.0))
                        .py(px(18.0))
                        .children(body),
                )
                .child(
                    view()
                        .flex_row()
                        .justify_end()
                        .gap(px(8.0))
                        .px(px(20.0))
                        .py(px(12.0))
                        .border_t_1()
                        .border_color(t.border)
                        .bg(t.panel)
                        .children(footer),
                ),
        )
}

pub fn drawer_frame(
    dark: bool,
    width: f32,
    title: &str,
    subtitle: &str,
    body: View,
    footer: Option<View>,
    on_close: impl Fn() + 'static,
) -> View {
    let on_close = Rc::new(on_close);
    let on_close_hd = on_close.clone();
    let on_close_bg = on_close;
    let t = Theme::of(dark);
    let mut panel = view()
        .w(px(width))
        .h_full()
        .bg(t.bg_elev)
        .border_l_1()
        .border_color(t.border_strong)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(18.0))
                .py(px(15.0))
                .border_b_1()
                .border_color(t.border)
                .child(
                    view()
                        .flex_col()
                        .gap(px(3.0))
                        .child(text(title.to_owned()).text_size(px(14.0)).text_color(t.text).font_weight(FontWeight(640)))
                        .child(text(subtitle.to_owned()).text_size(px(11.5)).text_color(t.muted)),
                )
                .child(icon_btn("×", t.text2, t.panel2, move || on_close_hd())),
        )
        .child(
            scroll()
                .flex_1()
                .child(body.w_full().p(px(16.0))),
        );
    if let Some(f) = footer {
        panel = panel.child(
            view()
                .flex_row()
                .justify_end()
                .gap(px(8.0))
                .px(px(16.0))
                .py(px(12.0))
                .border_t_1()
                .border_color(t.border)
                .bg(t.panel)
                .child(f),
        );
    }
    view()
        .absolute()
        .inset_0()
        .z_index(115)
        .flex_row()
        .child(
            view()
                .flex_1()
                .h_full()
                .bg(rgba(0x06070b59))
                .on_press(move || on_close_bg()),
        )
        .child(panel)
}
