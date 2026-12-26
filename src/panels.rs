use nsh_core::color::{rgb, rgba};
use nsh_core::prelude::*;

use crate::db::local_time_from_secs;
use crate::model::{FilterState, MediaItem, ModalKind, SortKey, PageView};
use crate::theme::{Theme, cat_color, cat_glyph, cat_label};
use crate::ui_state::Ui;
use crate::widgets::{badge, btn, btn_sm, chip, drawer_frame, icon_btn, modal_frame, switch_btn, text_input};

// ---------------- 右侧详情检查器 ----------------

pub fn inspector_slot(u: Ui) -> View {
    view()
        .w(px(324.0))
        .h_full()
        .flex_col()
        .bg(move || Theme::of(u.dark.get()).panel)
        .border_l_1()
        .border_color(move || Theme::of(u.dark.get()).border)
        .transition_colors()
        .duration(220.0)
        .child(
            when(
                move || u.inspector_id.get().is_some(),
                move || inspector_body(u),
            ),
        )
}

fn meta_row(u: Ui, label: &str, value_fn: impl Fn() -> String + 'static) -> View {
    let t = Theme::of(u.dark.get());
    view()
        .flex_row()
        .justify_between()
        .gap(px(10.0))
        .py(px(3.0))
        .child(text(label.to_owned()).w(px(70.0)).text_size(px(11.0)).text_color(t.muted))
        .child(text(value_fn).text_size(px(11.0)).text_color(t.text2).flex_1().text_right().truncate())
}

fn inspector_body(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let u_tag = u;
    let u_prev = u;

    view()
        .flex_col()
        .h_full()
        .w_full()
        .child(
            // 标题栏
            view()
                .h(px(48.0))
                .px(px(14.0))
                .flex_row()
                .items_center()
                .justify_between()
                .border_b_1()
                .border_color(t.border)
                .child(
                    text(move || format!("{}详情", u.selected_item().map(|i| cat_label(&i.category)).unwrap_or("文件")))
                        .text_size(px(12.5))
                        .font_weight(FontWeight(640))
                        .text_color(t.text),
                )
                .child(icon_btn("×", t.text2, t.panel2, move || u.inspector_id.set(None))),
        )
        .child(
            scroll().flex_1().smooth_wheel(true).child(
                view()
                    .flex_col()
                    .w_full()
                    .pb(px(24.0))
                    .child(
                        // 预览大图 / 占位
                        view()
                            .w_full()
                            .h(px(228.0))
                            .bg(rgb(0x0d0e12))
                            .relative()
                            .items_center()
                            .justify_center()
                            .overflow_hidden()
                            .on_press({
                                move || {
                                    if let Some(it) = u_prev.selected_item() {
                                        u_prev.open_preview(it.id);
                                    }
                                }
                            })
                            .child(when(
                                move || u_prev.selected_item().map(|i| i.can_image_preview()).unwrap_or(false),
                                move || image(move || u_prev.selected_item().map(|i| i.path).unwrap_or_default()).w_full().h_full().object_fit(ResizeMode::Contain),
                            ))
                            .child(when(
                                move || u_prev.selected_item().map(|i| i.can_text_preview()).unwrap_or(false),
                                move || {
                                    view()
                                        .flex_col()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(text("文本文档 · 支持内置预览").text_size(px(13.0)).font_weight(FontWeight(600)).text_color(rgb(0xd8e4f2)))
                                        .child(text("点击此处打开阅读预览").text_size(px(11.0)).text_color(rgba(0xffffff90)))
                                },
                            ))
                            .child(when(
                                move || !u_prev.selected_item().map(|i| i.can_image_preview() || i.can_text_preview()).unwrap_or(true),
                                move || {
                                    let cc = move || rgb(cat_color(&u_prev.selected_item().map(|i| i.category).unwrap_or_default()));
                                    view()
                                        .flex_col()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(text(move || u_prev.selected_item().map(|i| cat_glyph(&i.category).to_string()).unwrap_or_default()).text_size(px(40.0)).text_color(cc()))
                                        .child(text(move || u_prev.selected_item().map(|i| format!(".{}", i.ext)).unwrap_or_default()).text_size(px(12.0)).font_weight(FontWeight(700)).text_color(cc()))
                                },
                            )),
                    )
                    .child(
                        view()
                            .p(px(15.0))
                            .flex_col()
                            .gap(px(10.0))
                            .child(
                                text(move || u.selected_item().map(|i| i.file_name).unwrap_or_default())
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight(650))
                                    .text_color(t.text),
                            )
                            .child(
                                text(move || u.selected_item().map(|i| i.path).unwrap_or_default())
                                    .text_size(px(10.5))
                                    .text_color(t.muted),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .gap(px(7.0))
                                    .child(btn_sm(
                                        move || {
                                            u.selected_item().map(|i| {
                                                if i.is_audio() { "▶ 试听" } else { "▶ 预览 / 播放" }.to_owned()
                                            }).unwrap_or_else(|| "预览".into())
                                        },
                                        t.accent,
                                        rgb(0xffffff),
                                        {
                                            move || {
                                                if let Some(it) = u.selected_item() {
                                                    if it.is_audio() {
                                                        u.play_audio(&it.path);
                                                    } else {
                                                        u.open_preview(it.id);
                                                    }
                                                }
                                            }
                                        },
                                    ))
                                    .flex_1()
                                    .child(btn_sm(
                                        move || {
                                            if u.selected_item().map(|i| i.favorite).unwrap_or(false) { "♥ 已收藏" } else { "♡ 加入收藏" }
                                        },
                                        t.panel2,
                                        t.text2,
                                        move || {
                                            if let Some(it) = u.selected_item() {
                                                u.toggle_favorite(it.id);
                                            }
                                        },
                                    ))
                                    .flex_1(),
                            )
                            .child(
                                // 定位与默认应用打开上移至常用操作区，无需滚动即可点击
                                view()
                                    .flex_row()
                                    .gap(px(7.0))
                                    .child(btn_sm("▰ 在资源管理器中定位", t.panel2, t.text2, {
                                        move || {
                                            if let Some(it) = u.selected_item() {
                                                u.reveal_item(it.path);
                                            }
                                        }
                                    }))
                                    .flex_1()
                                    .child(btn_sm("↗ 用系统默认应用打开", t.panel2, t.text2, {
                                        move || {
                                            if let Some(it) = u.selected_item() {
                                                u.open_external_item(it.path);
                                            }
                                        }
                                    }))
                                    .flex_1(),
                            )
                            .child(when(
                                move || !u.audio_status.get().is_empty(),
                                move || text(move || u.audio_status.get()).text_size(px(10.5)).text_color(t.success),
                            ))
                            .child(
                                // 星级评分
                                view()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .py(px(9.0))
                                    .border_t_1()
                                    .border_b_1()
                                    .border_color(t.border)
                                    .child(text("个人评分").text_size(px(11.5)).text_color(t.text2))
                                    .child(
                                        view()
                                            .flex_row()
                                            .gap(px(3.0))
                                            .children((1..=5).map(|n| {
                                                view()
                                                    .w(px(23.0))
                                                    .h(px(26.0))
                                                    .items_center()
                                                    .justify_center()
                                                    .on_press(move || {
                                                        if let Some(it) = u.selected_item() {
                                                            u.rate_item(it.id, n);
                                                        }
                                                    })
                                                    .child(
                                                        text("★")
                                                            .text_size(px(16.0))
                                                            .text_color(move || {
                                                                let lit = u.selected_item().map(|i| i.rating >= n).unwrap_or(false);
                                                                if lit { t.warning } else { t.faint }
                                                            })
                                                            .transition_colors()
                                                            .duration(160.0),
                                                    )
                                                    .into_element()
                                            }).collect::<Vec<_>>()),
                                    ),
                            )
                            .child(
                                // 标签编辑
                                view()
                                    .flex_col()
                                    .gap(px(7.0))
                                    .child(text("标签").text_size(px(11.0)).font_weight(FontWeight(650)).text_color(t.muted))
                                    .child(
                                        view()
                                            .flex_row()
                                            .flex_wrap()
                                            .gap(px(5.0))
                                            .child(
                                                each(
                                                    move || u.selected_item().map(|i| i.tags).unwrap_or_default(),
                                                    |tag| tag.clone(),
                                                    move |tag_sig, _| {
                                                        let tag_str = tag_sig.get();
                                                        view()
                                                            .h(px(24.0))
                                                            .px(px(7.0))
                                                            .rounded(px(6.0))
                                                            .bg(t.panel2)
                                                            .border_1()
                                                            .border_color(t.border)
                                                            .flex_row()
                                                            .items_center()
                                                            .gap(px(4.0))
                                                            .child(text(format!("#{tag_str}")).text_size(px(10.5)).text_color(t.text2))
                                                            .child(text("×").text_size(px(10.5)).text_color(t.muted))
                                                            .on_press(move || {
                                                                if let Some(it) = u.selected_item() {
                                                                    u.remove_tag(it.id, &tag_str);
                                                                }
                                                            })
                                                    },
                                                ),
                                            ),
                                    )
                                    .child(
                                        view()
                                            .flex_row()
                                            .gap(px(6.0))
                                            .child(
                                                text_input(u.tag_draft, "添加标签…", u.dark.get(), |_| {}, {
                                                    move |s| {
                                                        if let Some(it) = u_tag.selected_item() {
                                                            u_tag.add_tag(it.id, s);
                                                            u_tag.tag_draft.set(String::new());
                                                        }
                                                    }
                                                })
                                                .flex_1()
                                                .h(px(30.0)),
                                            )
                                            .child(btn_sm("添加", t.panel2, t.text, move || {
                                                let val = u_tag.tag_draft.get();
                                                if let Some(it) = u_tag.selected_item() {
                                                    u_tag.add_tag(it.id, &val);
                                                    u_tag.tag_draft.set(String::new());
                                                }
                                            })),
                                    ),
                            )
                            .child(
                                // 颜色标签
                                view()
                                    .flex_col()
                                    .gap(px(7.0))
                                    .child(text("颜色标记").text_size(px(11.0)).font_weight(FontWeight(650)).text_color(t.muted))
                                    .child(
                                        view()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(8.0))
                                            .children(
                                                [("red", 0xef6461), ("orange", 0xf0a34a), ("green", 0x48c78e), ("blue", 0x63a9ff), ("purple", 0xab8cff)]
                                                    .into_iter()
                                                    .map(|(k, hex)| {
                                                        view()
                                                            .w(px(22.0))
                                                            .h(px(22.0))
                                                            .rounded(px(11.0))
                                                            .bg(rgb(hex))
                                                            .border_2()
                                                            .border_color(move || {
                                                                if u.selected_item().map(|i| i.color == k).unwrap_or(false) { t.text } else { rgba(0x00000000) }
                                                            })
                                                            .on_press(move || {
                                                                if let Some(it) = u.selected_item() {
                                                                    let next = if it.color == k { "" } else { k };
                                                                    u.set_color(it.id, next);
                                                                }
                                                            })
                                                            .into_element()
                                                    })
                                                    .collect::<Vec<_>>(),
                                            )
                                            .child(btn_sm("清除", rgba(0x00000000), t.muted, move || {
                                                if let Some(it) = u.selected_item() {
                                                    u.set_color(it.id, "");
                                                }
                                            })),
                                    ),
                            )
                            .child(
                                view()
                                    .pt(px(10.0))
                                    .border_t_1()
                                    .border_color(t.border)
                                    .flex_col()
                                    .gap(px(3.0))
                                    .child(text("文件元数据").text_size(px(11.0)).font_weight(FontWeight(650)).text_color(t.muted).mb(px(4.0)))
                                    .child(meta_row(u, "格式类型", move || u.selected_item().map(|i| format!(".{} · {}", i.ext, cat_label(&i.category))).unwrap_or_default()))
                                    .child(meta_row(u, "文件大小", move || u.selected_item().map(|i| i.format_size()).unwrap_or_default()))
                                    .child(meta_row(u, "修改时间", move || u.selected_item().map(|i| local_time_from_secs(i.mtime)).unwrap_or_default()))
                                    .child(meta_row(u, "收录日期", move || u.selected_item().map(|i| i.added_at.clone()).unwrap_or_default()))
                                    .child(meta_row(u, "索引编号", move || u.selected_item().map(|i| format!("#{}", i.id)).unwrap_or_default()))
                                    .child(meta_row(u, "来源状态", move || "源文件在线".to_owned())),
                            )
                            .child(
                                view()
                                    .pt(px(6.0))
                                    .child(text("✓ 标签与评分仅存于本地索引，未修改原文件").text_size(px(10.5)).text_color(t.success)),
                            ),
                    ),
            ),
        )
}

