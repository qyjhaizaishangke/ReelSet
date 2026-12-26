use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

pub const MAX_PREVIEW_BYTES: usize = 8 * 1024 * 1024; // 8 MB 读取上限，避免超大文件卡死界面
const MAX_DOCX_XML_BYTES: usize = 48 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub enum TextBlock {
    Heading(u8, String),
    Paragraph(String),
    ListItem(String, String),
    Quote(String),
    Code(String),
    Rule,
    Spacer,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InlineSpan {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub link: bool,
}

impl InlineSpan {
    fn plain(text: impl Into<String>) -> Self {
        Self { text: text.into(), bold: false, italic: false, code: false, link: false }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextPreviewData {
    pub blocks: Vec<TextBlock>,
    pub raw_text: String,
    pub is_markdown: bool,
    pub encoding_label: String,
    pub total_chars: usize,
    pub total_lines: usize,
    pub byte_truncated: bool,
    pub legacy_doc: bool,
    pub error: Option<String>,
}

pub fn load_text_preview(path: &str, ext_upper: &str) -> TextPreviewData {
    let ext = ext_upper.to_ascii_lowercase();
    let mut data = TextPreviewData {
        blocks: Vec::new(),
        raw_text: String::new(),
        is_markdown: ext == "md" || ext == "markdown",
        encoding_label: String::new(),
        total_chars: 0,
        total_lines: 0,
        byte_truncated: false,
        legacy_doc: ext == "doc",
        error: None,
    };

    let read_result = if ext == "docx" {
        match extract_docx_text(Path::new(path)) {
            Ok((text, truncated)) => {
                data.encoding_label = "Word XML".to_owned();
                data.byte_truncated = truncated;
                Ok(text)
            }
            Err(e) => Err(format!("无法解析 .docx 文档内容（{e}），可点击右上角「默认应用打开」查看完整排版。")),
        }
    } else {
        match read_head_bytes(Path::new(path), MAX_PREVIEW_BYTES) {
            Ok((bytes, size)) => {
                if ext == "doc" {
                    if bytes.starts_with(b"PK") {
                        match extract_docx_text(Path::new(path)) {
                            Ok((text, truncated)) => {
                                data.encoding_label = "Word XML".to_owned();
                                data.byte_truncated = truncated;
                                Ok(text)
                            }
                            Err(e) => Err(format!("无法解析 Word 文档：{e}")),
                        }
                    } else {
                        let text = extract_legacy_doc_text(&bytes);
                        data.encoding_label = "DOC 二进制".to_owned();
                        data.byte_truncated = size as usize > MAX_PREVIEW_BYTES;
                        if text.trim().is_empty() {
                            Err("该 .doc 为旧版二进制复合文档，未提取到可读正文（可能含图片/加密或特殊编码）。请点击右上角「默认应用打开」使用 Word/WPS 查看。".to_owned())
                        } else {
                            Ok(text)
                        }
                    }
                } else {
                    let (text, label, truncated) = decode_text_bytes(&bytes);
                    data.encoding_label = label;
                    data.byte_truncated = truncated || size as usize > MAX_PREVIEW_BYTES;
                    Ok(text)
                }
            }
            Err(e) => Err(format!("读取文件失败：{e}")),
        }
    };

    match read_result {
        Ok(text) => {
            if data.encoding_label == "Word XML" {
                // extract_docx_text 用私有 \u{1}H{级别}\u{1} 前缀标记标题段落，在此还原为结构化 blocks 与干净纯文本
                let (blocks, clean_text) = parse_docx_blocks_from_text(&text);
                data.blocks = blocks;
                data.total_chars = clean_text.chars().count();
                data.total_lines = clean_text.lines().count();
                data.raw_text = clean_text;
            } else {
                data.blocks = if data.is_markdown { parse_markdown(&text) } else { plain_text_blocks(&text) };
                data.total_chars = text.chars().count();
                data.total_lines = text.lines().count();
                data.raw_text = text;
            }
        }
        Err(msg) => {
            data.error = Some(msg);
        }
    }
    data
}

// 为 docx 段落保留标题层级：使用私有标记行编码后再解码为 TextBlock，同时得到干净的纯文本 raw_text
fn parse_docx_blocks_from_text(encoded: &str) -> (Vec<TextBlock>, String) {
    let mut blocks = Vec::new();
    let mut raw_lines = Vec::new();
    for line in encoded.split('\n') {
        if let Some(rest) = line.strip_prefix("\u{1}H") {
            let level = rest.get(..1).and_then(|d| d.parse::<u8>().ok()).unwrap_or(1).clamp(1, 4);
            let title = rest.get(1..).unwrap_or("").trim_start_matches('\u{1}').to_owned();
            if !title.trim().is_empty() {
                blocks.push(TextBlock::Heading(level, title.clone()));
                raw_lines.push(title);
            }
        } else {
            let clean = line.trim_end_matches('\r');
            if clean.trim().is_empty() {
                if !matches!(blocks.last(), Some(TextBlock::Spacer) | None) {
                    blocks.push(TextBlock::Spacer);
                }
            } else {
                blocks.push(TextBlock::Paragraph(clean.to_owned()));
            }
            raw_lines.push(clean.to_owned());
        }
    }
    while matches!(blocks.last(), Some(TextBlock::Spacer)) {
        blocks.pop();
    }
    (blocks, raw_lines.join("\n"))
}

pub fn plain_text_blocks(text: &str) -> Vec<TextBlock> {
    let mut blocks = Vec::new();
    for line in text.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
        let clean = line.trim_end();
        if clean.trim().is_empty() {
            if !matches!(blocks.last(), Some(TextBlock::Spacer) | None) {
                blocks.push(TextBlock::Spacer);
            }
        } else {
            blocks.push(TextBlock::Paragraph(clean.to_owned()));
        }
    }
    while matches!(blocks.last(), Some(TextBlock::Spacer)) {
        blocks.pop();
    }
    blocks
}

fn read_head_bytes(path: &Path, max_bytes: usize) -> std::io::Result<(Vec<u8>, u64)> {
    let f = File::open(path)?;
    let size = f.metadata()?.len();
    let mut buf = Vec::new();
    f.take(max_bytes as u64).read_to_end(&mut buf)?;
    Ok((buf, size))
}

/// 返回 (文本, 编码标签, 是否因字节上限截断)
pub fn decode_text_bytes(bytes: &[u8]) -> (String, String, bool) {
    let truncated = bytes.len() >= MAX_PREVIEW_BYTES;
    let slice = if truncated { &bytes[..MAX_PREVIEW_BYTES] } else { bytes };
    if slice.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) {
        let units: Vec<u32> = slice[4..].chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let s: String = units.into_iter().filter_map(char::from_u32).collect();
        return (s, "UTF-32 LE".into(), truncated);
    }
    if slice.starts_with(&[0xFF, 0xFE]) {
        let u16s: Vec<u16> = slice[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return (String::from_utf16_lossy(&u16s), "UTF-16 LE".into(), truncated);
    }
    if slice.starts_with(&[0xFE, 0xFF]) {
        let u16s: Vec<u16> = slice[2..].chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        return (String::from_utf16_lossy(&u16s), "UTF-16 BE".into(), truncated);
    }

    // 无 BOM 的 UTF-16 启发式：大量奇数字节为 0x00
    let probe_len = slice.len().min(4096);
    if probe_len > 32 {
        let odd_zeros = slice[..probe_len].iter().skip(1).step_by(2).filter(|&&b| b == 0).count();
        if odd_zeros * 4 > probe_len / 2 {
            let u16s: Vec<u16> = slice.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            return (String::from_utf16_lossy(&u16s), "UTF-16 LE".into(), truncated);
        }
    }

    let body = slice.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(slice);
    match std::str::from_utf8(body) {
        Ok(s) => {
            let label = if s.trim().is_ascii() { "UTF-8 (ASCII)" } else { "UTF-8" };
            (s.to_owned(), label.into(), truncated)
        }
        Err(e) => {
            if e.error_len().is_none() {
                // 仅在末尾遇到被截断的不完整 UTF-8 序列，前面仍是合法 UTF-8
                (String::from_utf8_lossy(&body[..e.valid_up_to()]).into_owned(), "UTF-8".into(), truncated)
            } else {
                let (cow, _, _) = encoding_rs::GBK.decode(body);
                (cow.into_owned(), "GBK".into(), truncated)
            }
        }
    }
}

// ---------------- Markdown 解析 ----------------

pub fn parse_markdown(raw: &str) -> Vec<TextBlock> {
    let mut blocks: Vec<TextBlock> = Vec::new();
    let mut para = String::new();
    let mut code_buf: Option<String> = None;
    let mut fence = "```";

    let flush_para = |blocks: &mut Vec<TextBlock>, para: &mut String| {
        if !para.trim().is_empty() {
            blocks.push(TextBlock::Paragraph(para.trim().to_owned()));
        }
        para.clear();
    };

    for line in raw.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
        let trimmed = line.trim();
        if let Some(buf) = code_buf.as_mut() {
            if trimmed.starts_with(fence) {
                let content = buf.trim_end_matches('\n').to_owned();
                blocks.push(TextBlock::Code(content));
                code_buf = None;
            } else {
                buf.push_str(line);
                buf.push('\n');
            }
            continue;
        }
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            flush_para(&mut blocks, &mut para);
            fence = if trimmed.starts_with("```") { "```" } else { "~~~" };
            code_buf = Some(String::new());
            continue;
        }
        if trimmed.is_empty() {
            flush_para(&mut blocks, &mut para);
            if !matches!(blocks.last(), Some(TextBlock::Spacer) | None) {
                blocks.push(TextBlock::Spacer);
            }
            continue;
        }

        let hashes = trimmed.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&hashes) {
            let after = &trimmed[hashes..];
            if after.is_empty() || after.starts_with(' ') || after.starts_with('\t') {
                flush_para(&mut blocks, &mut para);
                let title = after.trim().trim_end_matches('#').trim();
                blocks.push(TextBlock::Heading(hashes.min(4) as u8, clean_heading_inline(title)));
                continue;
            }
        }

        if is_horizontal_rule(trimmed) {
            flush_para(&mut blocks, &mut para);
            if !matches!(blocks.last(), Some(TextBlock::Rule)) {
                blocks.push(TextBlock::Rule);
            }
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix('>') {
            flush_para(&mut blocks, &mut para);
            blocks.push(TextBlock::Quote(rest.trim_start().to_owned()));
            continue;
        }

        if let Some((marker, text)) = parse_list_item(trimmed) {
            flush_para(&mut blocks, &mut para);
            blocks.push(TextBlock::ListItem(marker, text));
            continue;
        }

        // Markdown 表格：跳过分隔行 |---|---|，每个表格行独立成段避免粘连
        if is_table_separator(trimmed) {
            flush_para(&mut blocks, &mut para);
            continue;
        }
        if trimmed.starts_with('|') {
            flush_para(&mut blocks, &mut para);
            blocks.push(TextBlock::Paragraph(trimmed.to_owned()));
            continue;
        }

        if !para.is_empty() {
            para.push(' ');
        }
        para.push_str(trimmed);
    }
    if let Some(buf) = code_buf {
        blocks.push(TextBlock::Code(buf.trim_end_matches('\n').to_owned()));
    }
    flush_para(&mut blocks, &mut para);
    while matches!(blocks.last(), Some(TextBlock::Spacer)) {
        blocks.pop();
    }
    blocks
}

