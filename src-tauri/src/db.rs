//! SQLite (rusqlite, FTS5) veritabanı: şema ve genel yardımcılar.

use anyhow::Result;
use rusqlite::functions::FunctionFlags;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;

pub const SCHEMA: &str = r#"
PRAGMA foreign_keys = ON;
CREATE TABLE IF NOT EXISTS kv(k TEXT PRIMARY KEY, v TEXT NOT NULL);

CREATE TABLE IF NOT EXISTS lib_docs(
  id INTEGER PRIMARY KEY,
  source TEXT NOT NULL,           -- guide | library_tr | user
  lang TEXT NOT NULL,
  title TEXT NOT NULL,
  path TEXT NOT NULL,
  kind TEXT NOT NULL,             -- md | txt | pdf
  publisher TEXT,
  added_at TEXT NOT NULL,
  UNIQUE(source, path)
);
CREATE TABLE IF NOT EXISTS lib_pages(
  id INTEGER PRIMARY KEY,
  doc_id INTEGER NOT NULL REFERENCES lib_docs(id) ON DELETE CASCADE,
  page INTEGER NOT NULL,
  heading TEXT NOT NULL,
  body TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS lib_pages_doc ON lib_pages(doc_id);
CREATE VIRTUAL TABLE IF NOT EXISTS lib_fts USING fts5(heading, body, tokenize = 'unicode61 remove_diacritics 2');

CREATE TABLE IF NOT EXISTS places(
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL, kind TEXT NOT NULL, admin TEXT, country TEXT,
  lat REAL NOT NULL, lon REAL NOT NULL, population INTEGER, source TEXT
);
CREATE VIRTUAL TABLE IF NOT EXISTS places_fts USING fts5(name, admin, tokenize = 'unicode61 remove_diacritics 2');

CREATE TABLE IF NOT EXISTS assembly(
  id TEXT PRIMARY KEY,
  il TEXT NOT NULL, ilce TEXT NOT NULL, mahalle TEXT NOT NULL,
  il_f TEXT NOT NULL, ilce_f TEXT NOT NULL, mahalle_f TEXT NOT NULL,
  name TEXT NOT NULL, address TEXT, lat REAL NOT NULL, lon REAL NOT NULL,
  source TEXT NOT NULL, data_date TEXT NOT NULL, user_added INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS assembly_loc ON assembly(il_f, ilce_f, mahalle_f);

CREATE TABLE IF NOT EXISTS pois(
  id TEXT PRIMARY KEY,
  category TEXT NOT NULL,          -- hospital | pharmacy | blood | clinic | shelter_school | shelter_mosque | shelter_sports
  name TEXT NOT NULL, il TEXT, address TEXT, phone TEXT,
  lat REAL NOT NULL, lon REAL NOT NULL, source TEXT NOT NULL, data_date TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS pois_cat ON pois(category, il);

CREATE TABLE IF NOT EXISTS quakes(
  id TEXT PRIMARY KEY, source TEXT NOT NULL, time TEXT NOT NULL,
  lat REAL NOT NULL, lon REAL NOT NULL, depth REAL, mag REAL, place TEXT
);
CREATE INDEX IF NOT EXISTS quakes_time ON quakes(time);

CREATE TABLE IF NOT EXISTS faults(id INTEGER PRIMARY KEY, name TEXT, slip TEXT, geometry TEXT NOT NULL, source TEXT NOT NULL);

CREATE TABLE IF NOT EXISTS markers(
  id INTEGER PRIMARY KEY, section TEXT NOT NULL, kind TEXT NOT NULL, name TEXT NOT NULL,
  note TEXT, lat REAL NOT NULL, lon REAL NOT NULL, created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS installed(
  id TEXT PRIMARY KEY, section TEXT NOT NULL, kind TEXT NOT NULL, title TEXT NOT NULL,
  version TEXT, path TEXT, size INTEGER NOT NULL DEFAULT 0, installed_at TEXT NOT NULL, meta TEXT
);

CREATE TABLE IF NOT EXISTS bookmarks(
  id INTEGER PRIMARY KEY, book TEXT NOT NULL, path TEXT NOT NULL, title TEXT NOT NULL, created_at TEXT NOT NULL,
  UNIQUE(book, path)
);

CREATE TABLE IF NOT EXISTS tasks(id TEXT PRIMARY KEY, spec TEXT NOT NULL, state TEXT NOT NULL, downloaded INTEGER, total INTEGER, error TEXT);

CREATE TABLE IF NOT EXISTS risk(
  id INTEGER PRIMARY KEY, il TEXT, ilce TEXT, mahalle TEXT, mahalle_f TEXT, data TEXT NOT NULL, source TEXT, data_date TEXT
);

CREATE TABLE IF NOT EXISTS contacts(
  id INTEGER PRIMARY KEY, il TEXT NOT NULL, name TEXT NOT NULL, phone TEXT, web TEXT, user_added INTEGER NOT NULL DEFAULT 1
);
"#;

/// SQL içinde Türkçe duyarlı katlama: `tr_fold('IĞDIR')` → `igdir`. SQLite'ın `lower()`
/// işlevi yalnızca ASCII harfleri küçülttüğü için ad/adres aramalarında bu kullanılır.
fn register_functions(conn: &Connection) -> Result<()> {
    conn.create_scalar_function("tr_fold", 1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, |ctx| {
        Ok(ctx.get::<Option<String>>(0)?.map(|s| crate::textnorm::fold(&s)))
    })?;
    Ok(())
}

pub fn open(path: &Path) -> Result<Connection> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p)?;
    }
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    register_functions(&conn)?;
    conn.execute_batch(SCHEMA)?;
    Ok(conn)
}

/// Testler için bellek içi veritabanı.
#[cfg(test)]
pub fn open_memory() -> Result<Connection> {
    let conn = Connection::open_in_memory()?;
    register_functions(&conn)?;
    conn.execute_batch(SCHEMA)?;
    Ok(conn)
}

pub fn kv_get(conn: &Connection, k: &str) -> Result<Option<String>> {
    Ok(conn.query_row("SELECT v FROM kv WHERE k = ?1", params![k], |r| r.get(0)).optional()?)
}

pub fn kv_set(conn: &Connection, k: &str, v: &str) -> Result<()> {
    conn.execute("INSERT INTO kv(k, v) VALUES(?1, ?2) ON CONFLICT(k) DO UPDATE SET v = excluded.v", params![k, v])?;
    Ok(())
}

pub fn now() -> String {
    chrono::Local::now().to_rfc3339()
}