// ---------------- 全屏预览 ----------------

pub fn preview_layer(u: Ui) -> View {
    view()
        .absolute()
        .inset_0()
        .z_index(150)
        .bg(rgb(0x0b0c11))
        .flex_col()
        .child(
            // 顶部工具栏
            view()
                .h(px(58.0))
                .w_full()
                .px(px(16.0))
                .flex_row()
                .items_center()
                .justify_between()
                .border_b_1()
                .border_color(rgba(0xffffff1f))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(11.0))
                        .flex_1()
                        .child(icon_btn("×", rgb(0xf3f1ed), rgba(0xffffff1a), move || u.close_preview()))
                        .child(
                            view()
                                .flex_col()
                                .gap(px(2.0))
                                .child(text(move || u.preview_item().map(|i| i.file_name).unwrap_or_default()).text_size(px(13.0)).font_weight(FontWeight(620)).text_color(rgb(0xf3f1ed)))
                                .child(text(move || u.preview_item().map(|i| format!("{} · {}", i.format_size(), i.path)).unwrap_or_default()).text_size(px(10.5)).text_color(rgba(0xffffff80)).truncate()),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(btn_sm("‹ 上一个", rgba(0xffffff14), rgb(0xf3f1ed), move || u.step_preview(-1)))
                        .child(btn_sm("下一个 ›", rgba(0xffffff14), rgb(0xf3f1ed), move || u.step_preview(1)))
                        .child(btn_sm(
                            move || {
                                if u.preview_doc.get().is_some() {
                                    if u.preview_font_scale.get() > 1.01 { "恢复标准字号".to_owned() } else { "放大阅读字号".to_owned() }
                                } else if u.preview_zoom.get() {
                                    "165% 缩放".to_owned()
                                } else {
                                    "适应窗口".to_owned()
                                }
                            },
                            rgba(0xffffff14),
                            rgb(0xf3f1ed),
                            move || {
                                if u.preview_doc.get().is_some() {
                                    let next = if u.preview_font_scale.get() > 1.01 { 1.0 } else { 1.2 };
                                    u.preview_font_scale.set(next);
                                } else {
                                    u.preview_zoom.set(!u.preview_zoom.get());
                                }
                            },
                        ))
                        .child(btn_sm("默认应用打开", rgba(0xffffff14), rgb(0xf3f1ed), move || {
                            if let Some(it) = u.preview_item() {
                                u.open_external_item(it.path);
                            }
                        })),
                ),
        )
        .child(
            view()
                .flex_1()
                .w_full()
                .items_center()
                .justify_center()
                .p(px(16.0))
                // 点击预览内容周边的空白区域关闭预览（内部内容卡均自带 on_press 吸收点击）
                .on_press(move || u.close_preview())
                .child(preview_stage(u)),
        )
        .child(
            view()
                .min_h(px(62.0))
                .w_full()
                .px(px(20.0))
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(16.0))
                .child(text(move || {
                    if let Some(doc) = u.preview_doc.get() {
                        return format!("{}  ·  共 {} 字符 / {} 行  ·  鼠标拖拽可选中复制文本", doc.encoding_label, doc.total_chars, doc.total_lines);
                    }
                    u.preview_item().map(|i| {
                        if i.category == "video" {
                            format!("{}  ·  点击画面或按空格播放/暂停", i.ext)
                        } else {
                            format!(".{}  ·  {}  ·  源文件在线", i.ext, i.format_size())
                        }
                    }).unwrap_or_default()
                }).text_size(px(11.5)).text_color(rgba(0xffffffb3)))
                .child(text("← / → 切换素材    Esc 关闭预览").text_size(px(11.0)).text_color(rgba(0xffffff66))),
        )
}

