use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, params, params_from_iter};

use crate::model::{
    Collection, FilterState, MediaItem, RULE_SEEDS, RuleConfig, SortKey, SortSpec, SourceDir, PageView,
    matches_query,
};

pub fn default_db_path() -> PathBuf {
    if let Ok(custom) = std::env::var("REELSET_DB_PATH") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
        }
    }
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("ReelSet")
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Library/Application Support/ReelSet")
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join(".local/share")
            })
            .join("reelset")
    };
    base.join("reelset.db")
}

pub fn open_conn(path: &Path) -> rusqlite::Result<Connection> {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let conn = Connection::open(path)?;
    conn.busy_timeout(Duration::from_secs(8))?;
    conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         PRAGMA synchronous=NORMAL;
         PRAGMA foreign_keys=ON;",
    )?;
    Ok(conn)
}

pub struct Db {
    conn: RefCell<Connection>,
    path: PathBuf,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS sources (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    path TEXT NOT NULL UNIQUE,
    enabled INTEGER NOT NULL DEFAULT 1,
    watch INTEGER NOT NULL DEFAULT 1,
    subdirs INTEGER NOT NULL DEFAULT 1,
    online INTEGER NOT NULL DEFAULT 1,
    last_scan TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_id INTEGER NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
    path TEXT NOT NULL UNIQUE,
    file_name TEXT NOT NULL,
    name TEXT NOT NULL,
    ext TEXT NOT NULL,
    category TEXT NOT NULL,
    size INTEGER NOT NULL DEFAULT 0,
    mtime INTEGER NOT NULL DEFAULT 0,
    added_at TEXT NOT NULL DEFAULT (date('now')),
    rating INTEGER NOT NULL DEFAULT 0,
    favorite INTEGER NOT NULL DEFAULT 0,
    color TEXT NOT NULL DEFAULT '',
    offline INTEGER NOT NULL DEFAULT 0,
    last_seen INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_items_category ON items(category);
CREATE INDEX IF NOT EXISTS idx_items_source ON items(source_id);
CREATE INDEX IF NOT EXISTS idx_items_fav ON items(favorite);
CREATE INDEX IF NOT EXISTS idx_items_size ON items(size);
CREATE INDEX IF NOT EXISTS idx_items_mtime ON items(mtime);
CREATE TABLE IF NOT EXISTS tags (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE
);
CREATE TABLE IF NOT EXISTS item_tags (
    item_id INTEGER NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (item_id, tag_id)
);
CREATE TABLE IF NOT EXISTS collections (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS collection_items (
    collection_id INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
    item_id INTEGER NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    PRIMARY KEY (collection_id, item_id)
);
CREATE TABLE IF NOT EXISTS scan_rules (
    key TEXT PRIMARY KEY,
    enabled INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS custom_exts (
    ext TEXT PRIMARY KEY,
    rule_key TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS exclusions (
    pattern TEXT PRIMARY KEY
);
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
";

const TAGS_SELECT: &str = "COALESCE((SELECT group_concat(t.name, char(31)) FROM item_tags it JOIN tags t ON t.id=it.tag_id WHERE it.item_id=i.id ORDER BY t.name), '')";
const ITEM_COLS: &str = "i.id, i.source_id, i.path, i.file_name, i.name, i.ext, i.category, i.size, i.mtime, i.added_at, i.rating, i.favorite, i.color, i.offline";

impl Db {
    pub fn open(path: PathBuf) -> Self {
        let conn = open_conn(&path).expect("打开映集 SQLite 索引库失败");
        conn.execute_batch(SCHEMA).expect("初始化映集数据表失败");
        for seed in RULE_SEEDS {
            conn.execute(
                "INSERT OR IGNORE INTO scan_rules(key, enabled) VALUES (?1, ?2)",
                params![seed.key, seed.recommended as i32],
            )
            .ok();
        }
        for ex in ["node_modules", ".git", ".hg", ".svn", "$RECYCLE.BIN", "System Volume Information", "@eaDir", "Thumbs.db", "*.tmp", "~$*"] {
            conn.execute("INSERT OR IGNORE INTO exclusions(pattern) VALUES (?1)", params![ex]).ok();
        }
        conn.execute("INSERT OR IGNORE INTO settings(key, value) VALUES ('theme', 'dark')", []).ok();
        // 旧版将字幕与压缩包合并为 category='other'，升级时平滑拆分为 subtitle / archive
        conn.execute("UPDATE items SET category='archive' WHERE category='other' AND UPPER(ext) IN ('ZIP','7Z','RAR','TAR','GZ','BZ2','XZ','ZST')", []).ok();
        conn.execute("UPDATE items SET category='subtitle' WHERE category='other'", []).ok();
        // 文档与电子书新增 TXT / Markdown / Word 默认扩展名后，历史自定义规则索引到的旧条目同步归入 doc
        conn.execute("UPDATE items SET category='doc' WHERE category IN ('subtitle','other') AND UPPER(ext) IN ('TXT','MD','MARKDOWN','DOC','DOCX')", []).ok();
        // 清理旧版本留下的已不存在文件的离线缓存条目（不再用离线标记保留已删除文件）
        let stale: Vec<i64> = conn.prepare("SELECT id, path FROM items WHERE offline=1")
            .ok()
            .and_then(|mut stmt| stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))).ok().map(|rows| rows.flatten().collect::<Vec<_>>()))
            .unwrap_or_default()
            .into_iter()
            .filter(|(_, p)| !std::path::Path::new(p).exists())
            .map(|(id, _)| id)
            .collect();
        if !stale.is_empty() {
            for id in stale {
                let _ = conn.execute("DELETE FROM items WHERE id=?1", params![id]);
            }
            let _ = conn.execute("DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM item_tags)", []);
        }
        Self { conn: RefCell::new(conn), path }
    }

    pub fn open_default() -> Self {
        Self::open(default_db_path())
    }

    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }

    pub fn get_setting(&self, key: &str) -> Option<String> {
        let conn = self.conn.borrow();
        conn.query_row("SELECT value FROM settings WHERE key=?1", params![key], |r| r.get(0)).ok()
    }

    pub fn set_setting(&self, key: &str, value: &str) {
        let conn = self.conn.borrow();
        let _ = conn.execute(
            "INSERT INTO settings(key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        );
    }

    pub fn list_sources(&self) -> Vec<SourceDir> {
        let conn = self.conn.borrow();
        let mut stmt = match conn.prepare(
            "SELECT s.id, s.name, s.path, s.enabled, s.watch, s.subdirs, s.online, s.last_scan,
                    (SELECT COUNT(*) FROM items i WHERE i.source_id=s.id) AS cnt
             FROM sources s ORDER BY s.id",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt
            .query_map([], |r| {
                Ok(SourceDir {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    path: r.get(2)?,
                    enabled: r.get::<_, i32>(3)? != 0,
                    watch: r.get::<_, i32>(4)? != 0,
                    subdirs: r.get::<_, i32>(5)? != 0,
                    online: r.get::<_, i32>(6)? != 0,
                    last_scan: r.get(7)?,
                    count: r.get(8)?,
                })
            })
            .map(|it| it.filter_map(|x| x.ok()).collect())
            .unwrap_or_default();
        rows
    }

    pub fn add_source(&self, name: &str, path: &str, subdirs: bool, watch: bool) -> rusqlite::Result<i64> {
        let mut conn = self.conn.borrow_mut();
        let existing: Option<i64> = conn.query_row("SELECT id FROM sources WHERE path=?1", params![path], |r| r.get(0)).ok();
        if let Some(id) = existing {
            conn.execute(
                "UPDATE sources SET name=?1, subdirs=?2, watch=?3 WHERE id=?4",
                params![name, subdirs as i32, watch as i32, id],
            )?;
            return Ok(id);
        }
        let tx = conn.transaction()?;
        tx.execute(
            "INSERT INTO sources(name, path, subdirs, watch) VALUES (?1, ?2, ?3, ?4)",
            params![name, path, subdirs as i32, watch as i32],
        )?;
        let id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(id)
    }

    pub fn update_source_flag(&self, id: i64, col: &str, value: bool) {
        if !matches!(col, "enabled" | "watch" | "subdirs") {
            return;
        }
        let conn = self.conn.borrow();
        let _ = conn.execute(
            &format!("UPDATE sources SET {col}=?1 WHERE id=?2"),
            params![value as i32, id],
        );
    }

    pub fn remove_source(&self, id: i64) {
        let mut conn = self.conn.borrow_mut();
        if let Ok(tx) = conn.transaction() {
            let _ = tx.execute("DELETE FROM item_tags WHERE item_id IN (SELECT id FROM items WHERE source_id=?1)", params![id]);
            let _ = tx.execute("DELETE FROM collection_items WHERE item_id IN (SELECT id FROM items WHERE source_id=?1)", params![id]);
            let _ = tx.execute("DELETE FROM items WHERE source_id=?1", params![id]);
            let _ = tx.execute("DELETE FROM sources WHERE id=?1", params![id]);
            let _ = tx.execute("DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM item_tags)", []);
            let _ = tx.commit();
        }
    }

    pub fn set_source_online(&self, id: i64, online: bool) {
        let conn = self.conn.borrow();
        let _ = conn.execute("UPDATE sources SET online=?1 WHERE id=?2", params![online as i32, id]);
    }

    pub fn get_rules(&self) -> Vec<RuleConfig> {
        query_rules(&self.conn.borrow())
    }

    pub fn set_rule_enabled(&self, key: &str, enabled: bool) {
        let conn = self.conn.borrow();
        let _ = conn.execute("UPDATE scan_rules SET enabled=?1 WHERE key=?2", params![enabled as i32, key]);
    }

    pub fn add_custom_ext(&self, ext: &str, rule_key: &str) {
        let clean = ext.trim().trim_start_matches('.').to_lowercase();
        if clean.is_empty() || clean.len() > 12 || !clean.chars().all(|c| c.is_ascii_alphanumeric()) {
            return;
        }
        let conn = self.conn.borrow();
        let _ = conn.execute(
            "INSERT INTO custom_exts(ext, rule_key) VALUES (?1, ?2) ON CONFLICT(ext) DO UPDATE SET rule_key=excluded.rule_key",
            params![clean, rule_key],
        );
    }

    pub fn remove_custom_ext(&self, ext: &str) {
        let conn = self.conn.borrow();
        let _ = conn.execute("DELETE FROM custom_exts WHERE ext=?1", params![ext]);
    }

    pub fn list_custom_exts(&self) -> Vec<(String, String)> {
        let conn = self.conn.borrow();
        conn.prepare("SELECT ext, rule_key FROM custom_exts ORDER BY ext")
            .and_then(|mut s| s.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).map(|it| it.filter_map(|x| x.ok()).collect()))
            .unwrap_or_default()
    }

    pub fn get_raw_setting(&self, key: &str) -> String {
        self.get_setting(key).unwrap_or_default()
    }

    pub fn list_exclusions(&self) -> Vec<String> {
        let conn = self.conn.borrow();
        conn.prepare("SELECT pattern FROM exclusions ORDER BY pattern")
            .and_then(|mut s| s.query_map([], |r| r.get::<_, String>(0)).map(|it| it.filter_map(|x| x.ok()).collect()))
            .unwrap_or_default()
    }

    pub fn add_exclusion(&self, pattern: &str) {
        let p = pattern.trim();
        if p.is_empty() {
            return;
        }
        let conn = self.conn.borrow();
        let _ = conn.execute("INSERT OR IGNORE INTO exclusions(pattern) VALUES (?1)", params![p]);
    }

    pub fn remove_exclusion(&self, pattern: &str) {
        let conn = self.conn.borrow();
        let _ = conn.execute("DELETE FROM exclusions WHERE pattern=?1", params![pattern]);
    }

    fn item_from_row(row: &rusqlite::Row<'_>, tags_idx: usize) -> rusqlite::Result<MediaItem> {
        let tags_raw: String = row.get(tags_idx)?;
        let tags = if tags_raw.is_empty() {
            Vec::new()
        } else {
            tags_raw.split('\x1f').map(|s| s.to_owned()).collect()
        };
        Ok(MediaItem {
            id: row.get(0)?,
            source_id: row.get(1)?,
            path: row.get(2)?,
            file_name: row.get(3)?,
            name: row.get(4)?,
            ext: row.get(5)?,
            category: row.get(6)?,
            size: row.get(7)?,
            mtime: row.get(8)?,
            added_at: row.get(9)?,
            rating: row.get(10)?,
            favorite: row.get::<_, i32>(11)? != 0,
            color: row.get(12)?,
            tags,
            offline: row.get::<_, i32>(13)? != 0,
        })
    }

    pub fn recent_items(&self, limit: usize) -> Vec<MediaItem> {
        self.query_items_page(&PageView::Recent, "", &FilterState::default(), SortKey::DateAdded, 0, limit)
    }

    pub fn query_items(&self, view: &PageView, search: &str, filter: &FilterState, sort: impl Into<SortSpec>) -> Vec<MediaItem> {
        self.query_filtered_stream(view, search, filter, sort.into(), 0, None)
    }

    /// 分页查询：无关键词时走 SQL LIMIT/OFFSET；有关键词时流式遍历游标并在 Rust 精确过滤后切片，
    /// 内存占用始终不超过 limit 条。
    pub fn query_items_page(&self, view: &PageView, search: &str, filter: &FilterState, sort: impl Into<SortSpec>, offset: usize, limit: usize) -> Vec<MediaItem> {
        if limit == 0 {
            return Vec::new();
        }
        let sort = sort.into();
        if search.trim().is_empty() {
            let (where_sql, p) = filter_sql(view, filter);
            let order = order_sql(sort);
            let sql = format!("SELECT {ITEM_COLS}, {TAGS_SELECT} FROM items i {where_sql} ORDER BY {order} LIMIT {limit} OFFSET {offset}");
            let conn = self.conn.borrow();
            if let Ok(mut stmt) = conn.prepare(&sql) {
                let refs = params_from_iter(p.iter().map(|b| &**b));
                if let Ok(rows) = stmt.query_map(refs, |r| Self::item_from_row(r, 14)) {
                    return rows.filter_map(|x| x.ok()).collect();
                }
            }
            Vec::new()
        } else {
            self.query_filtered_stream(view, search, filter, sort, offset, Some(limit))
        }
    }

    /// 精确匹配总条数（与分页查询使用完全相同的过滤规则）。
    pub fn count_items(&self, view: &PageView, search: &str, filter: &FilterState) -> usize {
        if search.trim().is_empty() {
            let (where_sql, p) = filter_sql(view, filter);
            let sql = format!("SELECT COUNT(*) FROM items i {where_sql}");
            let conn = self.conn.borrow();
            return conn.query_row(&sql, params_from_iter(p.iter().map(|b| &**b)), |r| r.get::<_, i64>(0)).unwrap_or(0).max(0) as usize;
        }
        self.query_filtered_stream(view, search, filter, SortSpec::new(SortKey::DateAdded), 0, None).len()
    }

    fn query_filtered_stream(&self, view: &PageView, search: &str, filter: &FilterState, sort: SortSpec, mut offset: usize, limit: Option<usize>) -> Vec<MediaItem> {
        let (where_sql, p) = filter_sql(view, filter);
        let order = order_sql(sort);
        let sql = format!("SELECT {ITEM_COLS}, {TAGS_SELECT} FROM items i {where_sql} ORDER BY {order}");
        let conn = self.conn.borrow();
        let mut stmt = match conn.prepare(&sql) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let refs = params_from_iter(p.iter().map(|b| &**b));
        let mut out = Vec::new();
        if let Ok(mut rows) = stmt.query(refs) {
            while let Ok(Some(row)) = rows.next() {
                let Ok(item) = Self::item_from_row(row, 14) else { continue };
                if !search.trim().is_empty() && !matches_query(&item, search) {
                    continue;
                }
                if offset > 0 {
                    offset -= 1;
                    continue;
                }
                if let Some(max_l) = limit {
                    if out.len() >= max_l {
                        break;
                    }
                }
                out.push(item);
            }
        }
        out
    }

    pub fn item_by_id(&self, id: i64) -> Option<MediaItem> {
        let sql = format!("SELECT {ITEM_COLS}, {TAGS_SELECT} FROM items i WHERE i.id=?1");
        let conn = self.conn.borrow();
        conn.query_row(&sql, params![id], |r| Self::item_from_row(r, 14)).ok()
    }

    pub fn category_counts(&self) -> HashMap<String, i64> {
        let mut map = HashMap::new();
        let conn = self.conn.borrow();
        if let Ok(mut stmt) = conn.prepare("SELECT category, COUNT(*) FROM items GROUP BY category") {
            if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))) {
                for (k, v) in rows.flatten() {
                    map.insert(k, v);
                }
            }
        }
        let all: i64 = conn.query_row("SELECT COUNT(*) FROM items", [], |r| r.get(0)).unwrap_or(0);
        let fav: i64 = conn.query_row("SELECT COUNT(*) FROM items WHERE favorite=1", [], |r| r.get(0)).unwrap_or(0);
        map.insert("__all".into(), all);
        map.insert("__fav".into(), fav);
        map
    }

    pub fn set_rating(&self, id: i64, rating: i32) {
        let r = rating.clamp(0, 5);
        let conn = self.conn.borrow();
        let _ = conn.execute("UPDATE items SET rating=?1 WHERE id=?2", params![r, id]);
    }

    pub fn set_favorite(&self, id: i64, fav: bool) {
        let conn = self.conn.borrow();
        let _ = conn.execute("UPDATE items SET favorite=?1 WHERE id=?2", params![fav as i32, id]);
    }

    pub fn set_color(&self, id: i64, color: &str) {
        let conn = self.conn.borrow();
        let _ = conn.execute("UPDATE items SET color=?1 WHERE id=?2", params![color, id]);
    }

    pub fn add_tag(&self, id: i64, tag: &str) {
        let t = tag.trim().trim_start_matches('#');
        if t.is_empty() {
            return;
        }
        let mut conn = self.conn.borrow_mut();
        if let Ok(tx) = conn.transaction() {
            let _ = tx.execute("INSERT OR IGNORE INTO tags(name) VALUES (?1)", params![t]);
            let tag_id: rusqlite::Result<i64> = tx.query_row("SELECT id FROM tags WHERE name=?1", params![t], |r| r.get(0));
            if let Ok(tid) = tag_id {
                let _ = tx.execute("INSERT OR IGNORE INTO item_tags(item_id, tag_id) VALUES (?1, ?2)", params![id, tid]);
            }
            let _ = tx.commit();
        }
    }

    pub fn remove_tag(&self, id: i64, tag: &str) {
        let conn = self.conn.borrow();
        let _ = conn.execute(
            "DELETE FROM item_tags WHERE item_id=?1 AND tag_id IN (SELECT id FROM tags WHERE name=?2)",
            params![id, tag],
        );
        let _ = conn.execute("DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM item_tags)", []);
    }

    pub fn list_collections(&self) -> Vec<Collection> {
        let conn = self.conn.borrow();
        conn.prepare(
            "SELECT c.id, c.name, c.note, (SELECT COUNT(*) FROM collection_items ci WHERE ci.collection_id=c.id)
             FROM collections c ORDER BY c.id DESC",
        )
        .and_then(|mut s| {
            s.query_map([], |r| {
                Ok(Collection { id: r.get(0)?, name: r.get(1)?, note: r.get(2)?, count: r.get(3)? })
            })
            .map(|it| it.filter_map(|x| x.ok()).collect())
        })
        .unwrap_or_default()
    }

    pub fn create_collection(&self, name: &str, note: &str, ids: &[i64]) -> i64 {
        let mut conn = self.conn.borrow_mut();
        if let Ok(tx) = conn.transaction() {
            if tx.execute("INSERT INTO collections(name, note) VALUES (?1, ?2)", params![name, note]).is_err() {
                return 0;
            }
            let cid = tx.last_insert_rowid();
            for &id in ids {
                let _ = tx.execute("INSERT OR IGNORE INTO collection_items(collection_id, item_id) VALUES (?1, ?2)", params![cid, id]);
            }
            let _ = tx.commit();
            return cid;
        }
        0
    }

    pub fn add_to_collection(&self, cid: i64, ids: &[i64]) {
        let mut conn = self.conn.borrow_mut();
        if let Ok(tx) = conn.transaction() {
            for &id in ids {
                let _ = tx.execute("INSERT OR IGNORE INTO collection_items(collection_id, item_id) VALUES (?1, ?2)", params![cid, id]);
            }
            let _ = tx.commit();
        }
    }
}

