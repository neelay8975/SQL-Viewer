"""Create a demo SQLite database for testing SQLite Viewer.

Usage: python tools/make_sample_db.py [output.db]
Requires only the Python standard library (sqlite3).
"""
import sqlite3
import sys
from pathlib import Path

out = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("sample.db")
if out.exists():
    out.unlink()
conn = sqlite3.connect(out)
conn.executescript("""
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
CREATE TABLE tags (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE);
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
CREATE VIEW recent_posts AS
    SELECT p.id, p.title, u.username AS author, p.published, p.created_at
    FROM posts p JOIN users u ON u.id = p.author_id ORDER BY p.created_at DESC;
INSERT INTO users (id, username, email, manager_id) VALUES
    (1,'alice','alice@example.com',NULL),(2,'bob','bob@example.com',1),
    (3,'carol','carol@example.com',1),(4,'dave','dave@example.com',2),
    (5,'erin','erin@example.com',NULL),(6,'frank','frank@example.com',5);
INSERT INTO tags VALUES (1,'rust'),(2,'sqlite'),(3,'web'),(4,'tutorial');
INSERT INTO posts (id, author_id, title, body, published) VALUES
    (1,1,'Getting started with SQLite','Intro body',1),
    (2,2,'Why Rust for tooling','Rust body',1),
    (3,1,'Draft: ER diagrams','Draft body',0),
    (4,5,'Web APIs with Axum','Axum body',1),
    (5,3,'Uploading files safely','Upload body',1);
INSERT INTO post_tags VALUES (1,2),(1,4),(2,1),(2,3),(3,1),(4,3),(5,1),(5,2);
INSERT INTO comments (id, post_id, author_id, body) VALUES
    (1,1,2,'Great intro!'),(2,1,3,'Very helpful'),(3,2,4,'Nice write-up'),(4,4,6,'Works well');
""")
conn.commit()
conn.close()
print(f"Created {out} ({out.stat().st_size} bytes)")