fn preview_stage(u: Ui) -> View {
    let u_vid = u;
    let u_aud = u;
    let u_img = u;
    let u_txt = u;
    let u_other = u;

    view()
        .flex_1()
        .w_full()
        .relative()
        .items_center()
        .justify_center()
        .child(when(
            move || u_txt.preview_doc.get().is_some(),
            move || text_stage(u_txt),
        ))
        .child(when(
            move || u_vid.preview_item().map(|i| i.category == "video").unwrap_or(false),
            move || video_stage(u_vid),
        ))
        .child(when(
            move || u_aud.preview_item().map(|i| i.category == "audio").unwrap_or(false),
            move || audio_stage(u_aud),
        ))
        .child(when(
            move || {
                u_img.preview_item().map(|i| i.category != "video" && i.category != "audio" && i.can_image_preview()).unwrap_or(false)
            },
            move || {
                view()
                    .w_full()
                    .h_full()
                    .items_center()
                    .justify_center()
                    .child(
                        view()
                            .w(px(1080.0))
                            .h(px(620.0))
                            .items_center()
                            .justify_center()
                            .scale(move || if u_img.preview_zoom.get() { 1.4_f32 } else { 1.0_f32 })
                            .transition_transform()
                            .duration(240.0)
                            .on_press(move || u_img.preview_zoom.set(!u_img.preview_zoom.get()))
                            .child(
                                image(move || u_img.preview_item().map(|i| i.path).unwrap_or_default())
                                    .w(px(1080.0))
                                    .h(px(620.0))
                                    .object_fit(ResizeMode::Contain),
                            ),
                    )
            },
        ))
        .child(when(
            move || {
                u_other.preview_doc.get().is_none()
                    && u_other.preview_item().map(|i| i.category != "video" && i.category != "audio" && !i.can_image_preview()).unwrap_or(false)
            },
            move || {
                let it = u_other.preview_item();
                let (ext, name, path, extra) = match it {
                    Some(i) => {
                        let is_font = i.category == "font";
                        let sample = if is_font { "山与海之间 · Aa Bb 0123" } else { "非内嵌缩略图格式" };
                        (format!(".{}", i.ext), i.file_name.clone(), i.path.clone(), format!("{sample} · {}", i.format_size()))
                    }
                    None => (String::new(), String::new(), String::new(), String::new()),
                };
                view()
                    .w(px(680.0))
                    .rounded(px(18.0))
                    .p(px(36.0))
                    .bg(rgb(0x1b1e28))
                    .on_press(move || {})
                    .border_1()
                    .border_color(rgba(0xffffff24))
                    .items_center()
                    .gap(px(12.0))
                    .child(text(ext).text_size(px(42.0)).font_weight(FontWeight(700)).text_color(rgb(0xf06b4f)))
                    .child(text(if u_other.preview_item().map(|i| i.category == "font").unwrap_or(false) { "Aa Bb Cc 山与海".to_owned() } else { name.clone() }).text_size(px(26.0)).text_color(rgb(0xf3f1ed)))
                    .child(text(extra).text_size(px(12.0)).text_color(rgba(0xffffff99)))
                    .child(text("此类格式建议在专用应用中打开查看；标签、评分与索引仍可正常使用。").text_size(px(11.5)).text_color(rgba(0xffffff77)))
                    .child(btn("用默认应用打开原文件", rgb(0xf06b4f), rgb(0xffffff), move || u_other.open_external_item(path.clone())))
            },
        ))
}

fn text_base_el(text_value: String, base_size: f32, u: Ui, color: u32) -> Text {
    text(text_value)
        .w_full()
        .whitespace_normal()
        .text_size(move || px(base_size * u.preview_font_scale.get()))
        .line_height(move || px(base_size * 1.68 * u.preview_font_scale.get()))
        .text_color(rgb(color))
}

fn text_rich_el(md_inline: &str, base_size: f32, u: Ui) -> Text {
    let mut el = text_base_el(String::new(), base_size, u, 0xe8e6e0);
    for sp in crate::text_preview::parse_inline(md_inline) {
        let color = if sp.code { 0x8fd6b8 } else if sp.link { 0x8ba7c7 } else { 0xe8e6e0 };
        let mut child = text(sp.text)
            .font_weight(FontWeight(if sp.bold { 700 } else { 400 }))
            .text_color(rgb(color));
        if sp.italic && !sp.code {
            child = child.italic();
        }
        if sp.code {
            child = child.font_family(move || "Consolas, Microsoft YaHei");
        }
        el = el.child(child);
    }
    el
}

