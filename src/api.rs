use crate::db;
use crate::error::{AppError, AppResult};
use crate::state::{AppState, Session};
use axum::extract::{Multipart, Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use rust_embed::Embed;
use serde::Deserialize;
use serde_json::json;
use std::time::{Instant, SystemTime};
use uuid::Uuid;

#[derive(Embed)]
#[folder = "frontend/dist"]
struct FrontendAssets;

pub async fn health() -> impl IntoResponse {
    Json(json!({ "status": "ok" }))
}

fn sanitize_filename(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("upload.db");
    let cleaned: String = base
        .chars()
        .map(|c| if c.is_alphanumeric() || "._-".contains(c) { c } else { '_' })
        .collect();
    if cleaned.is_empty() { "upload.db".to_string() } else { cleaned }
}

pub async fn upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> AppResult<Json<serde_json::Value>> {
    let header_str = |name: &str| {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("-")
            .to_string()
    };
    tracing::info!(
        content_type = %header_str("content-type"),
        content_length = %header_str("content-length"),
        user_agent = %header_str("user-agent"),
        "upload request received"
    );
    let mut filename = "upload.db".to_string();
    let mut bytes: Vec<u8> = Vec::new();
    let mut found = false;

    while let Some(mut field) = multipart.next_field().await.map_err(|e| AppError::bad_request(format!("Bad multipart upload: {e}")))? {
        let name = field.name().unwrap_or("").to_string();
        tracing::info!(field = %name, file_name = ?field.file_name(), "multipart field");
        if name == "file" || !found {
            if let Some(fname) = field.file_name() {
                filename = sanitize_filename(fname);
            }
            found = true;
            loop {
                let chunk = field.chunk().await.map_err(|e| AppError::bad_request(format!("Upload read error after {} bytes: {e:?}", bytes.len())))?;
                match chunk {
                    Some(c) => {
                        bytes.extend_from_slice(&c);
                        if bytes.len() > state.config.max_upload_bytes {
                            return Err(AppError::payload_too_large(format!(
                                "File exceeds the {} MB limit",
                                state.config.max_upload_bytes / 1024 / 1024
                            )));
                        }
                    }
                    None => break,
                }
            }
        }
    }

    if !found || bytes.is_empty() {
        return Err(AppError::bad_request("No file uploaded. Send a multipart field named 'file'."));
    }
    db::validate_sqlite_header(&bytes)?;

    let id = Uuid::new_v4();
    let dir = state.config.upload_dir.join(id.to_string());
    tokio::fs::create_dir_all(&dir).await?;
    let path = dir.join("db.sqlite");
    tokio::fs::write(&path, &bytes).await?;
    let size = bytes.len() as u64;

    // Validate it actually opens + introspects
    let schema = db::get_schema(&path).map_err(|e| {
        let _ = std::fs::remove_dir_all(&dir);
        e
    })?;

    let session = Session {
        id,
        filename: filename.clone(),
        path: path.clone(),
        size_bytes: size,
        created_at: SystemTime::now(),
        created_instant: Instant::now(),
    };
    state.insert_session(session).await;

    Ok(Json(json!({
        "sessionId": id.to_string(),
        "filename": filename,
        "sizeBytes": size,
        "tableCount": schema.tables.len(),
        "schema": schema,
    })))
}

pub async fn sample(
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let id = Uuid::new_v4();
    let dir = state.config.upload_dir.join(id.to_string());
    let path = dir.join("db.sqlite");
    db::create_sample_db(&path)?;
    let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    let schema = db::get_schema(&path)?;
    let session = Session {
        id,
        filename: "sample.db".to_string(),
        path: path.clone(),
        size_bytes: size,
        created_at: SystemTime::now(),
        created_instant: Instant::now(),
    };
    state.insert_session(session).await;
    Ok(Json(json!({
        "sessionId": id.to_string(),
        "filename": "sample.db",
        "sizeBytes": size,
        "tableCount": schema.tables.len(),
        "schema": schema,
    })))
}

async fn require_session(state: &AppState, id: Uuid) -> AppResult<Session> {
    state
        .get_session(id)
        .await
        .ok_or_else(|| AppError::not_found("Session not found or expired. Please re-upload the file."))
}

pub async fn get_schema(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let session = require_session(&state, id).await?;
    let schema = db::get_schema(&session.path)?;
    Ok(Json(json!({
        "sessionId": id.to_string(),
        "filename": session.filename,
        "sizeBytes": session.size_bytes,
        "schema": schema,
    })))
}

pub async fn delete_session(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    if let Some(s) = state.remove_session(id).await {
        let _ = tokio::fs::remove_file(&s.path).await;
        if let Some(dir) = s.path.parent() {
            let _ = tokio::fs::remove_dir(dir).await;
        }
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub struct RowsParams {
    pub page: Option<u64>,
    #[serde(rename = "pageSize")]
    pub page_size: Option<u64>,
    pub sort: Option<String>,
    pub dir: Option<String>,
    pub search: Option<String>,
}

pub async fn get_rows(
    State(state): State<AppState>,
    Path((id, table)): Path<(Uuid, String)>,
    Query(params): Query<RowsParams>,
) -> AppResult<Json<serde_json::Value>> {
    let session = require_session(&state, id).await?;
    let q = db::RowsQuery {
        page: params.page.unwrap_or(1),
        page_size: params.page_size.unwrap_or(50),
        sort: params.sort,
        dir: params.dir.unwrap_or_else(|| "asc".to_string()),
        search: params.search,
    };
    let resp = db::fetch_rows(&session.path, &table, &q)?;
    Ok(Json(serde_json::to_value(resp).map_err(|e| AppError::internal(e.to_string()))?))
}

pub async fn get_table(
    State(state): State<AppState>,
    Path((id, table)): Path<(Uuid, String)>,
) -> AppResult<Json<serde_json::Value>> {
    let session = require_session(&state, id).await?;
    let detail = db::fetch_table_detail(&session.path, &table)?;
    Ok(Json(serde_json::to_value(detail).map_err(|e| AppError::internal(e.to_string()))?))
}

pub async fn serve_frontend(Path(path): Path<String>) -> Response {
    serve_asset(if path.is_empty() { "index.html" } else { &path })
}

pub async fn serve_root() -> Response {
    serve_asset("index.html")
}

fn serve_asset(path: &str) -> Response {
    match FrontendAssets::get(path) {
        Some(file) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, mime.as_ref())
                .body(axum::body::Body::from(file.data.into_owned()))
                .unwrap()
        }
        None => match FrontendAssets::get("index.html") {
            Some(file) => Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
                .body(axum::body::Body::from(file.data.into_owned()))
                .unwrap(),
            None => Response::builder()
                .status(StatusCode::SERVICE_UNAVAILABLE)
                .body(axum::body::Body::from("Frontend not built. Run: cd frontend && npm install && npm run build"))
                .unwrap(),
        },
    }
}
