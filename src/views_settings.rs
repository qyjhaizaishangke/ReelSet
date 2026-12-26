use std::path::Path;

use nsh_core::color::{rgb, rgba};
use nsh_core::prelude::*;

use crate::model::{LayoutMode, RULE_SEEDS, SettingsTab, SourceDir};
use crate::theme::Theme;
use crate::ui_state::Ui;
use crate::views_browse::page_scroll_pub;
use crate::widgets::{badge, btn, btn_sm, switch_btn, text_input};

pub fn settings_view(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let mut tabs = view().w(px(188.0)).flex_col().gap(px(3.0));
    for tab in SettingsTab::ALL {
        tabs = tabs.child(
            view()
                .h(px(36.0))
                .px(px(11.0))
                .rounded(px(8.0))
                .flex_row()
                .items_center()
                .gap(px(9.0))
                .bg({
                    let u = u;
                    move || if u.settings_tab.get() == tab { Theme::of(u.dark.get()).accent_soft } else { rgba(0x00000000) }
                })
                .on_press({
                    move || {
                        if u.settings_tab.get() != tab {
                            u.settings_tab.set(tab);
                        }
                    }
                })
                .child(text(tab.glyph()).text_size(px(12.0)).w(px(15.0)).text_color(t.accent))
                .child(
                    text(tab.label().to_owned())
                        .text_size(px(12.5))
                        .text_color({
                            let u = u;
                            move || {
                                let t2 = Theme::of(u.dark.get());
                                if u.settings_tab.get() == tab { t2.accent } else { t2.text2 }
                            }
                        }),
                ),
        );
    }

    let body = view()
        .flex_1()
        .child(when(move || u.settings_tab.get() == SettingsTab::Directories, move || directories_tab(u)))
        .child(when(move || u.settings_tab.get() == SettingsTab::Types, move || types_tab(u)))
        .child(when(move || u.settings_tab.get() == SettingsTab::General, move || general_tab(u)))
        .child(when(move || u.settings_tab.get() == SettingsTab::Performance, move || performance_tab(u)))
        .child(when(move || u.settings_tab.get() == SettingsTab::Privacy, move || privacy_tab(u)));

    page_scroll_pub(
        view()
            .flex_col()
            .child(
                view()
                    .mb(px(20.0))
                    .child(text("PREFERENCES").text_size(px(11.0)).font_weight(FontWeight(600)).text_color(t.accent).mb(px(6.0)))
                    .child(text("设置").text_size(px(23.0)).font_weight(FontWeight(680)).text_color(t.text))
                    .child(text("管理扫描目录、文件类型边界、外观与本地数据策略。").text_size(px(12.0)).text_color(t.muted).mt(px(5.0))),
            )
            .child(
                view()
                    .flex_row()
                    .items_start()
                    .gap(px(26.0))
                    .child(tabs)
                    .child(body),
            ),
    )
}

fn setting_card(u: Ui, title: &str, sub: &str, body: View) -> View {
    let t = Theme::of(u.dark.get());
    view()
        .mb(px(14.0))
        .rounded(px(12.0))
        .bg(t.card)
        .border_1()
        .border_color(t.border)
        .overflow_hidden()
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_center()
                .px(px(18.0))
                .py(px(13.0))
                .border_b_1()
                .border_color(t.border)
                .child(
                    view()
                        .flex_col()
                        .gap(px(3.0))
                        .child(text(title.to_owned()).text_size(px(13.5)).font_weight(FontWeight(640)).text_color(t.text))
                        .child(text(sub.to_owned()).text_size(px(11.0)).text_color(t.muted)),
                ),
        )
        .child(view().px(px(18.0)).py(px(12.0)).child(body))
}

// ---------------- 媒体目录 ----------------