fn text_stage(u: Ui) -> View {
    view()
        .w(px(1040.0))
        .h(px(640.0))
        .flex_col()
        .rounded(px(16.0))
        .bg(rgb(0x161821))
        .border_1()
        .border_color(rgba(0xffffff24))
        .overflow_hidden()
        .on_press(move || {})
        .child(
            // 阅读器工具栏
            view()
                .h(px(48.0))
                .w_full()
                .px(px(18.0))
                .flex_row()
                .items_center()
                .justify_between()
                .border_b_1()
                .border_color(rgba(0xffffff14))
                .child(
                    text(move || {
                        if let Some(d) = u.preview_doc.get() {
                            let mut parts = vec![d.encoding_label.clone()];
                            if d.is_markdown {
                                parts.push(if u.preview_md_raw.get() { "Markdown 原文".into() } else { "Markdown 渲染预览".into() });
                            }
                            if d.legacy_doc {
                                parts.push("粗略文本提取".into());
                            }
                            if d.byte_truncated {
                                parts.push("已读取前 8 MB（超出部分省略）".into());
                            }
                            parts.join("  ·  ")
                        } else {
                            String::new()
                        }
                    })
                    .text_size(px(11.5))
                    .text_color(rgb(0xa9b2c3)),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(when(
                            move || u.preview_doc.get().map(|d| d.is_markdown).unwrap_or(false),
                            move || {
                                btn_sm(
                                    move || if u.preview_md_raw.get() { "返回渲染预览" } else { "查看 Markdown 原文" },
                                    rgba(0xffffff12),
                                    rgb(0xd8e4f2),
                                    move || {
                                        let next = !u.preview_md_raw.get();
                                        u.preview_md_raw.set(next);
                                    },
                                )
                            },
                        ))
                        .child(btn_sm("A-", rgba(0xffffff12), rgb(0xf3f1ed), move || {
                            let next = (u.preview_font_scale.get() - 0.1).max(0.8);
                            u.preview_font_scale.set((next * 100.0).round() / 100.0);
                        }))
                        .child(text(move || format!("{}%", (u.preview_font_scale.get() * 100.0).round() as i32)).w(px(44.0)).text_size(px(11.5)).text_color(rgb(0xa9b2c3)).text_center())
                        .child(btn_sm("A+", rgba(0xffffff12), rgb(0xf3f1ed), move || {
                            let next = (u.preview_font_scale.get() + 0.1).min(1.8);
                            u.preview_font_scale.set((next * 100.0).round() / 100.0);
                        })),
                ),
        )
        .child(
            // dynamic 会在 preview_doc（切换文档/步进）或 preview_md_raw（原文切换）变化时重新构建正文子树
            dynamic(move || {
                if let Some(d) = u.preview_doc.get() {
                    if let Some(err) = &d.error {
                        let path = u.preview_item().map(|i| i.path).unwrap_or_default();
                        return view()
                            .w_full()
                            .flex_1()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(16.0))
                            .p(px(32.0))
                            .child(text("暂无法内嵌预览该文档").text_size(px(20.0)).font_weight(FontWeight(650)).text_color(rgb(0xf3f1ed)))
                            .child(
                                text(err.clone())
                                    .w(px(640.0))
                                    .whitespace_normal()
                                    .text_size(px(13.0))
                                    .line_height(px(22.0))
                                    .text_color(rgba(0xffffffa6))
                                    .text_center(),
                            )
                            .child(btn("用默认应用打开原文件", rgb(0xf06b4f), rgb(0xffffff), move || u.open_external_item(path.clone())));
                    }
                }
                let data = match u.preview_doc.get() {
                    Some(d) => d,
                    None => return view().w_full().flex_1(),
                };
                const MAX_RENDER: usize = 1200;
                let md_raw = u.preview_md_raw.get() && data.is_markdown;
                let extra_note = if data.legacy_doc {
                    Some("提示：旧版 .doc 二进制格式已尽量提取正文文本，不含字体与段落版式；完整效果请点击右上角「默认应用打开」。".to_owned())
                } else if data.blocks.len() > MAX_RENDER {
                    Some(format!("预览仅展示前 {MAX_RENDER} 个段落块，其余 {} 个段落请点击「默认应用打开」阅读。", data.blocks.len() - MAX_RENDER))
                } else if data.byte_truncated {
                    Some("文件超过 8 MB 预览上限，其余内容请点击「默认应用打开」查看。".to_owned())
                } else {
                    None
                };

                let col = if md_raw {
                    let lines: Vec<String> = data.raw_text.lines().take(MAX_RENDER).map(|s| if s.is_empty() { " ".to_owned() } else { s.to_owned() }).collect();
                    build_raw_text_col(&lines, &extra_note, u)
                } else {
                    let blocks: Vec<_> = data.blocks.iter().take(MAX_RENDER).cloned().collect();
                    build_blocks_text_col(&blocks, data.is_markdown && !data.legacy_doc, &extra_note, u)
                };

                view()
                    .w_full()
                    .flex_1()
                    .child(scroll().w_full().h_full().smooth_wheel(true).child(col))
            }),
        )
}

fn text_note_card(note: &str) -> View {
    view()
        .w_full()
        .p(px(14.0))
        .mt(px(18.0))
        .rounded(px(10.0))
        .bg(rgba(0x8ba7c716))
        .border_1()
        .border_color(rgba(0x8ba7c740))
        .child(text(note.to_owned()).w_full().whitespace_normal().text_size(px(11.5)).text_color(rgb(0xb8cbe0)))
}

fn build_blocks_text_col(blocks: &[crate::text_preview::TextBlock], is_md: bool, note: &Option<String>, u: Ui) -> View {
    let mut col = view().flex_col().w_full().gap(px(4.0)).p(px(34.0)).selectable(true);
    if blocks.is_empty() {
        col = col.child(text("（文档暂无可预览的正文文本）").text_size(px(13.5)).text_color(rgba(0xffffff88)));
    } else {
        for b in blocks {
            col = col.child(render_text_block(b.clone(), is_md, u));
        }
    }
    if let Some(n) = note {
        col = col.child(text_note_card(n));
    }
    col
}

fn build_raw_text_col(lines: &[String], note: &Option<String>, u: Ui) -> View {
    let mut col = view().flex_col().w_full().gap(px(2.0)).p(px(34.0)).selectable(true);
    for line in lines {
        col = col.child(text_base_el(line.clone(), 13.0, u, 0xd8dce6).font_family(move || "Consolas, Microsoft YaHei"));
    }
    if let Some(n) = note {
        col = col.child(text_note_card(n));
    }
    col
}