fn clean_heading_inline(s: &str) -> String {
    s.replace("**", "").replace('`', "")
}

fn is_table_separator(trimmed: &str) -> bool {
    trimmed.contains('-') && trimmed.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ' | '\t'))
}

fn is_horizontal_rule(trimmed: &str) -> bool {
    let chars: Vec<char> = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    chars.len() >= 3
        && (chars.iter().all(|&c| c == '-') || chars.iter().all(|&c| c == '*') || chars.iter().all(|&c| c == '_'))
}

fn parse_list_item(trimmed: &str) -> Option<(String, String)> {
    for prefix in ["- ", "* ", "+ "] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            let rest = rest.trim_start();
            if let Some(t) = rest.strip_prefix("[ ] ") {
                return Some(("☐".into(), t.to_owned()));
            }
            if let Some(t) = rest.strip_prefix("[x] ").or_else(|| rest.strip_prefix("[X] ")) {
                return Some(("☑".into(), t.to_owned()));
            }
            return Some(("•".into(), rest.to_owned()));
        }
    }
    let digits = trimmed.chars().take_while(|c| c.is_ascii_digit()).count();
    if (1..=9).contains(&digits) && trimmed[digits..].starts_with(". ") {
        return Some((format!("{}.", &trimmed[..digits]), trimmed[digits + 2..].trim_start().to_owned()));
    }
    None
}