fn directories_tab(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let u_head = u;

    let sources_list = each(
        move || u.sources.get(),
        |s| s.id,
        move |item, _| source_card(u, item),
    );

    let src_card = setting_card(
        u,
        "已添加的管理目录",
        "目录被添加后，映集只读取符合启用规则的文件并建立本地索引。关闭开关不会删除已索引内容。",
        view().flex_col().child(sources_list).child(
            view()
                .mt(px(8.0))
                .child(view().flex_row().child(btn("＋ 添加管理目录", t.accent, rgb(0xffffff), move || u_head.open_add_dir_modal()).w(px(156.0)))),
        ),
    );

    // 全局排除规则
    let u_excl = u;
    let excl_card = setting_card(
        u,
        "扫描排除规则（通配符）",
        "支持 * 与 ?，例如 *.tmp、Exports、node_modules。被排除的文件不会被索引。",
        view()
            .flex_col()
            .gap(px(10.0))
            .child(
                view()
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        text_input(u.form_exclusion, "例如：*.tmp 或 *.psb", u.dark.get(), |_| {}, {
                            let u = u_excl;
                            move |s| {
                                u.db().add_exclusion(s);
                                u.form_exclusion.set(String::new());
                                u.refresh_lists();
                            }
                        })
                        .flex_1(),
                    )
                    .child(btn("添加规则", t.panel2, t.text, {
                        let u = u_excl;
                        move || {
                            let val = u.form_exclusion.get();
                            if val.trim().is_empty() {
                                u.show_toast("请输入要排除的通配符规则", true);
                                return;
                            }
                            u.db().add_exclusion(&val);
                            u.form_exclusion.set(String::new());
                            u.refresh_lists();
                            u.show_toast("已添加排除规则", false);
                        }
                    })),
            )
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(6.0))
                    .child(
                        each(
                            move || u_excl.exclusions.get(),
                            |p: &String| -> String { p.clone() },
                            {
                                let u = u_excl;
                                move |p_sig: ReadSignal<String>, _| {
                                    let p_val = p_sig.get();
                                    view()
                                        .h(px(26.0))
                                        .px(px(8.0))
                                        .rounded(px(6.0))
                                        .bg(t.panel2)
                                        .border_1()
                                        .border_color(t.border)
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(text(move || p_sig.get()).text_size(px(11.0)).text_color(t.text2))
                                        .child(text("×").text_size(px(12.0)).text_color(t.muted))
                                        .on_press(move || {
                                            u.db().remove_exclusion(&p_val);
                                            u.refresh_lists();
                                        })
                                }
                            },
                        ),
                    ),
            ),
    );

    // 自定义扩展名
    let u_cx = u;
    let custom_card = setting_card(
        u,
        "自定义扩展名映射",
        "内置格式列表里没有的新格式（如 .exr、.kra），可手动指定归入哪个大类。",
        view()
            .flex_col()
            .gap(px(10.0))
            .child(
                view()
                    .flex_row()
                    .gap(px(8.0))
                    .child(text_input(u.form_custom_ext, "输入扩展名，如 exr", u.dark.get(), |_| {}, |_| {}).w(px(180.0)))
                    .child(
                        btn_sm(
                            move || {
                                let key = u_cx.form_custom_rule.get();
                                let label = RULE_SEEDS.iter().find(|r| r.key == key).map(|r| r.label).unwrap_or("图片");
                                format!("归入：{label} ▾")
                            },
                            t.panel2,
                            t.text2,
                            move || {
                                let cur = u_cx.form_custom_rule.get();
                                let idx = RULE_SEEDS.iter().position(|r| r.key == cur).unwrap_or(0);
                                let next = RULE_SEEDS[(idx + 1) % RULE_SEEDS.len()].key;
                                u_cx.form_custom_rule.set(next.to_owned());
                            },
                        ),
                    )
                    .child(btn_sm("添加", t.accent, rgb(0xffffff), {
                        let u = u_cx;
                        move || {
                            let ext = u.form_custom_ext.get();
                            if ext.trim().is_empty() {
                                u.show_toast("请先输入扩展名", true);
                                return;
                            }
                            u.db().add_custom_ext(&ext, &u.form_custom_rule.get());
                            u.form_custom_ext.set(String::new());
                            u.refresh_lists();
                            u.show_toast("已加入自定义扩展名映射", false);
                        }
                    })),
            )
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(6.0))
                    .child(
                        each(
                            move || { u_cx.rev.get(); u_cx.db().list_custom_exts() },
                            |p: &(String, String)| -> String { p.0.clone() },
                            {
                                let u = u_cx;
                                move |p_sig: ReadSignal<(String, String)>, _| {
                                    let (ext, _) = p_sig.get();
                                    view()
                                        .h(px(26.0))
                                        .px(px(8.0))
                                        .rounded(px(6.0))
                                        .bg(t.accent_soft)
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(text(format!(".{ext}")).text_size(px(11.0)).text_color(t.accent))
                                        .child(text("×").text_size(px(11.0)).text_color(t.accent))
                                        .on_press(move || {
                                            u.db().remove_custom_ext(&ext);
                                            u.refresh_lists();
                                        })
                                }
                            },
                        ),
                    ),
            ),
    );

    view().flex_col().child(src_card).child(excl_card).child(custom_card)
}