fn render_text_block(b: crate::text_preview::TextBlock, md: bool, u: Ui) -> AnyElement {
    use crate::text_preview::TextBlock;
    match b {
        TextBlock::Heading(lv, s) => {
            let base = match lv { 1 => 25.0, 2 => 21.0, 3 => 18.0, _ => 16.0 };
            let color = if lv == 1 { 0xffffff } else { 0xd8e4f2 };
            let t = text_base_el(s, base, u, color).font_weight(FontWeight(700)).mt(px(if lv == 1 { 6.0 } else { 14.0 })).mb(px(4.0));
            view().flex_col().w_full().child(t).into_element()
        }
        TextBlock::Paragraph(s) => {
            if md {
                view().flex_col().w_full().py(px(2.0)).child(text_rich_el(&s, 14.5, u)).into_element()
            } else {
                view().flex_col().w_full().py(px(2.0)).child(text_base_el(s, 14.5, u, 0xe8e6e0)).into_element()
            }
        }
        TextBlock::ListItem(marker, s) => {
            let content = if md { text_rich_el(&s, 14.5, u) } else { text_base_el(s, 14.5, u, 0xe8e6e0) };
            view()
                .flex_row()
                .items_start()
                .w_full()
                .gap(px(10.0))
                .pl(px(6.0))
                .py(px(2.0))
                .child(text(marker).w(px(26.0)).text_size(move || px(14.0 * u.preview_font_scale.get())).line_height(move || px(24.0 * u.preview_font_scale.get())).text_color(rgb(0x8ba7c7)).text_right())
                .child(view().flex_1().child(content))
                .into_element()
        }
        TextBlock::Quote(s) => {
            view()
                .w_full()
                .my(px(4.0))
                .py(px(10.0))
                .pl(px(16.0))
                .pr(px(14.0))
                .rounded(px(8.0))
                .bg(rgba(0x8ba7c714))
                .border_l(px(3.0))
                .border_l_color(rgb(0x8ba7c7))
                .child(if md { text_rich_el(&s, 14.0, u) } else { text_base_el(s, 14.0, u, 0xc7d0dd) })
                .into_element()
        }
        TextBlock::Code(s) => {
            view()
                .w_full()
                .my(px(6.0))
                .p(px(14.0))
                .rounded(px(10.0))
                .bg(rgb(0x0e1016))
                .border_1()
                .border_color(rgba(0xffffff12))
                .child(
                    text(s)
                        .w_full()
                        .whitespace_normal()
                        .font_family(move || "Consolas, Microsoft YaHei")
                        .text_size(move || px(12.5 * u.preview_font_scale.get()))
                        .line_height(move || px(20.5 * u.preview_font_scale.get()))
                        .text_color(rgb(0x9fe0c8)),
                )
                .into_element()
        }
        TextBlock::Rule => view().w_full().h(px(1.0)).bg(rgba(0xffffff24)).my(px(12.0)).into_element(),
        TextBlock::Spacer => view().w_full().h(px(8.0)).into_element(),
    }
}

fn video_stage(u: Ui) -> View {
    view()
        .w(px(1040.0))
        .h(px(585.0))
        .rounded(px(10.0))
        .on_press(move || {})
        .overflow_hidden()
        .relative()
        .bg(rgb(0x0b0c10))
        .child(
            video(move || u.preview_item().map(|i| i.path).unwrap_or_default())
                .w_full()
                .h_full()
                .paused(move || !u.preview_play.get())
                .muted(move || u.preview_muted.get())
                .repeat(true)
                .controls(false)
                .progress_interval(200.0_f32)
                .on_progress(move |p: &VideoProgress| {
                    u.preview_pos.set(p.current_time as f32);
                    u.preview_dur.set(p.duration as f32);
                })
                .on_error(move |msg: &str| u.preview_err.set(msg.to_owned())),
        )
        .child(
            when(
                move || !u.preview_play.get(),
                move || {
                    view()
                        .absolute()
                        .inset_0()
                        .items_center()
                        .justify_center()
                        .on_press(move || u.preview_play.set(true))
                        .child(
                            view()
                                .w(px(68.0))
                                .h(px(68.0))
                                .rounded(px(34.0))
                                .bg(rgba(0x0c0e14b8))
                                .border_1()
                                .border_color(rgba(0xffffff40))
                                .items_center()
                                .justify_center()
                                .child(text("▶").text_size(px(24.0)).text_color(rgb(0xffffff))),
                        )
                },
            ),
        )
        .child(
            view()
                .absolute()
                .top(px(12.0))
                .right(px(12.0))
                .px(px(10.0))
                .py(px(5.0))
                .rounded(px(7.0))
                .bg(rgb(0xf06b4f))
                .child(text(move || format!("{:.1}s / {:.1}s", u.preview_pos.get(), u.preview_dur.get())).text_size(px(11.0)).font_weight(FontWeight(600)).text_color(rgb(0xffffff))),
        )
        .child(
            view()
                .absolute()
                .bottom(px(10.0))
                .left(px(12.0))
                .right(px(12.0))
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .px(px(10.0))
                .py(px(7.0))
                .rounded(px(8.0))
                .bg(rgba(0x0c0e14b8))
                .child(btn_sm(
                    move || if u.preview_play.get() { "暂停" } else { "播放" },
                    rgb(0xf06b4f),
                    rgb(0xffffff),
                    move || u.preview_play.set(!u.preview_play.get()),
                ))
                .child(
                    view()
                        .flex_1()
                        .h(px(4.0))
                        .rounded(px(2.0))
                        .bg(rgba(0xffffff33))
                        .overflow_hidden()
                        .child(
                            view()
                                .h_full()
                                .w(move || {
                                    let d = u.preview_dur.get();
                                    if d > 0.0 { px(900.0 * (u.preview_pos.get() / d).clamp(0.0, 1.0)) } else { px(0.0) }
                                })
                                .bg(rgb(0xf06b4f)),
                        ),
                )
                .child(btn_sm(
                    move || if u.preview_muted.get() { "已静音（点击开声音）" } else { "声音已开" },
                    rgba(0xffffff26),
                    rgb(0xf3f1ed),
                    move || u.preview_muted.set(!u.preview_muted.get()),
                ))
        )
        .child(when(
            move || !u.preview_err.get().is_empty(),
            move || {
                view()
                    .absolute()
                    .bottom(px(64.0))
                    .left(px(12.0))
                    .right(px(12.0))
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .bg(rgba(0xd8463cd9))
                    .child(text(move || format!("该编码不在系统 Media Foundation 解码器支持范围内：{}（可点右上角「默认应用打开」播放 ProRes/特殊编码）", u.preview_err.get())).text_size(px(11.0)).text_color(rgb(0xffffff)))
            },
        ))
}

fn audio_stage(u: Ui) -> View {
    let path_for_play = move || u.preview_item().map(|i| i.path).unwrap_or_default();
    view()
        .w(px(680.0))
        .rounded(px(20.0))
        .bg(rgb(0x181a24))
        .on_press(move || {})
        .border_1()
        .border_color(rgba(0xffffff24))
        .p(px(28.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(18.0))
                .mb(px(20.0))
                .child(
                    view()
                        .w(px(96.0))
                        .h(px(96.0))
                        .rounded(px(12.0))
                        .bg(rgb(0x2b2230))
                        .items_center()
                        .justify_center()
                        .child(text("♫").text_size(px(38.0)).text_color(rgb(0xb192ff))),
                )
                .child(
                    view()
                        .flex_col()
                        .gap(px(6.0))
                        .child(text(move || u.preview_item().map(|i| i.name).unwrap_or_default()).text_size(px(19.0)).font_weight(FontWeight(680)).text_color(rgb(0xffffff)))
                        .child(text(move || format!(".{} · {}", u.preview_item().map(|i| i.ext).unwrap_or_default(), u.preview_item().map(|i| i.format_size()).unwrap_or_default())).text_size(px(11.5)).text_color(rgba(0xffffff99))),
                ),
        )
        .child(
            view()
                .h(px(76.0))
                .rounded(px(10.0))
                .bg(rgb(0x11131b))
                .px(px(14.0))
                .flex_row()
                .items_center()
                .gap(px(3.0))
                .children((0..56).map(|i| {
                    let h = 18.0 + ((i * i * 17 + 31) % 46) as f32;
                    view().flex_1().h(px(h)).rounded(px(2.0)).bg(rgba(0xb192ffbf)).into_element()
                }).collect::<Vec<_>>()),
        )
        .child(
            view()
                .mt(px(18.0))
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(btn("▶ 播放试听", rgb(0xf06b4f), rgb(0xffffff), {
                    move || {
                        let p = path_for_play();
                        u.play_audio(&p);
                    }
                }))
                .child(btn("停止播放", rgba(0xffffff1f), rgb(0xffffff), move || u.stop_sounds()))
                .child(text(move || u.audio_status.get()).text_size(px(11.5)).text_color(rgb(0x48c78e)).flex_1()),
        )
}