/// 解析 **粗体**、*斜体*、`行内代码`、[链接](url)、![图片](url) 为内联样式片段
pub fn parse_inline(input: &str) -> Vec<InlineSpan> {
    let mut spans: Vec<InlineSpan> = Vec::new();
    let mut plain = String::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    let flush_plain = |spans: &mut Vec<InlineSpan>, plain: &mut String| {
        if !plain.is_empty() {
            if let Some(last) = spans.last_mut() {
                if !last.bold && !last.italic && !last.code && !last.link {
                    last.text.push_str(plain);
                    plain.clear();
                    return;
                }
            }
            spans.push(InlineSpan::plain(std::mem::take(plain)));
        }
    };

    while i < chars.len() {
        match chars[i] {
            '\\' if i + 1 < chars.len() && matches!(chars[i + 1], '*' | '`' | '_' | '[' | '#' | '\\') => {
                plain.push(chars[i + 1]);
                i += 2;
            }
            '`' => {
                if let Some(end) = chars[i + 1..].iter().position(|&c| c == '`') {
                    flush_plain(&mut spans, &mut plain);
                    let content: String = chars[i + 1..i + 1 + end].iter().collect();
                    spans.push(InlineSpan { text: content, code: true, ..InlineSpan::plain("") });
                    i += end + 2;
                } else {
                    plain.push(chars[i]);
                    i += 1;
                }
            }
            '!' if i + 1 < chars.len() && chars[i + 1] == '[' => {
                if let Some((label, consumed)) = parse_md_link(&chars[i + 1..]) {
                    flush_plain(&mut spans, &mut plain);
                    spans.push(InlineSpan { text: format!("[图片: {label}]"), italic: true, ..InlineSpan::plain("") });
                    i += consumed + 1;
                } else {
                    plain.push(chars[i]);
                    i += 1;
                }
            }
            '[' => {
                if let Some((label, consumed)) = parse_md_link(&chars[i..]) {
                    flush_plain(&mut spans, &mut plain);
                    spans.push(InlineSpan { text: label, link: true, ..InlineSpan::plain("") });
                    i += consumed;
                } else {
                    plain.push(chars[i]);
                    i += 1;
                }
            }
            '*' if i + 1 < chars.len() && chars[i + 1] == '*' => {
                if let Some(end) = find_double_star(&chars[i + 2..]) {
                    flush_plain(&mut spans, &mut plain);
                    let content: String = chars[i + 2..i + 2 + end].iter().collect();
                    spans.push(InlineSpan { text: content, bold: true, ..InlineSpan::plain("") });
                    i += end + 4;
                } else {
                    plain.push_str("**");
                    i += 2;
                }
            }
            '*' => {
                if let Some(end) = chars[i + 1..].iter().position(|&c| c == '*') {
                    if end > 0 {
                        flush_plain(&mut spans, &mut plain);
                        let content: String = chars[i + 1..i + 1 + end].iter().collect();
                        spans.push(InlineSpan { text: content, italic: true, ..InlineSpan::plain("") });
                        i += end + 2;
                        continue;
                    }
                }
                plain.push('*');
                i += 1;
            }
            _ => {
                plain.push(chars[i]);
                i += 1;
            }
        }
    }
    flush_plain(&mut spans, &mut plain);
    spans
}