fn source_card(u: Ui, item: ReadSignal<SourceDir>) -> View {
    let t = Theme::of(u.dark.get());

    view()
        .mb(px(10.0))
        .rounded(px(10.0))
        .p(px(12.0))
        .bg(t.panel)
        .border_1()
        .border_color(t.border)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .mb(px(8.0))
                .child(
                    view()
                        .flex_col()
                        .gap(px(4.0))
                        .flex_1()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(7.0))
                                .child(text(move || item.get().name).text_size(px(12.5)).font_weight(FontWeight(640)).text_color(t.text))
                                .child(text(move || if item.get().online { "在线" } else { "离线/未挂载" }).text_size(px(10.0)).text_color(move || if item.get().online { t.success } else { t.warning }))
                                .child(text(move || if item.get().enabled { "" } else { "已暂停扫描" }).text_size(px(10.0)).text_color(t.muted)),
                        )
                        .child(text(move || item.get().path).text_size(px(10.5)).text_color(t.muted).truncate()),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(7.0))
                        .child(text("扫描").text_size(px(11.0)).text_color(t.text2))
                        .child(switch_btn(
                            move || item.get().enabled,
                            {
                                move || {
                                    let s = item.get();
                                    u.db().update_source_flag(s.id, "enabled", !s.enabled);
                                    u.refresh_lists();
                                }
                            },
                        )),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap(px(8.0))
                .child(
                    text(move || format!("已索引 {} 个文件 · 上次扫描 {}", item.get().count, item.get().last_scan))
                        .text_size(px(10.5))
                        .text_color(t.muted),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .child(btn_sm("扫描此目录", t.panel2, t.text2, {
                            move || u.start_scan_for_source(Some(item.get().id))
                        }))
                        .child(btn_sm("排除规则", t.panel2, t.text2, {
                            move || {
                                let s = item.get();
                                let txt = u.db().get_raw_setting(&format!("src_excl_{}", s.id));
                                u.form_excl_text.set(txt);
                                u.modal.set(Some(crate::model::ModalKind::EditExclusions(s.id, s.name)));
                            }
                        }))
                        .child(when(
                            move || !item.get().online,
                            move || btn_sm("重新同步目录", t.accent_soft, t.accent, {
                                move || {
                                    u.db().set_source_online(item.get().id, true);
                                    u.refresh_lists();
                                    u.start_scan_for_source(Some(item.get().id));
                                    u.show_toast("正在重新扫描并同步该目录索引", false);
                                }
                            }),
                        ))
                        .child(btn_sm("移除索引", rgba(0xef64611f), t.danger, {
                            move || {
                                let s = item.get();
                                u.modal.set(Some(crate::model::ModalKind::RemoveSource(s.id, s.name)));
                            }
                        })),
                ),
        )
}

// ---------------- 文件类型与规则 ----------------

fn types_tab(u: Ui) -> View {
    let mut rows = view().flex_col().gap(px(11.0)).mt(px(4.0));
    let total = RULE_SEEDS.len();
    let mut i = 0usize;
    while i < total {
        let mut row = view().flex_row().gap(px(11.0)).w_full();
        row = row.child(rule_card(u, i));
        if i + 1 < total {
            row = row.child(rule_card(u, i + 1));
        } else {
            // 奇数张卡片时补一个等宽占位，保证最后一张与其他卡片一样占半行宽度
            row = row.child(view().flex_1());
        }
        rows = rows.child(row);
        i += 2;
    }

    view()
        .flex_col()
        .child(
            view()
                .rounded(px(11.0))
                .p(px(13.0))
                .mb(px(14.0))
                .bg(t_info_bg(u.dark.get()))
                .border_1()
                .border_color(t_border(u.dark.get()))
                .child(text("规则说明：图片、音频、视频默认开启；字体默认开启作展示（可随时关闭）。关闭开关只停止扫描新增文件，已入库素材依然可浏览、打标签和预览；压缩包绝不会被自动解压。").text_size(px(11.5)).text_color(Theme::of(u.dark.get()).text2)),
        )
        .child(rows)
}

