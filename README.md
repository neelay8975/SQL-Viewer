# SQLite Viewer

Upload a SQLite `.db` file and explore it in the browser: all tables/views,
their data (paginated, sortable, searchable), full structure (columns, PK/FK,
indexes, DDL), and a Supabase-style relationship diagram (drag / pan / zoom).

Written in Rust (Axum + rusqlite) with a React + React Flow frontend embedded
into a single binary. Read-only: uploaded files are opened read-only.

## Quick start (single binary)

```bash
cd frontend && npm install && npm run build && cd ..
cargo build --release
./target/release/sqlite-viewer        # Windows: .\target\release\sqlite-viewer.exe
```

Open http://127.0.0.1:3000 — drag in a `.db` file, or click
**“Load sample database”**.

> **Windows note:** `cargo build` needs the MSVC linker on PATH. If you get
> `link.exe not found`, run from a “Developer Command Prompt for VS 2022”, or:
> `cmd /c '"C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvarsall.bat" x64 && cargo build --release'`
> (adjust the path to your Visual Studio install). Linux/macOS + Docker need no extra setup.

## Development

```bash
# terminal 1: backend (serves API on :3000)
cargo run
# terminal 2: frontend dev server on :5173 (proxies /api to :3000)
cd frontend && npm install && npm run dev
```

Create a test database: `python tools/make_sample_db.py sample.db`

## Configuration (environment variables)

| Variable | Default | Meaning |
|---|---|---|
| `HOST` | `127.0.0.1` | Bind address (`0.0.0.0` when deployed) |
| `PORT` | `3000` | Port |
| `UPLOAD_DIR` | system temp dir `/sqlite-viewer-uploads` | Where uploaded DBs are stored per session |
| `MAX_UPLOAD_MB` | `512` | Max upload size |
| `SESSION_TTL_MINS` | `60` | Sessions/files auto-deleted after this |

## Deploy (Docker)

```bash
docker build -t sqlite-viewer .
docker run -p 3000:3000 sqlite-viewer
```

The same binary works locally and on a server: put it behind your reverse
proxy (HTTPS termination) and set `HOST=0.0.0.0`. Sessions are kept in memory
+ temp files, so run a single instance.

## API

| Endpoint | Description |
|---|---|
| `POST /api/upload` | Multipart `file` → `{ sessionId, filename, schema }` |
| `POST /api/sample` | Creates the built-in demo database session |
| `GET /api/db/:id/schema` | Full schema: tables, columns, PK/FK, indexes, relationships |
| `GET /api/db/:id/tables/:name` | Structure of one table/view |
| `GET /api/db/:id/tables/:name/rows?page=&pageSize=&sort=&dir=&search=` | Paginated rows |
| `DELETE /api/db/:id/schema` | Delete session + temp file |
| `GET /health` | `{ "status": "ok" }` |
