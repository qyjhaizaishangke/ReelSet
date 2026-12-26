use nsh_core::color::Rgba;

/// 设计稿色板：与 design/css/styles.css 完全对应。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    pub dark: bool,
    pub bg: Rgba,
    pub bg_elev: Rgba,
    pub panel: Rgba,
    pub panel2: Rgba,
    pub card: Rgba,
    pub card_hover: Rgba,
    pub card_active: Rgba,
    pub border: Rgba,
    pub border_strong: Rgba,
    pub text: Rgba,
    pub text2: Rgba,
    pub muted: Rgba,
    pub faint: Rgba,
    pub accent: Rgba,
    pub accent_hover: Rgba,
    pub accent_soft: Rgba,
    pub accent_border: Rgba,
    pub success: Rgba,
    pub success_soft: Rgba,
    pub warning: Rgba,
    pub warning_soft: Rgba,
    pub danger: Rgba,
}

use nsh_core::color::{rgb, rgba};

impl Theme {
    pub const fn dark() -> Self {
        Self {
            dark: true,
            bg: rgb(0x111217),
            bg_elev: rgb(0x171920),
            panel: rgb(0x16181e),
            panel2: rgb(0x1d1f27),
            card: rgb(0x1b1d24),
            card_hover: rgb(0x22252e),
            card_active: rgb(0x282b36),
            border: rgba(0xffffff13),
            border_strong: rgba(0xffffff24),
            text: rgb(0xf2f0eb),
            text2: rgb(0xb7bac4),
            muted: rgb(0x858b98),
            faint: rgb(0x5f6572),
            accent: rgb(0xf06b4f),
            accent_hover: rgb(0xff7d61),
            accent_soft: rgba(0xf06b4f24),
            accent_border: rgba(0xf06b4f5c),
            success: rgb(0x48c78e),
            success_soft: rgba(0x48c78e21),
            warning: rgb(0xeab356),
            warning_soft: rgba(0xeab35624),
            danger: rgb(0xef6461),
        }
    }

    pub const fn light() -> Self {
        Self {
            dark: false,
            bg: rgb(0xf3f2ee),
            bg_elev: rgb(0xffffff),
            panel: rgb(0xfaf9f6),
            panel2: rgb(0xf0efeb),
            card: rgb(0xffffff),
            card_hover: rgb(0xf7f5f0),
            card_active: rgb(0xeeeae4),
            border: rgba(0x181a2016),
            border_strong: rgba(0x181a2029),
            text: rgb(0x1d2027),
            text2: rgb(0x4e535f),
            muted: rgb(0x777d89),
            faint: rgb(0xa1a5ae),
            accent: rgb(0xe3583d),
            accent_hover: rgb(0xd24a30),
            accent_soft: rgba(0xe3583d1c),
            accent_border: rgba(0xe3583d4d),
            success: rgb(0x249e68),
            success_soft: rgba(0x249e681f),
            warning: rgb(0xc78927),
            warning_soft: rgba(0xc7892724),
            danger: rgb(0xd94340),
        }
    }

    pub fn of(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }
}

pub fn cat_color(cat: &str) -> u32 {
    match cat {
        "image" => 0x63b3ff,
        "audio" => 0xb192ff,
        "video" => 0xf0786a,
        "font" => 0xf2be60,
        "design" => 0xf48ec7,
        "model" => 0x52cbb4,
        "doc" => 0x8ba7c7,
        "subtitle" => 0x9ccc65,
        "archive" => 0xc0a0e8,
        _ => 0x9aa1ad,
    }
}

pub fn cat_label(cat: &str) -> &'static str {
    match cat {
        "image" => "图片",
        "audio" => "音频",
        "video" => "视频",
        "font" => "字体",
        "design" => "设计源文件",
        "model" => "3D 模型",
        "doc" => "文档与电子书",
        "subtitle" => "字幕",
        "archive" => "压缩文件",
        _ => "其他",
    }
}

pub fn cat_glyph(cat: &str) -> &'static str {
    match cat {
        "image" => "▣",
        "audio" => "♫",
        "video" => "▶",
        "font" => "Aa",
        "design" => "◆",
        "model" => "◈",
        "doc" => "▤",
        "subtitle" => "≡",
        "archive" => "▥",
        _ => "▦",
    }
}