// ---------------- 全局搜索命令面板 ----------------

pub fn palette_layer(u: Ui) -> View {
    view()
        .absolute()
        .inset_0()
        .z_index(130)
        .bg(rgba(0x06070b9e))
        .flex_col()
        .items_center()
        .pt(px(88.0))
        .child(
            view()
                .w(px(640.0))
                .rounded(px(15.0))
                .bg(move || Theme::of(u.dark.get()).bg_elev)
                .border_1()
                .border_color(move || Theme::of(u.dark.get()).border_strong)
                .overflow_hidden()
                .child(
                    view()
                        .h(px(56.0))
                        .px(px(14.0))
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .border_b_1()
                        .border_color(move || Theme::of(u.dark.get()).border)
                        .child(text("⌕").text_size(px(18.0)).text_color(rgb(0xf06b4f)))
                        .child(
                            text_input(u.palette_q, "搜索名称、标签、扩展名… 试试 type:video 或 ext:raw", u.dark.get(), |_| {}, |_| {})
                                .h(px(44.0))
                                .border_color(rgba(0x00000000))
                                .bg(rgba(0x00000000))
                                .flex_1()
                                .text_size(px(14.0)),
                        )
                        .child(btn_sm("ESC", Theme::of(u.dark.get()).panel2, Theme::of(u.dark.get()).muted, move || u.palette_open.set(false))),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(6.0))
                        .px(px(12.0))
                        .py(px(10.0))
                        .border_b_1()
                        .border_color(Theme::of(u.dark.get()).border)
                        .children(
                            [("图片", "type:image"), ("视频", "type:video"), ("音频", "type:audio"), ("RAW 原片", "ext:raw"), ("已收藏", "fav:true")]
                                .into_iter()
                                .map(|(label, q)| {
                                    btn_sm(label, Theme::of(u.dark.get()).panel2, Theme::of(u.dark.get()).text2, {
                                        move || u.palette_q.set(q.to_owned())
                                    }).into_element()
                                })
                                .collect::<Vec<_>>(),
                        ),
                )
                .child(
                    view()
                        .h(px(360.0))
                        .overflow_hidden()
                        .child(
                            scroll().h(px(360.0)).child(
                                view()
                                    .flex_col()
                                    .p(px(8.0))
                                    .child(
                                        each(
                                            move || {
                                                u.db().query_items_page(&PageView::All, &u.palette_q.get(), &FilterState::default(), SortKey::DateAdded, 0, 10)
                                            },
                                            |i| i.id,
                                            move |item_sig, _| palette_result_row(u, item_sig.get()),
                                        ),
                                    )
                                    .child(when(
                                        move || {
                                            u.db().query_items_page(&PageView::All, &u.palette_q.get(), &FilterState::default(), SortKey::DateAdded, 0, 1).is_empty()
                                        },
                                        move || {
                                            view()
                                                .p(px(24.0))
                                                .items_center()
                                                .child(text(move || format!("没有找到匹配「{}」的媒体", u.palette_q.get())).text_size(px(12.0)).text_color(Theme::of(u.dark.get()).muted))
                                        },
                                    )),
                            ),
                        ),
                )
                .child(
                    view()
                        .px(px(14.0))
                        .py(px(9.0))
                        .border_t_1()
                        .border_color(Theme::of(u.dark.get()).border)
                        .bg(Theme::of(u.dark.get()).panel)
                        .flex_row()
                        .justify_between()
                        .child(text("点击名称：跳到分类并查看详情    点击「预览」：直接全屏查看").text_size(px(10.5)).text_color(Theme::of(u.dark.get()).muted))
                        .child(text("本地索引 · 即时响应").text_size(px(10.5)).text_color(Theme::of(u.dark.get()).accent)),
                ),
        )
}

fn palette_result_row(u: Ui, item: MediaItem) -> View {
    let t = Theme::of(u.dark.get());
    let id = item.id;
    let cat = item.category.clone();
    view()
        .w_full()
        .h(px(50.0))
        .px(px(10.0))
        .rounded(px(8.0))
        .flex_row()
        .items_center()
        .gap(px(11.0))
        .hover(|s| s.opacity(0.85))
        .bg(t.bg_elev)
        .child(
            badge(format!(".{}", item.ext), t.panel2, t.accent),
        )
        .child(
            view()
                .flex_col()
                .flex_1()
                .child(text(item.name.clone()).text_size(px(12.5)).font_weight(FontWeight(560)).text_color(t.text).truncate())
                .child(text(format!("{} · {}", cat_label(&cat), item.format_size())).text_size(px(10.5)).text_color(t.muted).truncate()),
        )
        .child(btn_sm("预览", t.panel2, t.text2, move || {
            u.palette_open.set(false);
            u.open_preview(id);
        }))
        .child(btn_sm("定位", t.accent_soft, t.accent, {
            move || {
                u.palette_open.set(false);
                u.navigate_category(&cat);
                u.inspector_id.set(Some(id));
            }
        }))
}

// ---------------- 模态框集合（按变体独立挂载） ----------------

pub fn add_dir_modal(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    modal_frame(
        u.dark.get(),
        540.0,
        "添加管理目录",
        "桌面版直接调用系统原生目录选择器；只读索引，不移动、不重命名、不删除你的文件。",
        vec![
            text("文件夹路径").text_size(px(11.5)).text_color(t.muted).into_element(),
            view()
                .flex_row()
                .gap(px(8.0))
                .child(text_input(u.form_path, "例如：D:\\素材库\\产品摄影 或点击右侧浏览…", u.dark.get(), |_| {}, |_| {}).flex_1())
                .child(btn("浏览…", t.panel2, t.text, move || u.browse_folder_into_form()))
                .into_element(),
            text("显示名称（可选）").text_size(px(11.5)).text_color(t.muted).into_element(),
            text_input(u.form_alias, "默认使用文件夹名称", u.dark.get(), |_| {}, |_| {}).into_element(),
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .mt(px(4.0))
                .child(text("包含所有子文件夹").text_size(px(12.0)).text_color(t.text2))
                .child(switch_btn(move || u.form_subdirs.get(), move || u.form_subdirs.set(!u.form_subdirs.get())))
                .into_element(),
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(text("记录实时监控偏好（文件新增与修改）").text_size(px(12.0)).text_color(t.text2))
                .child(switch_btn(move || u.form_watch.get(), move || u.form_watch.set(!u.form_watch.get())))
                .into_element(),
            view()
                .rounded(px(9.0))
                .p(px(11.0))
                .bg(t.success_soft)
                .child(text("✓ 首次扫描先快速列出文件并展示列表，再在后台更新索引；原文件始终留在原处。").text_size(px(11.0)).text_color(t.success))
                .into_element(),
        ],
        vec![
            btn("取消", t.panel2, t.text2, move || u.modal.set(None)).into_element(),
            btn("添加并开始扫描", t.accent, rgb(0xffffff), move || u.confirm_add_dir()).into_element(),
        ],
        move || u.modal.set(None),
    )
}