fn find_double_star(chars: &[char]) -> Option<usize> {
    chars.windows(2).position(|w| w[0] == '*' && w[1] == '*')
}

/// 输入以 '[' 开头，返回 (label, 消耗字符数)
fn parse_md_link(chars: &[char]) -> Option<(String, usize)> {
    let close_bracket = chars.iter().position(|&c| c == ']')?;
    if close_bracket + 1 >= chars.len() || chars[close_bracket + 1] != '(' {
        return None;
    }
    let close_paren = chars[close_bracket + 2..].iter().position(|&c| c == ')')?;
    let label: String = chars[1..close_bracket].iter().collect();
    let consumed = close_bracket + 2 + close_paren + 1;
    Some((label, consumed))
}

// ---------------- Word .docx 提取 ----------------

fn rd_u16(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

fn rd_u32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

fn extract_docx_text(path: &Path) -> Result<(String, bool), String> {
    let xml_bytes = read_zip_entry(path, "word/document.xml", MAX_DOCX_XML_BYTES)?;
    let xml = String::from_utf8_lossy(&xml_bytes);
    Ok(parse_docx_xml_to_paragraphs(&xml))
}

fn read_zip_entry(path: &Path, target: &str, max_uncomp: usize) -> Result<Vec<u8>, String> {
    let mut f = File::open(path).map_err(|e| format!("打开文件失败: {e}"))?;
    let len = f.metadata().map_err(|e| e.to_string())?.len();
    if len < 22 {
        return Err("文件太小，不是有效的 .docx 包".into());
    }
    let tail_len = len.min(66 * 1024);
    f.seek(SeekFrom::End(-(tail_len as i64))).map_err(|e| e.to_string())?;
    let mut tail = vec![0u8; tail_len as usize];
    f.read_exact(&mut tail).map_err(|e| e.to_string())?;

    // 从尾部向前定位 EOCD (PK\x05\x06)
    let mut eocd_pos = None;
    let mut i = tail.len() - 22;
    loop {
        if tail[i] == 0x50 && tail[i + 1] == 0x4b && tail[i + 2] == 0x05 && tail[i + 3] == 0x06 {
            eocd_pos = Some(i);
            break;
        }
        if i == 0 {
            break;
        }
        i -= 1;
    }
    let eocd = eocd_pos.ok_or_else(|| "未找到 ZIP 中央目录结尾记录".to_owned())?;
    let cd_size = rd_u32(&tail, eocd + 12) as u64;
    let cd_offset = rd_u32(&tail, eocd + 16) as u64;
    if cd_size > 32 * 1024 * 1024 || cd_offset + cd_size > len {
        return Err("ZIP 目录偏移异常".into());
    }

    f.seek(SeekFrom::Start(cd_offset)).map_err(|e| e.to_string())?;
    let mut cd = vec![0u8; cd_size as usize];
    f.read_exact(&mut cd).map_err(|e| e.to_string())?;

    let mut idx = 0usize;
    while idx + 46 <= cd.len() {
        if rd_u32(&cd, idx) != 0x02014b50 {
            break;
        }
        let method = rd_u16(&cd, idx + 10);
        let comp_size = rd_u32(&cd, idx + 20) as u64;
        let uncomp_size = rd_u32(&cd, idx + 24) as u64;
        let name_len = rd_u16(&cd, idx + 28) as usize;
        let extra_len = rd_u16(&cd, idx + 30) as usize;
        let comment_len = rd_u16(&cd, idx + 32) as usize;
        let lho = rd_u32(&cd, idx + 42) as u64;

        if idx + 46 + name_len > cd.len() {
            return Err("ZIP 目录项不完整".into());
        }
        let name_bytes = &cd[idx + 46..idx + 46 + name_len];
        if name_bytes == target.as_bytes() {
            if uncomp_size as usize > max_uncomp || comp_size > 128 * 1024 * 1024 {
                return Err("文档正文超出预览大小上限".into());
            }
            f.seek(SeekFrom::Start(lho)).map_err(|e| e.to_string())?;
            let mut lh = [0u8; 30];
            f.read_exact(&mut lh).map_err(|e| e.to_string())?;
            if rd_u32(&lh, 0) != 0x04034b50 {
                return Err("ZIP 本地文件头签名无效".into());
            }
            let l_name = rd_u16(&lh, 26) as u64;
            let l_extra = rd_u16(&lh, 28) as u64;
            let data_off = lho + 30 + l_name + l_extra;
            if data_off + comp_size > len {
                return Err("ZIP 数据区越界".into());
            }
            f.seek(SeekFrom::Start(data_off)).map_err(|e| e.to_string())?;
            let mut comp = vec![0u8; comp_size as usize];
            f.read_exact(&mut comp).map_err(|e| e.to_string())?;
            return match method {
                0 => Ok(comp),
                8 => {
                    let mut out = Vec::with_capacity(uncomp_size as usize);
                    flate2::read::DeflateDecoder::new(&comp[..])
                        .take(max_uncomp as u64 + 1)
                        .read_to_end(&mut out)
                        .map_err(|e| format!("Deflate 解压失败: {e}"))?;
                    if out.len() > max_uncomp {
                        return Err("解压后正文超出大小上限".into());
                    }
                    Ok(out)
                }
                other => Err(format!("不支持的 ZIP 压缩算法 ({other})")),
            };
        }
        idx += 46 + name_len + extra_len + comment_len;
    }
    Err("压缩包中未找到 word/document.xml".into())
}

fn parse_docx_xml_to_paragraphs(xml: &str) -> (String, bool) {
    let bytes = xml.as_bytes();
    let mut out = String::new();
    let mut pos = 0usize;
    let mut truncated = false;

    while pos < bytes.len() {
        let Some(rel) = xml[pos..].find("<w:p") else { break };
        let start = pos + rel;
        let after_tag_name = start + 4;
        let Some(&next_b) = bytes.get(after_tag_name) else { break };
        // 排除 <w:pPr>、<w:pStyle> 等同前缀标签
        if !(next_b == b'>' || next_b == b'/' || next_b.is_ascii_whitespace()) {
            pos = after_tag_name;
            continue;
        }
        let Some(gt_rel) = xml[start..].find('>') else { break };
        let open_end = start + gt_rel;
        if bytes[open_end - 1] == b'/' {
            pos = open_end + 1;
            continue;
        }
        let Some(close_rel) = xml[open_end + 1..].find("</w:p>") else { break };
        let close_start = open_end + 1 + close_rel;
        let inner = &xml[open_end + 1..close_start];
        pos = close_start + 6;

        let (text, heading_level) = extract_paragraph_runs(inner);
        let text = text.trim();
        if text.is_empty() {
            if !out.ends_with("\n\n") && !out.is_empty() {
                out.push('\n');
            }
            continue;
        }
        if let Some(lv) = heading_level {
            out.push_str(&format!("\u{1}H{lv}\u{1}{text}\n"));
        } else {
            out.push_str(text);
            out.push('\n');
        }
        if out.len() > MAX_PREVIEW_BYTES {
            truncated = true;
            break;
        }
    }
    (out, truncated)
}

fn extract_paragraph_runs(inner: &str) -> (String, Option<u8>) {
    let heading_level = detect_heading_level(inner);
    let bytes = inner.as_bytes();
    let mut text = String::new();
    let mut j = 0usize;

    while j < bytes.len() {
        if bytes[j] != b'<' {
            let next = inner[j..].find('<').map(|r| j + r).unwrap_or(inner.len());
            j = next;
            continue;
        }
        let rest = &inner[j..];
        let is_wt = rest.starts_with("<w:t") && rest.as_bytes().get(4).map(|b| *b == b'>' || b.is_ascii_whitespace()).unwrap_or(false);
        if is_wt {
            if let Some(gt) = rest.find('>') {
                if let Some(close) = rest[gt + 1..].find("</w:t>") {
                    text.push_str(&unescape_xml(&rest[gt + 1..gt + 1 + close]));
                    j += gt + 1 + close + 6;
                    continue;
                }
            }
        } else if (rest.starts_with("<w:tab") && rest.as_bytes().get(6).map(|b| *b == b'/' || *b == b'>' || b.is_ascii_whitespace()).unwrap_or(false))
            || (rest.starts_with("<w:br") && rest.as_bytes().get(5).map(|b| *b == b'/' || *b == b'>' || b.is_ascii_whitespace()).unwrap_or(false))
            || rest.starts_with("<w:cr") && rest.as_bytes().get(5).map(|b| *b == b'/' || *b == b'>' || b.is_ascii_whitespace()).unwrap_or(false)
        {
            if rest.starts_with("<w:tab") {
                text.push_str("    ");
            } else {
                text.push('\n');
            }
            j += rest.find('>').map(|g| g + 1).unwrap_or(rest.len());
            continue;
        }
        j += rest.find('>').map(|g| g + 1).unwrap_or(rest.len());
    }
    (text, heading_level)
}

fn detect_heading_level(inner: &str) -> Option<u8> {
    if let Some(p) = inner.find("<w:outlineLvl") {
        let tag_end = inner[p..].find('>').map(|g| p + g).unwrap_or(inner.len());
        if let Some(val) = xml_attr_value(&inner[p..tag_end], "w:val") {
            if let Ok(n) = val.parse::<u8>() {
                if n < 9 {
                    return Some((n + 1).min(4));
                }
            }
        }
    }
    if let Some(p) = inner.find("<w:pStyle") {
        let tag_end = inner[p..].find('>').map(|g| p + g).unwrap_or(inner.len());
        if let Some(val) = xml_attr_value(&inner[p..tag_end], "w:val") {
            let low = val.to_ascii_lowercase();
            if let Some(num_part) = low.strip_prefix("heading") {
                let digits: String = num_part.trim().chars().take_while(|c| c.is_ascii_digit()).collect();
                let n: u8 = digits.parse().unwrap_or(1);
                return Some(n.clamp(1, 4));
            }
            if let Some(num_part) = val.strip_prefix("标题") {
                let digits: String = num_part.trim().chars().take_while(|c| c.is_ascii_digit()).collect();
                if !digits.is_empty() {
                    return digits.parse::<u8>().ok().map(|n| n.clamp(1, 4));
                }
            }
        }
    }
    None
}

fn xml_attr_value(tag: &str, name: &str) -> Option<String> {
    let p = tag.find(name)?;
    let after = tag[p + name.len()..].trim_start();
    let rest = after.strip_prefix('=')?.trim_start();
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let body = &rest[1..];
    let end = body.find(quote)?;
    Some(body[..end].to_owned())
}

pub fn unescape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(p) = rest.find('&') {
        out.push_str(&rest[..p]);
        let after = &rest[p + 1..];
        let Some(end) = after.find(';') else {
            out.push('&');
            rest = after;
            continue;
        };
        let entity = &after[..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                u32::from_str_radix(&entity[2..], 16).ok().and_then(char::from_u32)
            }
            _ if entity.starts_with('#') => {
                entity[1..].parse::<u32>().ok().and_then(char::from_u32)
            }
            _ => None,
        };
        match decoded {
            Some(c) => {
                out.push(c);
                rest = &after[end + 1..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

// ---------------- 旧版 .doc 粗略文本提取 ----------------

fn extract_legacy_doc_text(bytes: &[u8]) -> String {
    let mut u16_runs: Vec<(usize, usize, String)> = Vec::new();
    // UTF-16LE 可打印文本段（中文 + 常用字符 + ASCII）
    let mut cur = String::new();
    let mut start = 0usize;
    let mut k = 0usize;
    while k + 1 < bytes.len() {
        let u = u16::from_le_bytes([bytes[k], bytes[k + 1]]);
        let ch = char::from_u32(u as u32);
        let good = ch.map(|c| {
            let is_cjk = ('\u{4e00}'..='\u{9fff}').contains(&c) || ('\u{3000}'..='\u{303f}').contains(&c) || ('\u{ff00}'..='\u{ffef}').contains(&c);
            is_cjk || ((c.is_ascii_graphic() || c == ' ' || c == '\n') && (c.is_ascii_alphanumeric() || " .,;:!?()-_/'\"()[]".contains(c)))
        }).unwrap_or(false);
        if good {
            if cur.is_empty() {
                start = k;
            }
            if let Some(c) = ch {
                cur.push(c);
            }
        } else {
            if cur.chars().count() >= 8 && cur.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)) {
                u16_runs.push((start, k, std::mem::take(&mut cur)));
            } else {
                cur.clear();
            }
        }
        k += 2;
    }
    if cur.chars().count() >= 8 && cur.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)) {
        u16_runs.push((start, bytes.len(), cur));
    }

    // ASCII 文本段（>= 12 字符且含空格，减少格式表碎片）
    let mut ascii_runs: Vec<(usize, usize, String)> = Vec::new();
    let mut ascii_cur = String::new();
    let mut a_start = 0usize;
    for (idx, &b) in bytes.iter().enumerate().chain(std::iter::once((bytes.len(), &0u8))) {
        if b.is_ascii_graphic() || b == b' ' {
            if ascii_cur.is_empty() {
                a_start = idx;
            }
            ascii_cur.push(b as char);
        } else {
            let trimmed = ascii_cur.trim();
            if trimmed.len() >= 12 && trimmed.contains(' ') && trimmed.split_whitespace().count() >= 3 {
                ascii_runs.push((a_start, idx, trimmed.to_owned()));
            }
            ascii_cur.clear();
        }
    }

    // 连续 ASCII 字母被两两误读为 UTF-16LE 时也会落在 CJK 码区，凡与长 ASCII 文本区段重叠的一律视为误读剔除
    let runs: Vec<String> = u16_runs
        .into_iter()
        .filter(|(us, ue, _)| {
            !ascii_runs.iter().any(|(as_, ae, _)| {
                let overlap = (*ue).min(*ae) as isize - (*us).max(*as_) as isize;
                overlap > 0 && overlap * 2 > (*ue - *us) as isize
            })
        })
        .map(|(_, _, s)| s)
        .collect();
    let mut runs = runs;
    for (_, _, s) in ascii_runs {
        runs.push(s);
    }

    // 去重保序
    let mut unique = Vec::new();
    for r in runs {
        if !unique.contains(&r) {
            unique.push(r);
        }
        if unique.len() >= 400 {
            break;
        }
    }
    unique.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn build_test_zip(file_name: &str, content: &[u8], deflate: bool) -> Vec<u8> {
        let (method, stored) = if deflate {
            let mut enc = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
            enc.write_all(content).unwrap();
            (8u16, enc.finish().unwrap())
        } else {
            (0u16, content.to_vec())
        };
        let name = file_name.as_bytes();
        let mut zip = Vec::new();
        let lho = 0u32;
        zip.extend_from_slice(&0x04034b50u32.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&method.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(&(stored.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(content.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(name);
        zip.extend_from_slice(&stored);

        let cd_offset = zip.len() as u32;
        zip.extend_from_slice(&0x02014b50u32.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&method.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(&(stored.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(content.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(&lho.to_le_bytes());
        zip.extend_from_slice(name);
        let cd_size = zip.len() as u32 - cd_offset;

        zip.extend_from_slice(&0x06054b50u32.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&cd_size.to_le_bytes());
        zip.extend_from_slice(&cd_offset.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip
    }

    #[test]
    fn decodes_utf8_utf16_and_gbk() {
        let (s, label, _) = decode_text_bytes(b"\xEF\xBB\xBFhello \xe4\xb8\xad\xe6\x96\x87");
        assert_eq!(s, "hello 中文");
        assert_eq!(label, "UTF-8");

        let u16_text: Vec<u8> = std::iter::once(0xFEFFu16).chain("映集 Word 预览".encode_utf16()).flat_map(|u| u.to_le_bytes()).collect();
        let (s, label, _) = decode_text_bytes(&u16_text);
        assert_eq!(s, "映集 Word 预览");
        assert_eq!(label, "UTF-16 LE");

        let (gbk_bytes, _, _) = encoding_rs::GBK.encode("你好，冰岛风光笔记");
        let (s, label, _) = decode_text_bytes(&gbk_bytes);
        assert_eq!(s, "你好，冰岛风光笔记");
        assert_eq!(label, "GBK");
    }

    #[test]
    fn markdown_blocks_and_inline_spans() {
        let md = "# 冰岛行记\n\n这是 **粗体**、*斜体*、`let x` 与 [官网](https://example.com)。\n继续同一行段落。\n\n- [x] 整理 RAW\n- 备份照片\n1. 导出 JPEG\n> 风光拍摄手册\n---\n```rust\nfn main() {}\n```";
        let blocks = parse_markdown(md);
        assert_eq!(blocks[0], TextBlock::Heading(1, "冰岛行记".into()));
        assert_eq!(blocks[1], TextBlock::Spacer);
        assert_eq!(blocks[2], TextBlock::Paragraph("这是 **粗体**、*斜体*、`let x` 与 [官网](https://example.com)。 继续同一行段落。".into()));
        assert!(blocks.contains(&TextBlock::ListItem("☑".into(), "整理 RAW".into())));
        assert!(blocks.contains(&TextBlock::ListItem("•".into(), "备份照片".into())));
        assert!(blocks.contains(&TextBlock::ListItem("1.".into(), "导出 JPEG".into())));
        assert!(blocks.contains(&TextBlock::Quote("风光拍摄手册".into())));
        assert!(blocks.contains(&TextBlock::Rule));
        assert!(blocks.contains(&TextBlock::Code("fn main() {}".into())));

        let spans = parse_inline("这是 **粗体**、*斜体*、`code` 与 [链接](http://a.b)");
        assert!(spans.iter().any(|s| s.text == "粗体" && s.bold));
        assert!(spans.iter().any(|s| s.text == "斜体" && s.italic));
        assert!(spans.iter().any(|s| s.text == "code" && s.code));
        assert!(spans.iter().any(|s| s.text == "链接" && s.link));

        let table_blocks = parse_markdown("| 场景 | 快门 |\n| --- | --- |\n| 极光 | 5s |");
        assert_eq!(table_blocks, vec![TextBlock::Paragraph("| 场景 | 快门 |".into()), TextBlock::Paragraph("| 极光 | 5s |".into())]);
    }

    #[test]
    fn docx_stored_and_deflated_extracts_headings_and_entities() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>
<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>冰岛摄影手记</w:t></w:r></w:p>
<w:p><w:r><w:t xml:space="preserve">Tom &amp; Jerry &lt;指南&gt;&#33; </w:t><w:t>第二段</w:t><w:br/><w:t>换行后</w:t></w:r></w:p>
<w:p><w:pPr><w:outlineLvl w:val="1"/></w:pPr><w:r><w:t>第二章 行程</w:t></w:r></w:p>
</w:body></w:document>"#;
        let dir = std::env::temp_dir().join(format!("reelset-docx-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, deflate) in [("stored.docx", false), ("deflated.docx", true)] {
            let path = dir.join(name);
            std::fs::write(&path, build_test_zip("word/document.xml", xml.as_bytes(), deflate)).unwrap();
            let data = load_text_preview(path.to_str().unwrap(), "DOCX");
            assert!(data.error.is_none(), "{:?}", data.error);
            assert!(data.blocks.contains(&TextBlock::Heading(1, "冰岛摄影手记".into())));
            assert!(data.blocks.contains(&TextBlock::Heading(2, "第二章 行程".into())));
            assert!(data.blocks.contains(&TextBlock::Paragraph("Tom & Jerry <指南>! 第二段".into())), "actual blocks: {:?}", data.blocks);
            assert!(data.blocks.contains(&TextBlock::Paragraph("换行后".into())));
            assert_eq!(data.encoding_label, "Word XML");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_doc_extracts_readable_runs() {
        let mut bytes = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1".to_vec();
        bytes.extend_from_slice(&[0u8; 128]);
        let utf16: Vec<u8> = "冰岛南岸黑沙滩拍摄笔记与参数记录".encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        bytes.extend_from_slice(&utf16);
        bytes.extend_from_slice(&[0u8; 64]);
        bytes.extend_from_slice(b"This is a sample Word document body text paragraph.");
        let text = extract_legacy_doc_text(&bytes);
        assert!(text.contains("冰岛南岸黑沙滩"), "actual: {text}");
        assert!(text.contains("sample Word document"));
        // ASCII 段不应再派生伪造的 CJK 乱码段落
        assert_eq!(text.split("\n\n").count(), 2, "unexpected extra runs: {text}");
    }
}