/// 借助 SQLite 的 localtime 把 Unix 秒转为本地时区可读时间（不依赖系统时区猜测）。
pub fn local_time_from_secs(secs: i64) -> String {
    if secs <= 0 {
        return "—".into();
    }
    Connection::open_in_memory()
        .and_then(|c| c.query_row("SELECT datetime(?1, 'unixepoch', 'localtime')", params![secs], |r| r.get(0)))
        .unwrap_or_else(|_| "—".into())
}


pub fn query_rules(conn: &Connection) -> Vec<RuleConfig> {
    RULE_SEEDS
        .iter()
        .map(|seed| {
            let enabled: i32 = conn
                .query_row("SELECT enabled FROM scan_rules WHERE key=?1", params![seed.key], |r| r.get(0))
                .unwrap_or(seed.recommended as i32);
            let mut exts: Vec<String> = seed.exts.iter().map(|s| s.to_string()).collect();
            if let Ok(mut stmt) = conn.prepare("SELECT ext FROM custom_exts WHERE rule_key=?1 ORDER BY ext") {
                if let Ok(rows) = stmt.query_map(params![seed.key], |r| r.get::<_, String>(0)) {
                    for e in rows.flatten() {
                        if !exts.contains(&e) {
                            exts.push(e);
                        }
                    }
                }
            }
            RuleConfig {
                key: seed.key.to_owned(),
                label: seed.label.to_owned(),
                cat: seed.cat.to_owned(),
                enabled: enabled != 0,
                recommended: seed.recommended,
                exts,
            }
        })
        .collect()
}