pub fn new_collection_modal(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    modal_frame(
        u.dark.get(),
        460.0,
        "新建合集",
        "用合集跨目录整理灵感，只建立引用，不会在硬盘复制原文件。",
        vec![
            text("合集名称").text_size(px(11.5)).text_color(t.muted).into_element(),
            text_input(u.form_name, "例如：春季品牌片提案素材", u.dark.get(), |_| {}, |_| {}).into_element(),
            text("备注说明（可选）").text_size(px(11.5)).text_color(t.muted).into_element(),
            text_input(u.form_note, "例如：客户提案参考与备选封面", u.dark.get(), |_| {}, |_| {}).into_element(),
        ],
        vec![
            btn("取消", t.panel2, t.text2, move || u.modal.set(None)).into_element(),
            btn("创建合集", t.accent, rgb(0xffffff), move || {
                let name = u.form_name.get().trim().to_owned();
                if name.is_empty() {
                    u.show_toast("请填写合集名称", true);
                    return;
                }
                let note = {
                    let n = u.form_note.get().trim().to_owned();
                    if n.is_empty() { "手动合集 · 点击卡片可挑选素材加入".into() } else { n }
                };
                let ids = u.selected_ids.get();
                u.db().create_collection(&name, &note, &ids);
                u.modal.set(None);
                u.selected_ids.set(Vec::new());
                u.refresh_lists();
                u.navigate(PageView::Collections);
                u.show_toast(format!("已创建合集「{name}」"), false);
            }).into_element(),
        ],
        move || u.modal.set(None),
    )
}

pub fn batch_tag_modal(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    modal_frame(
        u.dark.get(),
        440.0,
        "为所选项目添加标签",
        "标签只写入本地索引，不修改原文件属性。",
        vec![
            text(move || format!("当前已选中 {} 个项目", u.selected_ids.get().len())).text_size(px(11.5)).text_color(t.accent).into_element(),
            text_input(u.form_batch_tag, "输入标签名称，例如：待修图", u.dark.get(), |_| {}, {
                move |s| u.toggle_batch_tag(s)
            }).into_element(),
        ],
        vec![
            btn("取消", t.panel2, t.text2, move || u.modal.set(None)).into_element(),
            btn("添加标签", t.accent, rgb(0xffffff), move || {
                let s = u.form_batch_tag.get();
                if s.trim().is_empty() {
                    u.show_toast("请输入标签名称", true);
                    return;
                }
                u.toggle_batch_tag(&s);
            }).into_element(),
        ],
        move || u.modal.set(None),
    )
}

pub fn remove_source_modal(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let info = match u.modal.get() {
        Some(ModalKind::RemoveSource(id, name)) => (id, name),
        _ => (0, String::new()),
    };
    modal_frame(
        u.dark.get(),
        500.0,
        &format!("移除目录「{}」？", info.1),
        "此操作只会移除映集中的索引记录。",
        vec![
            view()
                .rounded(px(10.0))
                .p(px(13.0))
                .bg(t.success_soft)
                .child(text("✓ 硬盘上的文件夹以及其中的原始文件、EXIF 信息绝不会被删除或改动。下次重新添加该目录即可再次索引（已删除的标签关联不会恢复）。").text_size(px(11.5)).text_color(t.success))
                .into_element(),
        ],
        vec![
            btn("取消", t.panel2, t.text2, move || u.modal.set(None)).into_element(),
            btn("仅从映集移除索引", t.danger, rgb(0xffffff), move || u.remove_source(info.0)).into_element(),
        ],
        move || u.modal.set(None),
    )
}

pub fn edit_excl_modal(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let info = match u.modal.get() {
        Some(ModalKind::EditExclusions(id, name)) => (id, name),
        _ => (0, String::new()),
    };
    modal_frame(
        u.dark.get(),
        520.0,
        &format!("目录专属排除规则 · {}", info.1),
        "仅对当前来源目录生效，使用逗号或换行分隔多条规则（支持 * 通配符）。",
        vec![
            text_input(u.form_excl_text, "例如：Exports, *.psb, 临时文件夹", u.dark.get(), |_| {}, |_| {}).into_element(),
            text("示例：输入 Exports, *.tmp 后保存，扫描该目录时将自动跳过匹配项。").text_size(px(11.0)).text_color(t.muted).into_element(),
        ],
        vec![
            btn("取消", t.panel2, t.text2, move || u.modal.set(None)).into_element(),
            btn("保存规则", t.accent, rgb(0xffffff), move || {
                let val = u.form_excl_text.get();
                u.db().set_setting(&format!("src_excl_{}", info.0), &val);
                u.modal.set(None);
                u.show_toast("目录专属排除规则已保存，下次扫描生效", false);
            }).into_element(),
        ],
        move || u.modal.set(None),
    )
}

// ---------------- 筛选抽屉 ----------------

pub fn filter_drawer_layer(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let body = view()
        .flex_col()
        .gap(px(16.0))
        .child(
            view()
                .flex_col()
                .child(text("具体扩展名格式").text_size(px(11.5)).text_color(t.muted).mb(px(7.0)))
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(6.0))
                        .children(
                            ["all", "JPG", "RAW", "PNG", "WEBP", "MP4", "MOV", "MKV", "FLAC", "WAV", "MP3", "PDF", "TXT", "MD", "DOCX", "PSD"]
                                .into_iter()
                                .map(|ext| {
                                    chip(
                                        if ext == "all" { "全部格式".to_owned() } else { format!(".{ext}") },
                                        {
                                            move || u.filters.get().format == ext
                                        },
                                        u.dark.get(),
                                        move || {
                                            let mut f = u.filters.get();
                                            f.format = ext.to_owned();
                                            u.filters.set(f);
                                        },
                                    ).into_element()
                                })
                                .collect::<Vec<_>>(),
                        ),
                ),
        )
        .child(
            view()
                .flex_col()
                .child(text("最低个人评分").text_size(px(11.5)).text_color(t.muted).mb(px(7.0)))
                .child(
                    view()
                        .flex_row()
                        .gap(px(5.0))
                        .children(
                            [(0, "不限"), (1, "1★+"), (3, "3★+"), (4, "4★+"), (5, "5★+")]
                                .into_iter()
                                .map(|(n, label)| {
                                    chip(label, move || u.filters.get().min_rating == n, u.dark.get(), move || {
                                        let mut f = u.filters.get();
                                        f.min_rating = n;
                                        u.filters.set(f);
                                    }).into_element()
                                })
                                .collect::<Vec<_>>(),
                        ),
                ),
        )
        .child(
            view()
                .flex_col()
                .child(text("来源目录范围").text_size(px(11.5)).text_color(t.muted).mb(px(7.0)))
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(5.0))
                        .child(chip("全部来源", move || u.filters.get().source_id.is_none(), u.dark.get(), move || {
                            let mut f = u.filters.get();
                            f.source_id = None;
                            u.filters.set(f);
                        }))
                        .child(
                            each(
                                move || u.sources.get(),
                                |s| s.id,
                                move |s_sig, _| {
                                    let sid = s_sig.get().id;
                                    chip(move || s_sig.get().name, move || u.filters.get().source_id == Some(sid), u.dark.get(), move || {
                                        let mut f = u.filters.get();
                                        f.source_id = Some(sid);
                                        u.filters.set(f);
                                    })
                                },
                            ),
                        ),
                ),
        )
        .child(
            view()
                .flex_col()
                .gap(px(12.0))
                .child(text("更多条件").text_size(px(11.5)).text_color(t.muted))
                .child(
                    view()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .child(text("仅显示已收藏的文件").text_size(px(12.0)).text_color(t.text2))
                        .child(switch_btn(move || u.filters.get().fav_only, move || {
                            let mut f = u.filters.get();
                            f.fav_only = !f.fav_only;
                            u.filters.set(f);
                        })),
                )
        );

    let footer = view()
        .flex_row()
        .justify_end()
        .gap(px(8.0))
        .child(btn("重置全部", t.panel2, t.text2, move || u.reset_filters()))
        .child(btn("完成筛选", t.accent, rgb(0xffffff), move || {
            u.reload_items();
            u.filter_drawer.set(false);
        }));

    drawer_frame(u.dark.get(), 360.0, "高级筛选", "修改条件实时过滤当前区域", body, Some(footer), move || {
        u.reload_items();
        u.filter_drawer.set(false);
    })
}

