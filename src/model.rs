use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub struct MediaItem {
    pub id: i64,
    pub source_id: i64,
    pub path: String,
    pub file_name: String,
    pub name: String,
    pub ext: String,
    pub category: String,
    pub size: i64,
    pub mtime: i64,
    pub added_at: String,
    pub rating: i32,
    pub favorite: bool,
    pub color: String,
    pub tags: Vec<String>,
    pub offline: bool,
}

impl MediaItem {
    pub fn format_size(&self) -> String {
        format_bytes(self.size)
    }

    pub fn can_image_preview(&self) -> bool {
        matches!(
            self.ext.as_str(),
            "JPG" | "JPEG" | "PNG" | "WEBP" | "SVG" | "GIF" | "BMP" | "ICO" | "TIF" | "TIFF" | "HEIC" | "HEIF" | "AVIF"
        )
    }

    pub fn is_audio(&self) -> bool {
        self.category == "audio"
    }

    pub fn can_text_preview(&self) -> bool {
        matches!(self.ext.as_str(), "TXT" | "MD" | "MARKDOWN" | "DOC" | "DOCX")
    }
}

pub fn format_bytes(bytes: i64) -> String {
    let b = bytes.max(0) as f64;
    if b >= 1024.0 * 1024.0 * 1024.0 {
        format!("{:.2} GB", b / (1024.0 * 1024.0 * 1024.0))
    } else if b >= 1024.0 * 1024.0 {
        format!("{:.1} MB", b / (1024.0 * 1024.0))
    } else if b >= 1024.0 {
        format!("{:.0} KB", b / 1024.0)
    } else {
        format!("{} B", b as i64)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SourceDir {
    pub id: i64,
    pub name: String,
    pub path: String,
    pub enabled: bool,
    pub watch: bool,
    pub subdirs: bool,
    pub online: bool,
    pub last_scan: String,
    pub count: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Collection {
    pub id: i64,
    pub name: String,
    pub note: String,
    pub count: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RuleConfig {
    pub key: String,
    pub label: String,
    pub cat: String,
    pub enabled: bool,
    pub recommended: bool,
    pub exts: Vec<String>,
}

pub struct RuleSeed {
    pub key: &'static str,
    pub label: &'static str,
    pub cat: &'static str,
    pub recommended: bool,
    pub exts: &'static [&'static str],
}

pub const RULE_SEEDS: &[RuleSeed] = &[
    RuleSeed { key: "image", label: "图片", cat: "image", recommended: true, exts: &["jpg", "jpeg", "png", "gif", "webp", "bmp", "tiff", "tif", "heic", "heif", "avif", "svg", "ico", "jxl", "cr2", "cr3", "nef", "arw", "dng", "orf", "rw2", "raf"] },
    RuleSeed { key: "audio", label: "音频", cat: "audio", recommended: true, exts: &["mp3", "wav", "flac", "aac", "m4a", "ogg", "opus", "wma", "aiff", "ape", "ac3", "eac3"] },
    RuleSeed { key: "video", label: "视频", cat: "video", recommended: true, exts: &["mp4", "mkv", "mov", "avi", "webm", "m4v", "wmv", "flv", "mpg", "mpeg", "mts", "m2ts", "ts", "vob", "ogv", "rmvb"] },
    RuleSeed { key: "font", label: "字体", cat: "font", recommended: true, exts: &["ttf", "otf", "woff", "woff2", "ttc", "otc"] },
    RuleSeed { key: "design", label: "设计源文件", cat: "design", recommended: false, exts: &["psd", "psb", "ai", "eps", "sketch", "xcf", "fig", "xd", "cdr", "kra"] },
    RuleSeed { key: "model", label: "3D 模型", cat: "model", recommended: false, exts: &["glb", "gltf", "obj", "fbx", "stl", "ply", "dae", "blend", "3ds", "usdz", "usd"] },
    RuleSeed { key: "doc", label: "文档与电子书", cat: "doc", recommended: false, exts: &["pdf", "epub", "mobi", "azw3", "cbz", "cbr", "djvu", "txt", "md", "markdown", "doc", "docx"] },
    RuleSeed { key: "subtitle", label: "字幕", cat: "subtitle", recommended: false, exts: &["srt", "ass", "ssa", "vtt", "sub", "lrc"] },
    RuleSeed { key: "archive", label: "压缩文件", cat: "archive", recommended: false, exts: &["zip", "7z", "rar", "tar", "gz"] },
];

#[derive(Clone, Debug, PartialEq)]
pub struct DupeFile {
    pub item_id: i64,
    pub name: String,
    pub path: String,
    pub size: i64,
    pub online: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DupeGroup {
    pub hash: String,
    pub size: i64,
    pub files: Vec<DupeFile>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TaskSnapshot {
    pub active: bool,
    pub paused: bool,
    pub kind: String,
    pub name: String,
    pub progress: f32,
    pub scanned: usize,
    pub found: usize,
    pub current: String,
}

impl Default for TaskSnapshot {
    fn default() -> Self {
        Self {
            active: false,
            paused: false,
            kind: String::new(),
            name: String::new(),
            progress: 0.0,
            scanned: 0,
            found: 0,
            current: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TaskRecord {
    pub title: String,
    pub detail: String,
    pub time: String,
    pub ok: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageView {
    Overview,
    All,
    Category(String),
    Recent,
    Favorites,
    Collections,
    Duplicates,
    Source(i64),
    CollectionDetail(i64),
    Settings,
}

impl fmt::Display for PageView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PageView::Overview => write!(f, "overview"),
            PageView::All => write!(f, "all"),
            PageView::Category(c) => write!(f, "category:{c}"),
            PageView::Recent => write!(f, "recent"),
            PageView::Favorites => write!(f, "favorites"),
            PageView::Collections => write!(f, "collections"),
            PageView::Duplicates => write!(f, "duplicates"),
            PageView::Source(id) => write!(f, "source:{id}"),
            PageView::CollectionDetail(id) => write!(f, "collection:{id}"),
            PageView::Settings => write!(f, "settings"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTab {
    Directories,
    Types,
    General,
    Performance,
    Privacy,
}

impl SettingsTab {
    pub const ALL: [SettingsTab; 5] = [
        SettingsTab::Directories,
        SettingsTab::Types,
        SettingsTab::General,
        SettingsTab::Performance,
        SettingsTab::Privacy,
    ];
    pub fn label(self) -> &'static str {
        match self {
            SettingsTab::Directories => "媒体目录",
            SettingsTab::Types => "文件类型与规则",
            SettingsTab::General => "通用与外观",
            SettingsTab::Performance => "性能与缓存",
            SettingsTab::Privacy => "数据与隐私",
        }
    }
    pub fn glyph(self) -> &'static str {
        match self {
            SettingsTab::Directories => "▰",
            SettingsTab::Types => "≡",
            SettingsTab::General => "◐",
            SettingsTab::Performance => "⚡",
            SettingsTab::Privacy => "✓",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortKey {
    DateAdded,
    Modified,
    Name,
    Size,
    Rating,
}

impl SortKey {
    pub fn label(self) -> &'static str {
        match self {
            SortKey::DateAdded => "按添加时间",
            SortKey::Modified => "按修改时间",
            SortKey::Name => "按文件名",
            SortKey::Size => "按文件大小",
            SortKey::Rating => "按评分",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            SortKey::DateAdded => "添加时间",
            SortKey::Modified => "文件修改时间",
            SortKey::Name => "文件名",
            SortKey::Size => "文件大小",
            SortKey::Rating => "个人评分",
        }
    }

    /// 各排序字段的自然默认方向：文件名默认 A→Z 正序，其余默认最新/最大优先。
    pub fn default_asc(self) -> bool {
        matches!(self, SortKey::Name)
    }

    pub fn code(self) -> &'static str {
        match self {
            SortKey::DateAdded => "date_added",
            SortKey::Modified => "modified",
            SortKey::Name => "name",
            SortKey::Size => "size",
            SortKey::Rating => "rating",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "date_added" | "dateadded" | "added_at" => Some(SortKey::DateAdded),
            "modified" | "mtime" | "modified_at" => Some(SortKey::Modified),
            "name" | "file_name" => Some(SortKey::Name),
            "size" => Some(SortKey::Size),
            "rating" => Some(SortKey::Rating),
            _ => None,
        }
    }
}

/// 排序字段 + 正序/倒序方向；持久化编码如 `"name:asc"`、`"modified:desc"`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SortSpec {
    pub key: SortKey,
    pub asc: bool,
}

impl SortSpec {
    pub fn new(key: SortKey) -> Self {
        Self { key, asc: key.default_asc() }
    }

    pub fn label(self) -> String {
        format!("{} {}", self.key.label(), if self.asc { "↑" } else { "↓" })
    }

    pub fn code(self) -> String {
        format!("{}:{}", self.key.code(), if self.asc { "asc" } else { "desc" })
    }

    /// 同时兼容旧版只存 `"name"` / `"size"` 等字段名的设置值。
    pub fn from_code(s: &str) -> Option<Self> {
        let mut parts = s.trim().split(':');
        let key = SortKey::from_code(parts.next()?)?;
        let asc = match parts.next().map(|p| p.trim().to_ascii_lowercase()) {
            Some(d) if d == "asc" || d == "true" || d == "1" => true,
            Some(d) if d == "desc" || d == "false" || d == "0" => false,
            _ => key.default_asc(),
        };
        Some(Self { key, asc })
    }
}

impl From<SortKey> for SortSpec {
    fn from(key: SortKey) -> Self {
        Self::new(key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutMode {
    Grid,
    List,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ModalKind {
    AddDir,
    NewCollection,
    BatchTag,
    RemoveSource(i64, String),
    EditExclusions(i64, String),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct FilterState {
    pub format: String,
    pub source_id: Option<i64>,
    pub min_rating: i32,
    pub color: String,
    pub fav_only: bool,
}

impl FilterState {
    pub fn active_count(&self) -> usize {
        (if self.format != "all" && !self.format.is_empty() { 1 } else { 0 })
            + (if self.source_id.is_some() { 1 } else { 0 })
            + (if self.min_rating > 0 { 1 } else { 0 })
            + (if !self.color.is_empty() { 1 } else { 0 })
            + (if self.fav_only { 1 } else { 0 })
    }
}

/// 支持 type:image / ext:raw / tag:冰岛 / fav:true 与普通中英文关键词搜索。
pub fn matches_query(item: &MediaItem, q: &str) -> bool {
    let query = q.trim();
    if query.is_empty() {
        return true;
    }
    for tok in query.split_whitespace() {
        let lower = tok.to_lowercase();
        if let Some((k, v)) = lower.split_once(':') {
            let v = v.trim_matches('"');
            let ok = match k {
                "type" => match v {
                    "image" | "图片" => item.category == "image",
                    "audio" | "音频" => item.category == "audio",
                    "video" | "视频" => item.category == "video",
                    other => item.category == other,
                },
                "ext" => {
                    let e = v.trim_start_matches('.').to_uppercase();
                    if e == "RAW" {
                        matches!(item.ext.as_str(), "RAF" | "DNG" | "CR2" | "CR3" | "NEF" | "ARW" | "ORF" | "RW2")
                    } else {
                        item.ext == e
                    }
                }
                "tag" => item.tags.iter().any(|t| t.to_lowercase().contains(v)),
                "fav" => (v == "true" || v == "1") == item.favorite,
                "rating" => {
                    let num: i32 = v.parse().unwrap_or(0);
                    item.rating >= num
                }
                _ => haystack(item).contains(&lower),
            };
            if !ok {
                return false;
            }
        } else if !haystack(item).contains(&lower) {
            return false;
        }
    }
    true
}

fn haystack(item: &MediaItem) -> String {
    format!(
        "{} {} {} {} {}",
        item.file_name.to_lowercase(),
        item.name.to_lowercase(),
        item.ext.to_lowercase(),
        item.path.to_lowercase(),
        item.tags.join(" ").to_lowercase()
    )
}