fn filter_sql(view: &PageView, filter: &FilterState) -> (String, Vec<Box<dyn rusqlite::ToSql>>) {
    let mut sql = String::from("WHERE 1=1");
    let mut p: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
    match view {
        PageView::Category(c) => {
            sql.push_str(" AND i.category=?");
            p.push(Box::new(c.clone()));
        }
        PageView::Favorites => sql.push_str(" AND i.favorite=1"),
        PageView::Source(id) => {
            sql.push_str(" AND i.source_id=?");
            p.push(Box::new(*id));
        }
        PageView::CollectionDetail(cid) => {
            sql.push_str(" AND i.id IN (SELECT item_id FROM collection_items WHERE collection_id=?)");
            p.push(Box::new(*cid));
        }
        _ => {}
    }
    if filter.format != "all" && !filter.format.is_empty() {
        if filter.format == "RAW" {
            sql.push_str(" AND i.ext IN ('RAF','DNG','CR2','CR3','NEF','ARW','ORF','RW2')");
        } else {
            sql.push_str(" AND i.ext=?");
            p.push(Box::new(filter.format.clone()));
        }
    }
    if let Some(sid) = filter.source_id {
        sql.push_str(" AND i.source_id=?");
        p.push(Box::new(sid));
    }
    if filter.min_rating > 0 {
        sql.push_str(" AND i.rating>=?");
        p.push(Box::new(filter.min_rating));
    }
    if !filter.color.is_empty() {
        sql.push_str(" AND i.color=?");
        p.push(Box::new(filter.color.clone()));
    }
    if filter.fav_only {
        sql.push_str(" AND i.favorite=1");
    }
    (sql, p)
}

fn order_sql(sort: SortSpec) -> String {
    let col = match sort.key {
        SortKey::DateAdded => "i.added_at",
        SortKey::Modified => "i.mtime",
        SortKey::Name => "i.file_name COLLATE NOCASE",
        SortKey::Size => "i.size",
        SortKey::Rating => "i.rating",
    };
    let dir = if sort.asc { "ASC" } else { "DESC" };
    format!("{col} {dir}, i.id {dir}")
}