fn t_info_bg(d: bool) -> nsh_core::color::Rgba { Theme::of(d).accent_soft }
fn t_border(d: bool) -> nsh_core::color::Rgba { Theme::of(d).accent_border }

fn rule_card(u: Ui, seed_idx: usize) -> View {
    let t = Theme::of(u.dark.get());
    let seed = &RULE_SEEDS[seed_idx];
    let key = seed.key.to_owned();
    let key_find = key.clone();
    let exts_static: Vec<String> = seed.exts.iter().take(9).map(|e| format!(".{e}")).collect();

    view()
        .flex_1()
        .rounded(px(11.0))
        .p(px(13.0))
        .bg(t.card)
        .border_1()
        .border_color(t.border)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .mb(px(8.0))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(7.0))
                        .child(text(seed.label).text_size(px(13.0)).font_weight(FontWeight(640)).text_color(t.text))
                        .child(badge(if seed.recommended { "推荐" } else { "可选" }, t.panel2, t.muted)),
                )
                .child(switch_btn(
                    move || {
                        u.rules.get().into_iter().find(|r| r.key == key_find).map(|r| r.enabled).unwrap_or(false)
                    },
                    move || {
                        let cur = u.rules.get().into_iter().find(|r| r.key == key).map(|r| r.enabled).unwrap_or(false);
                        u.db().set_rule_enabled(&key, !cur);
                        u.refresh_lists();
                        u.show_toast(if !cur { format!("已开启「{}」目录扫描", seed.label) } else { format!("已停止「{}」新文件扫描（已索引内容保留）", seed.label) }, false);
                    },
                )),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap(px(4.0))
                .children(exts_static.into_iter().map(|e| badge(e, t.panel2, t.muted).into_element()).collect::<Vec<_>>()),
        )
}

// ---------------- 通用与外观 ----------------

fn general_tab(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let theme_card = setting_card(
        u,
        "界面主题",
        "深色放映室适合长时间看图剪辑；浅色纸感适合明亮办公环境。",
        view()
            .flex_row()
            .gap(px(12.0))
            .child(theme_choice(u, false, "浅色纸感", "明亮底色 + 暖珊瑚强调色", 0xf3f2ee, 0x1d2027))
            .child(theme_choice(u, true, "深色放映室", "低干扰深色工作台 + 珊瑚焦点", 0x111217, 0xf2f0eb)),
    );

    let display_card = setting_card(
        u,
        "浏览与窗口",
        "调整默认浏览密度与窗口关闭行为。",
        view()
            .flex_col()
            .gap(px(12.0))
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(text("默认浏览布局").text_size(px(12.5)).text_color(t.text))
                    .child(
                        view()
                            .flex_row()
                            .gap(px(6.0))
                            .child(btn_sm("网格视图", if u.layout.get() == LayoutMode::Grid { t.accent_soft } else { t.panel2 }, t.text, {
                                let u = u;
                                move || u.layout.set(LayoutMode::Grid)
                            }))
                            .child(btn_sm("列表视图", t.panel2, t.text, {
                                let u = u;
                                move || u.layout.set(LayoutMode::List)
                            })),
                    ),
            )
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(text("关闭窗口按钮时最小化到系统托盘（托盘菜单可退出或恢复）").text_size(px(12.5)).text_color(t.text))
                    .child(switch_btn(move || u.close_to_tray.get(), move || u.toggle_close_to_tray())),
            ),
    );

    view().flex_col().child(theme_card).child(display_card)
}

fn theme_choice(u: Ui, dark_val: bool, title: &str, sub: &str, bg_hex: u32, fg_hex: u32) -> View {
    view()
        .flex_1()
        .rounded(px(10.0))
        .p(px(13.0))
        .bg(rgb(bg_hex))
        .border_2()
        .border_color(move || if u.dark.get() == dark_val { Theme::of(u.dark.get()).accent } else { t_border(u.dark.get()) })
        .on_press(move || u.set_dark(dark_val))
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_center()
                .mb(px(8.0))
                .child(text(title.to_owned()).text_size(px(12.5)).font_weight(FontWeight(650)).text_color(rgb(fg_hex)))
                .child(text("✓".to_owned()).text_size(px(12.0)).text_color(rgb(0xf06b4f))),
        )
        .child(text(sub.to_owned()).text_size(px(10.5)).text_color(rgb(fg_hex)))
}

