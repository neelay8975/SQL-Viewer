use crate::error::{AppError, AppResult};
use rusqlite::types::Value;
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;

pub fn quote_ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

pub fn open_readonly(path: &Path) -> AppResult<Connection> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    Ok(conn)
}

pub fn validate_sqlite_header(bytes: &[u8]) -> AppResult<()> {
    const HEADER: &[u8] = b"SQLite format 3\0";
    if bytes.len() < HEADER.len() || &bytes[..HEADER.len()] != HEADER {
        return Err(AppError::unprocessable(
            "This is not a valid SQLite database file (bad header). Upload a .db / .sqlite3 file created by SQLite.",
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct ColumnInfo {
    pub cid: i64,
    pub name: String,
    #[serde(rename = "type")]
    pub col_type: String,
    pub not_null: bool,
    pub default_value: Option<String>,
    pub pk: i64, // 0 = not PK, 1.. = position in PK
    pub hidden: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ForeignKey {
    pub id: i64,
    pub seq: i64,
    pub from_column: String,
    pub to_table: String,
    pub to_column: Option<String>,
    pub on_update: String,
    pub on_delete: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct IndexColumn {
    pub seq_no: i64,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct IndexInfo {
    pub name: String,
    pub unique: bool,
    pub origin: String,
    pub partial: bool,
    pub columns: Vec<IndexColumn>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Relationship {
    pub id: String,
    pub from_table: String,
    pub from_columns: Vec<String>,
    pub to_table: String,
    pub to_columns: Vec<Option<String>>,
    pub on_update: String,
    pub on_delete: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TableInfo {
    pub name: String,
    #[serde(rename = "type")]
    pub obj_type: String, // "table" | "view"
    pub sql: Option<String>,
    pub row_count: Option<i64>,
    pub columns: Vec<ColumnInfo>,
    pub foreign_keys: Vec<ForeignKey>,
    pub indexes: Vec<IndexInfo>,
    pub primary_key: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DatabaseSchema {
    pub tables: Vec<TableInfo>,
    pub relationships: Vec<Relationship>,
}

fn table_columns(conn: &Connection, table: &str) -> AppResult<Vec<ColumnInfo>> {
    let sql = format!("PRAGMA table_xinfo({})", quote_ident(table));
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], |row| {
        let cid: i64 = row.get(0)?;
        let name: String = row.get(1)?;
        let col_type: String = row.get(2)?;
        let notnull: i64 = row.get(3)?;
        let dflt: Option<String> = row.get(4)?;
        let pk: i64 = row.get(5)?;
        let hidden: i64 = row.get(6).unwrap_or(0);
        Ok(ColumnInfo {
            cid,
            name,
            col_type,
            not_null: notnull != 0,
            default_value: dflt,
            pk,
            hidden: hidden != 0,
        })
    })?;
    let mut cols = Vec::new();
    for r in rows {
        cols.push(r?);
    }
    Ok(cols)
}

fn table_foreign_keys(conn: &Connection, table: &str) -> AppResult<Vec<ForeignKey>> {
    let sql = format!("PRAGMA foreign_key_list({})", quote_ident(table));
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], |row| {
        Ok(ForeignKey {
            id: row.get(0)?,
            seq: row.get(1)?,
            to_table: row.get(2)?,
            from_column: row.get(3)?,
            to_column: row.get(4)?,
            on_update: row.get(5)?,
            on_delete: row.get(6)?,
        })
    })?;
    let mut fks = Vec::new();
    for r in rows {
        fks.push(r?);
    }
    Ok(fks)
}

fn table_indexes(conn: &Connection, table: &str) -> AppResult<Vec<IndexInfo>> {
    let sql = format!("PRAGMA index_list({})", quote_ident(table));
    let mut stmt = conn.prepare(&sql)?;
    let mut metas: Vec<(String, bool, String, bool)> = Vec::new();
    {
        let rows = stmt.query_map([], |row| {
            let name: String = row.get(1)?;
            let unique: i64 = row.get(2)?;
            let origin: String = row.get(3)?;
            let partial: i64 = row.get(4).unwrap_or(0);
            Ok((name, unique != 0, origin, partial != 0))
        })?;
        for r in rows {
            metas.push(r?);
        }
    }
    drop(stmt);
    let mut out = Vec::new();
    for (name, unique, origin, partial) in metas {
        let isql = format!("PRAGMA index_info({})", quote_ident(&name));
        let mut istmt = conn.prepare(&isql)?;
        let cols_res = istmt.query_map([], |row| {
            Ok(IndexColumn {
                seq_no: row.get(0)?,
                name: row.get(2)?,
            })
        });
        let mut columns = Vec::new();
        if let Ok(cols) = cols_res {
            for c in cols {
                if let Ok(c) = c {
                    columns.push(c);
                }
            }
        }
        out.push(IndexInfo { name, unique, origin, partial, columns });
    }
    Ok(out)
}

pub fn introspect(conn: &Connection) -> AppResult<DatabaseSchema> {
    let mut stmt = conn.prepare(
        "SELECT type, name, sql FROM sqlite_master \
         WHERE type IN ('table','view') AND name NOT LIKE 'sqlite_%' \
         ORDER BY CASE WHEN type='table' THEN 0 ELSE 1 END, name",
    )?;
    let entries: Vec<(String, String, Option<String>)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<Result<_, _>>()?;
    drop(stmt);

    let mut tables: Vec<TableInfo> = Vec::new();
    let mut relationships: Vec<Relationship> = Vec::new();

    for (obj_type, name, sql) in entries {
        let columns = table_columns(conn, &name).unwrap_or_default();
        let foreign_keys = if obj_type == "table" {
            table_foreign_keys(conn, &name).unwrap_or_default()
        } else {
            Vec::new()
        };
        let indexes = if obj_type == "table" {
            table_indexes(conn, &name).unwrap_or_default()
        } else {
            Vec::new()
        };
        let mut pk_cols: Vec<(i64, String)> = columns
            .iter()
            .filter(|c| c.pk > 0)
            .map(|c| (c.pk, c.name.clone()))
            .collect();
        pk_cols.sort();
        let primary_key: Vec<String> = pk_cols.into_iter().map(|(_, n)| n).collect();

        let row_count: Option<i64> = {
            let q = format!("SELECT COUNT(*) FROM {}", quote_ident(&name));
            conn.query_row(&q, [], |r| r.get(0)).ok()
        };

        // Group FKs by id (composite FKs share an id)
        let mut by_id: HashMap<i64, Vec<&ForeignKey>> = HashMap::new();
        for fk in &foreign_keys {
            by_id.entry(fk.id).or_default().push(fk);
        }
        let mut ids: Vec<i64> = by_id.keys().copied().collect();
        ids.sort();
        for id in ids {
            let mut parts = by_id[&id].clone();
            parts.sort_by_key(|f| f.seq);
            if let Some(first) = parts.first() {
                // Skip self-FKs in the relationship list? Keep them: diagram handles loops.
                relationships.push(Relationship {
                    id: format!("{}:{}:{}", name, id, first.to_table),
                    from_table: name.clone(),
                    from_columns: parts.iter().map(|f| f.from_column.clone()).collect(),
                    to_table: first.to_table.clone(),
                    to_columns: parts.iter().map(|f| f.to_column.clone()).collect(),
                    on_update: first.on_update.clone(),
                    on_delete: first.on_delete.clone(),
                });
            }
        }

        tables.push(TableInfo {
            name,
            obj_type,
            sql,
            row_count,
            columns,
            foreign_keys,
            indexes,
            primary_key,
        });
    }

    Ok(DatabaseSchema { tables, relationships })
}

pub fn get_schema(path: &Path) -> AppResult<DatabaseSchema> {
    let conn = open_readonly(path)?;
    introspect(&conn)
}

pub fn table_exists<'a>(schema: &'a DatabaseSchema, table: &str) -> Option<&'a TableInfo> {
    schema.tables.iter().find(|t| t.name == table)
}

#[derive(Debug, Clone, Serialize)]
pub struct RowsResponse {
    pub table: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub total: i64,
    pub page: u64,
    pub page_size: u64,
    pub total_pages: u64,
}

fn value_to_json(v: &Value) -> serde_json::Value {
    match v {
        Value::Null => serde_json::Value::Null,
        Value::Integer(i) => serde_json::json!(i),
        Value::Real(f) => serde_json::json!(f),
        Value::Text(s) => serde_json::json!(s),
        Value::Blob(b) => {
            let preview_len = b.len().min(64);
            let hex: String = b[..preview_len].iter().map(|x| format!("{x:02x}")).collect();
            serde_json::json!({
                "__blob": true,
                "size": b.len(),
                "hex_preview": hex,
                "truncated": b.len() > preview_len,
            })
        }
    }
}

pub struct RowsQuery {
    pub page: u64,
    pub page_size: u64,
    pub sort: Option<String>,
    pub dir: String,
    pub search: Option<String>,
}

pub fn fetch_rows(path: &Path, table: &str, q: &RowsQuery) -> AppResult<RowsResponse> {
    let conn = open_readonly(path)?;
    let schema = introspect(&conn)?;
    let tinfo = table_exists(&schema, table)
        .ok_or_else(|| AppError::not_found(format!("Table '{table}' not found")))?
        .clone();

    // Validate sort column against discovered schema
    let sort_col: Option<String> = match &q.sort {
        Some(s) if !s.is_empty() => {
            if tinfo.columns.iter().any(|c| &c.name == s) {
                Some(s.clone())
            } else {
                return Err(AppError::bad_request(format!("Unknown sort column '{s}'")));
            }
        }
        _ => None,
    };
    let dir = if q.dir.eq_ignore_ascii_case("desc") { "DESC" } else { "ASC" };

    // Build WHERE for search across non-BLOB columns
    let search_term = q.search.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty());
    let mut where_clause = String::new();
    let mut params_text: Vec<String> = Vec::new();
    if let Some(term) = search_term {
        let like = format!("%{}%", term.replace('%', "\\%").replace('_', "\\_"));
        let searchable: Vec<&ColumnInfo> = tinfo
            .columns
            .iter()
            .filter(|c| !c.col_type.eq_ignore_ascii_case("blob") && c.hidden == false)
            .collect();
        if !searchable.is_empty() {
            let parts: Vec<String> = searchable
                .iter()
                .map(|c| format!("CAST({} AS TEXT) LIKE ? ESCAPE '\\' COLLATE NOCASE", quote_ident(&c.name)))
                .collect();
            where_clause = format!(" WHERE {}", parts.join(" OR "));
            params_text = vec![like; searchable.len()];
        }
    }

    let total: i64 = {
        let sql = format!("SELECT COUNT(*) FROM {}{}", quote_ident(table), where_clause);
        let mut stmt = conn.prepare(&sql)?;
        let mut param_refs: Vec<&dyn rusqlite::ToSql> = Vec::new();
        for p in &params_text {
            param_refs.push(p);
        }
        stmt.query_row(param_refs.as_slice(), |r| r.get(0))?
    };

    let page_size = q.page_size.clamp(1, 500);
    let page = q.page.max(1);
    let offset = (page - 1) * page_size;
    let total_pages = if total == 0 { 1 } else { (total as u64 + page_size - 1) / page_size };

    let order_clause = match &sort_col {
        Some(col) => format!(" ORDER BY {} {}", quote_ident(col), dir),
        None => String::new(),
    };
    let sql = format!(
        "SELECT * FROM {}{} {} LIMIT ? OFFSET ?",
        quote_ident(table),
        where_clause,
        order_clause
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut all_params: Vec<&dyn rusqlite::ToSql> = Vec::new();
    for p in &params_text {
        all_params.push(p);
    }
    let limit_i = page_size as i64;
    let offset_i = offset as i64;
    all_params.push(&limit_i);
    all_params.push(&offset_i);

    let column_names: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
    let mut rows_iter = stmt.query(all_params.as_slice())?;
    let mut rows: Vec<Vec<serde_json::Value>> = Vec::new();
    while let Some(row) = rows_iter.next()? {
        let mut vals = Vec::with_capacity(column_names.len());
        for i in 0..column_names.len() {
            let v: Value = row.get(i)?;
            vals.push(value_to_json(&v));
        }
        rows.push(vals);
    }

    Ok(RowsResponse {
        table: table.to_string(),
        columns: column_names,
        rows,
        total,
        page,
        page_size,
        total_pages,
    })
}

pub fn fetch_table_detail(path: &Path, table: &str) -> AppResult<TableInfo> {
    let conn = open_readonly(path)?;
    let schema = introspect(&conn)?;
    table_exists(&schema, table)
        .cloned()
        .ok_or_else(|| AppError::not_found(format!("Table '{table}' not found")))
}

/// Creates a demo database file at `path` (used by the "Load sample DB" button).
pub fn create_sample_db(path: &Path) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let _ = std::fs::remove_file(path);
    let conn = Connection::open(path)?;
    conn.execute_batch(
        r#"
        PRAGMA foreign_keys = ON;
        CREATE TABLE users (
            id INTEGER PRIMARY KEY,
            username TEXT NOT NULL UNIQUE,
            email TEXT,
            manager_id INTEGER REFERENCES users(id),
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE posts (
            id INTEGER PRIMARY KEY,
            author_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            title TEXT NOT NULL,
            body TEXT,
            published INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE tags (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL UNIQUE
        );
        CREATE TABLE post_tags (
            post_id INTEGER NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
            tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
            PRIMARY KEY (post_id, tag_id)
        );
        CREATE TABLE comments (
            id INTEGER PRIMARY KEY,
            post_id INTEGER NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
            author_id INTEGER NOT NULL REFERENCES users(id),
            body TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE INDEX idx_posts_author ON posts(author_id);
        CREATE INDEX idx_comments_post ON comments(post_id);
        CREATE VIEW recent_posts AS
            SELECT p.id, p.title, u.username AS author, p.published, p.created_at
            FROM posts p JOIN users u ON u.id = p.author_id
            ORDER BY p.created_at DESC;
        INSERT INTO users (id, username, email, manager_id) VALUES
            (1, 'alice', 'alice@example.com', NULL),
            (2, 'bob',   'bob@example.com',   1),
            (3, 'carol', 'carol@example.com', 1),
            (4, 'dave',  'dave@example.com',  2),
            (5, 'erin',  'erin@example.com',  NULL),
            (6, 'frank', 'frank@example.com', 5);
        INSERT INTO tags (id, name) VALUES
            (1, 'rust'), (2, 'sqlite'), (3, 'web'), (4, 'tutorial');
        INSERT INTO posts (id, author_id, title, body, published) VALUES
            (1, 1, 'Getting started with SQLite', 'Intro body text...', 1),
            (2, 2, 'Why Rust for tooling', 'Rust body text...', 1),
            (3, 1, 'Draft: ER diagrams', 'Draft body...', 0),
            (4, 5, 'Web APIs with Axum', 'Axum body text...', 1),
            (5, 3, 'Uploading files safely', 'Upload body text...', 1);
        INSERT INTO post_tags (post_id, tag_id) VALUES
            (1,2),(1,4),(2,1),(2,3),(3,1),(4,3),(5,1),(5,2);
        INSERT INTO comments (id, post_id, author_id, body) VALUES
            (1, 1, 2, 'Great intro!'),
            (2, 1, 3, 'Very helpful, thanks.'),
            (3, 2, 4, 'Nice write-up.'),
            (4, 4, 6, 'Tried this, works well.');
        "#,
    )?;
    Ok(())
}