// ---------------- 任务中心抽屉 ----------------

pub fn task_drawer_layer(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let body = view()
        .flex_col()
        .gap(px(12.0))
        .child(when(
            move || u.task.get().active,
            move || active_task_card(u),
        ))
        .child(when(
            move || !u.task.get().active,
            move || {
                view()
                    .rounded(px(11.0))
                    .p(px(13.0))
                    .bg(t.success_soft)
                    .border_1()
                    .border_color(rgba(0x48c78e33))
                    .child(text("✓ 当前没有正在运行的扫描或比对任务。点击顶部「扫描目录」可随时重新扫描并强制同步索引。").text_size(px(11.5)).text_color(t.success))
            },
        ))
        .child(
            view()
                .rounded(px(11.0))
                .p(px(13.0))
                .bg(t.card)
                .border_1()
                .border_color(t.border)
                .child(text("▣ 缩略图与预览解码").text_size(px(12.0)).font_weight(FontWeight(600)).text_color(t.text).mb(px(5.0)))
                .child(text("滚动到可视区域时由 NSH 原生图片引擎后台按需解码并降采样，不阻塞界面。").text_size(px(11.0)).text_color(t.muted)),
        )
        .child(text("会话任务记录").text_size(px(12.0)).font_weight(FontWeight(650)).text_color(t.muted).mt(px(4.0)))
        .child(when(
            move || u.history.get().is_empty(),
            move || text("本次运行还没有完成的后台任务记录。").text_size(px(11.0)).text_color(t.muted),
        ))
        .child(
            each(
                move || u.history.get(),
                |h| format!("{}-{}", h.time, h.title),
                move |h_sig, _| {
                    let h = h_sig.get();
                    let icon = if h.ok { "✓" } else { "⚠" };
                    view()
                        .rounded(px(10.0))
                        .p(px(11.0))
                        .bg(t.card)
                        .border_1()
                        .border_color(t.border)
                        .child(text(format!("{icon}  {}", h.title)).text_size(px(12.0)).font_weight(FontWeight(600)).text_color(if h.ok { t.text } else { t.warning }))
                        .child(text(h.detail).text_size(px(11.0)).text_color(t.muted).mt(px(4.0)))
                        .child(text(h.time).text_size(px(10.0)).text_color(t.faint).mt(px(4.0)))
                },
            ),
        );

    drawer_frame(u.dark.get(), 390.0, "任务中心", "扫描、索引与重复检测进度", body, None, move || u.task_drawer.set(false))
}

fn active_task_card(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    view()
        .rounded(px(11.0))
        .p(px(13.0))
        .bg(t.card)
        .border_1()
        .border_color(t.accent_border)
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_center()
                .mb(px(9.0))
                .child(text(move || u.task.get().name).text_size(px(12.5)).font_weight(FontWeight(620)).text_color(t.text))
                .child(badge(move || format!("{:.0}%", u.task.get().progress), t.accent_soft, t.accent)),
        )
        .child(
            view()
                .w_full()
                .h(px(6.0))
                .rounded(px(3.0))
                .bg(t.panel2)
                .overflow_hidden()
                .child(
                    view()
                        .h_full()
                        .w(move || px(340.0 * (u.task.get().progress / 100.0).clamp(0.0, 1.0)))
                        .bg(t.accent),
                ),
        )
        .child(
            view()
                .flex_row()
                .justify_between()
                .mt(px(7.0))
                .child(text(move || format!("已处理 {} 项", u.task.get().scanned)).text_size(px(11.0)).text_color(t.muted))
                .child(text(move || if u.task.get().paused { "已暂停" } else { "后台运行中" }).text_size(px(11.0)).text_color(t.accent)),
        )
        .child(
            text(move || u.task.get().current)
                .text_size(px(10.0))
                .text_color(t.muted)
                .mt(px(8.0))
                .truncate(),
        )
        .child(
            view()
                .flex_row()
                .gap(px(8.0))
                .mt(px(10.0))
                .child(btn_sm(
                    move || if u.task.get().paused { "继续任务" } else { "暂停任务" },
                    t.panel2,
                    t.text,
                    move || u.toggle_pause_task(),
                ))
                .child(btn_sm("取消扫描", t.panel2, t.danger, move || u.cancel_task())),
        )
}

// ---------------- Toast ----------------

pub fn toast_layer(u: Ui) -> View {
    view()
        .absolute()
        .bottom(px(20.0))
        .right(px(20.0))
        .z_index(200)
        .child(
            when(
                move || u.toast.get().is_some(),
                move || {
                    view()
                        .max_w(px(440.0))
                        .min_w(px(260.0))
                        .rounded(px(11.0))
                        .px(px(14.0))
                        .py(px(11.0))
                        .bg(move || Theme::of(u.dark.get()).bg_elev)
                        .border_1()
                        .border_color(move || {
                            let warn = u.toast.get().map(|t| t.2).unwrap_or(false);
                            if warn { Theme::of(u.dark.get()).warning } else { Theme::of(u.dark.get()).accent_border }
                        })
                        .flex_row()
                        .items_center()
                        .gap(px(9.0))
                        .on_press(move || u.toast.set(None))
                        .child(
                            text(move || if u.toast.get().map(|t| t.2).unwrap_or(false) { "⚠" } else { "✓" })
                                .text_size(px(13.0))
                                .text_color(move || if u.toast.get().map(|t| t.2).unwrap_or(false) { Theme::of(u.dark.get()).warning } else { Theme::of(u.dark.get()).success }),
                        )
                        .child(
                            text(move || u.toast.get().map(|t| t.1).unwrap_or_default())
                                .text_size(px(12.0))
                                .text_color(move || Theme::of(u.dark.get()).text),
                        )
                },
            ),
        )
}