// ---------------- 性能与缓存 ----------------

fn performance_tab(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let db_path = u.db().path();
    let db_mb = std::fs::metadata(&db_path).map(|m| m.len() as f64 / (1024.0 * 1024.0)).unwrap_or(0.0);

    let stats = setting_card(
        u,
        "本地索引概况",
        "所有数据都保存在本机 SQLite 数据库（WAL 模式）中，无需联网。",
        view()
            .flex_row()
            .gap(px(10.0))
            .child(stat_box("已索引文件", move || u.count_of("__all").to_string(), u.dark.get()))
            .child(stat_box("来源目录", move || u.sources.get().len().to_string(), u.dark.get()))
            .child(stat_box("索引库大小", move || format!("{db_mb:.2} MB"), u.dark.get())),
    );

    let db_info = setting_card(
        u,
        "索引文件位置与后台策略",
        &format!("{}", db_path.display()),
        view()
            .flex_col()
            .gap(px(10.0))
            .child(text("后台扫描线程采用两遍遍历：先快速统计匹配文件总数以计算精确进度，再以 300 条一批的事务批量写入 SQLite。UI 与扫描线程通过消息通道解耦，扫描大目录时窗口保持流畅。暂停和取消均立即响应。").text_size(px(11.5)).text_color(t.text2).line_height(px(18.0)))
            .child(
                view()
                    .flex_row()
                    .gap(px(8.0))
                    .child(btn_sm("打开数据库所在目录", t.panel2, t.text2, {
                        let dir = db_path.parent().map(Path::new).unwrap_or(Path::new(".")).to_string_lossy().to_string();
                        move || u.open_external_item(dir.clone())
                    }))
                    .child(btn_sm("重新扫描全部启用目录", t.accent, rgb(0xffffff), move || u.start_all_scan())),
            ),
    );

    view().flex_col().child(stats).child(db_info)
}

fn stat_box(label: &str, val_fn: impl Fn() -> String + 'static, dark: bool) -> View {
    let t = Theme::of(dark);
    view()
        .flex_1()
        .rounded(px(9.0))
        .p(px(11.0))
        .bg(t.panel2)
        .child(text(label.to_owned()).text_size(px(10.5)).text_color(t.muted))
        .child(text(val_fn).text_size(px(20.0)).font_weight(FontWeight(700)).text_color(t.accent).mt(px(4.0)))
}

// ---------------- 数据与隐私 ----------------

fn privacy_tab(u: Ui) -> View {
    let t = Theme::of(u.dark.get());
    let c1 = setting_card(
        u,
        "非破坏式数据承诺",
        "映集是一个索引器与浏览器，不是硬盘文件的搬运工。",
        view()
            .flex_col()
            .gap(px(9.0))
            .child(text("✓ 从不自动移动、重命名、修改或删除磁盘上的原始文件").text_size(px(12.0)).text_color(t.text))
            .child(text("✓ 标签、评分、颜色标记与合集引用只写入本地 SQLite 索引").text_size(px(12.0)).text_color(t.text))
            .child(text("✓ 移除来源目录只会清除索引记录，不会触碰文件夹里的任何内容").text_size(px(12.0)).text_color(t.text))
            .child(text("✓ 压缩包只记录文件信息，绝不自动解压到磁盘执行").text_size(px(12.0)).text_color(t.text)),
    );

    let export = setting_card(
        u,
        "备份与导出索引",
        "将当前所有文件的元数据、标签与评分导出为 JSON，方便备份或迁移。",
        view()
            .flex_row()
            .gap(px(8.0))
            .child(btn("导出全部元数据 JSON", t.accent, rgb(0xffffff), move || u.export_metadata()))
            .child(btn("在文件管理器中打开数据目录", t.panel2, t.text2, {
                let u = u;
                move || {
                    let dir = u.db().path().parent().map(Path::new).unwrap_or(Path::new(".")).to_string_lossy().to_string();
                    u.open_external_item(dir);
                }
            })),
    );

    view().flex_col().child(c1).child(export)
}
