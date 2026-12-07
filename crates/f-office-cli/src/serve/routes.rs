//! Axum HTTP router and handlers for `foffice serve`.

use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use axum::extract::{Path as AxumPath, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use tokio_stream::Stream;
use tokio_stream::wrappers::BroadcastStream;

use crate::failure::Failure;

use super::discovery::HealthReply;
use super::docs_pool::DocPool;
use super::error::ServeError;
use super::inspect::{DocMetaReply, HighlightItemJson, PageWordsReply, SearchHit};
use super::security::{
    SecurityContext, require_api_auth, require_bearer_auth, security_headers_middleware,
};
use super::state::{Annotation, BroadcastMessage, StateStore};
use super::ui_assets;

/// Shared Axum router state.
#[derive(Clone)]
pub(crate) struct HttpState {
    /// Document coordinator.
    pub(crate) pool: DocPool,
    /// State store & SSE hub.
    pub(crate) store: StateStore,
    /// Security middleware & token store.
    pub(crate) security: SecurityContext,
    /// Active SSE subscriber counter (used by `--idle-exit`).
    pub(crate) sse_clients: Arc<AtomicUsize>,
    /// Last HTTP/MCP/SSE activity instant (used by `--idle-exit`).
    pub(crate) last_activity: Arc<Mutex<Instant>>,
}

impl HttpState {
    /// Records recent activity so `--idle-exit` resets its countdown.
    pub(crate) async fn touch(&self) {
        let mut guard = self.last_activity.lock().await;
        *guard = Instant::now();
    }
}

/// Builds the complete Axum router with strict layered security middleware. Each request to the
/// API and to the browser's sign-in resets the countdown of `--idle-exit`, after its credential
/// is checked.
///
/// # Errors
///
/// When the MCP service of `/mcp` does not start, so that no server announces an `mcp_url`
/// without it.
pub(crate) fn build_router(state: HttpState) -> Result<Router, Failure> {
    let security = state.security.clone();
    let activity = middleware::from_fn_with_state(state.clone(), record_activity);

    let api_protected = Router::new()
        .route("/api/events", get(events_sse))
        .route("/api/workspace/open", post(workspace_open))
        .route("/api/workspace/close", post(workspace_close))
        .route("/api/workspace/active", post(workspace_active))
        .route("/api/workspace/order", post(workspace_order))
        .route(
            "/api/workspace/recent/{doc_id}",
            delete(workspace_delete_recent),
        )
        .route("/api/workspace/folders", post(workspace_mount_folder))
        .route(
            "/api/workspace/folders/{folder_id}",
            delete(workspace_unmount_folder),
        )
        .route("/api/docs/{id}/meta", get(doc_meta))
        .route("/api/docs/{id}/pages/{page}", get(doc_page_png))
        .route("/api/docs/{id}/pages/{page}/words", get(doc_page_words))
        .route("/api/docs/{id}/highlights", post(doc_highlights))
        .route("/api/docs/{id}/search", get(doc_search))
        .route("/api/docs/{id}/download", get(doc_download))
        .route("/api/docs/{id}/export", get(doc_export))
        .route("/api/docs/{id}/state", post(doc_update_state))
        .route("/api/docs/{id}/annotations", post(doc_add_annotation))
        .route(
            "/api/docs/{id}/annotations/{ann_id}",
            delete(doc_delete_annotation),
        )
        .route("/api/docs/{id}/pin", post(doc_pin))
        .route("/api/docs/{id}/undo", post(doc_undo))
        .route("/api/docs/{id}/redo", post(doc_redo))
        .route("/api/docs/{id}/restore", post(doc_restore))
        .route("/api/docs/{id}/reload", post(doc_reload))
        .route_layer(activity.clone())
        .layer(middleware::from_fn_with_state(
            security.clone(),
            require_api_auth,
        ));

    let mcp_service = super::mcp_bridge::build_streamable_http_service(
        state.pool.clone(),
        security.allowed_hosts().to_vec(),
    )?;
    let bearer_only = Router::new()
        .route("/api/auth/bootstrap", post(auth_mint_bootstrap))
        .route_layer(activity.clone())
        .route_service("/mcp", mcp_service)
        .layer(middleware::from_fn_with_state(
            security.clone(),
            require_bearer_auth,
        ));

    let browser_sign_in = Router::new()
        .route("/api/auth/session", post(auth_exchange_session))
        .route("/api/auth/logout", post(auth_logout))
        .route_layer(activity);

    let public = Router::new()
        .route("/", get(ui_assets::serve_index))
        .route("/d", get(ui_assets::serve_index))
        .route("/d/", get(ui_assets::serve_index))
        .route("/d/{*path}", get(ui_assets::serve_index))
        .route("/favicon.svg", get(ui_assets::serve_favicon))
        .route("/favicon.ico", get(ui_assets::serve_favicon))
        .route("/assets/{*path}", get(ui_assets::serve_asset))
        .route("/api/health", get(health))
        .merge(browser_sign_in);

    Ok(Router::new()
        .merge(public)
        .merge(bearer_only)
        .merge(api_protected)
        .with_state(state)
        .layer(middleware::from_fn_with_state(
            security,
            security_headers_middleware,
        )))
}

/// Resets the countdown of `--idle-exit` and runs the request.
async fn record_activity(State(state): State<HttpState>, request: Request, next: Next) -> Response {
    state.touch().await;
    next.run(request).await
}

/// The reply `{"ok": true}` of a request that changes the workspace.
fn ok() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "ok": true }))
}

async fn health(State(state): State<HttpState>) -> Json<HealthReply> {
    Json(state.store.read(|app| HealthReply {
        ok: true,
        version: app.server.version.clone(),
        protocol_version: app.server.protocol_version,
        session: app.server.session.clone(),
        pid: app.server.pid,
    }))
}

#[derive(Deserialize)]
struct SessionExchangeReq {
    token: String,
}

async fn auth_exchange_session(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Json(body): Json<SessionExchangeReq>,
) -> Result<Response, ServeError> {
    let user_agent = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok());
    let is_https = super::security::is_https_request(&headers);
    let Some(cookie_val) = state
        .security
        .exchange_bootstrap(&body.token, user_agent, is_https)
    else {
        return Err(ServeError::Unauthorized(
            "invalid or expired bootstrap token".to_owned(),
        ));
    };
    Ok(with_cookie(&cookie_val))
}

/// The reply `{"ok": true}` that sets the cookie `cookie_val`.
fn with_cookie(cookie_val: &str) -> Response {
    let mut response = ok().into_response();
    if let Ok(hdr) = HeaderValue::from_str(cookie_val) {
        response.headers_mut().insert(header::SET_COOKIE, hdr);
    }
    response
}

async fn auth_logout(State(state): State<HttpState>, headers: HeaderMap) -> Response {
    let is_https = super::security::is_https_request(&headers);
    let cookie_val = state.security.logout_cookie(&headers, is_https);
    with_cookie(&cookie_val)
}

#[derive(Serialize)]
struct BootstrapReply {
    token: String,
}

async fn auth_mint_bootstrap(
    State(state): State<HttpState>,
) -> Result<Json<BootstrapReply>, ServeError> {
    let token = state
        .security
        .mint_bootstrap_token()
        .map_err(ServeError::Internal)?;
    Ok(Json(BootstrapReply { token }))
}

#[derive(Deserialize)]
struct EventsQuery {
    #[serde(rename = "lastEventId")]
    last_event_id: Option<u64>,
}

struct SseClientGuard {
    counter: Arc<AtomicUsize>,
}

impl Drop for SseClientGuard {
    fn drop(&mut self) {
        self.counter.fetch_sub(1, Ordering::SeqCst);
    }
}

async fn events_sse(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Query(query): Query<EventsQuery>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    // Subscribe BEFORE snapshotting/replaying so no patch is missed in the gap.
    let rx = state.store.subscribe();
    let requested_seq = headers
        .get("last-event-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok())
        .or(query.last_event_id);

    let (initial_events, last_sent_seq) = build_initial_sse_events(&state.store, requested_seq);
    state.sse_clients.fetch_add(1, Ordering::SeqCst);
    let guard = SseClientGuard {
        counter: state.sse_clients.clone(),
    };
    let stream = make_sse_stream(initial_events, last_sent_seq, rx, guard);
    Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(20))
            .text("keepalive"),
    )
}

fn build_initial_sse_events(store: &StateStore, last_event_id: Option<u64>) -> (Vec<Event>, u64) {
    if let Some(last_seq) = last_event_id
        && let Ok(patches) = store.patches_after(last_seq)
    {
        let mut out = Vec::with_capacity(patches.len());
        let mut high = last_seq;
        for patch in patches {
            high = high.max(patch.seq);
            out.push(patch_to_event(&patch));
        }
        return (out, high);
    }
    // Either fresh connection or HistoryError::Lost -> send full snapshot.
    let (seq, data) = store.snapshot_json();
    let ev = Event::default()
        .event("snapshot")
        .id(seq.to_string())
        .data(data);
    (vec![ev], seq)
}

fn make_sse_stream(
    initial: Vec<Event>,
    mut last_seq: u64,
    rx: tokio::sync::broadcast::Receiver<BroadcastMessage>,
    guard: SseClientGuard,
) -> impl Stream<Item = Result<Event, Infallible>> {
    let seed = tokio_stream::iter(initial.into_iter().map(Ok));
    let live = tokio_stream::StreamExt::filter_map(BroadcastStream::new(rx), move |item| {
        let _keep_alive = &guard;
        match item {
            Ok(BroadcastMessage::Patch(patch)) if patch.seq > last_seq => {
                last_seq = patch.seq;
                Some(Ok(patch_to_event(&patch)))
            }
            Ok(BroadcastMessage::Signal(signal)) => {
                let data = serde_json::to_string(&signal).unwrap_or_else(|_| "{}".to_owned());
                Some(Ok(Event::default().event("signal").data(data)))
            }
            _ => None,
        }
    });
    tokio_stream::StreamExt::chain(seed, live)
}

fn patch_to_event(patch: &super::state::SequencedPatch) -> Event {
    let data = serde_json::to_string(&patch.ops).unwrap_or_else(|_| "[]".to_owned());
    Event::default()
        .event("patch")
        .id(patch.seq.to_string())
        .data(data)
}

#[derive(Deserialize)]
struct OpenDocReq {
    path: Option<PathBuf>,
    doc_id: Option<String>,
    #[serde(default = "super::default_true")]
    focus: bool,
}

#[derive(Serialize)]
struct OpenDocReply {
    doc_id: String,
}

async fn workspace_open(
    State(state): State<HttpState>,
    Json(body): Json<OpenDocReq>,
) -> Result<Json<OpenDocReply>, ServeError> {
    let target = match (body.path, body.doc_id) {
        (Some(p), _) => p,
        (None, Some(id)) => state
            .pool
            .canonical_path_of(&id)
            .ok_or_else(|| ServeError::NotFound(format!("unknown doc_id {id}")))?,
        (None, None) => {
            return Err(ServeError::BadRequest(
                "either path or doc_id is required".to_owned(),
            ));
        }
    };
    let doc_id = state.pool.open_path(&target, body.focus).await?;
    Ok(Json(OpenDocReply { doc_id }))
}

#[derive(Deserialize)]
struct DocIdReq {
    doc_id: String,
}

async fn workspace_close(
    State(state): State<HttpState>,
    Json(body): Json<DocIdReq>,
) -> Result<Json<serde_json::Value>, ServeError> {
    if !state.pool.close_doc(&body.doc_id) {
        return Err(ServeError::NotFound("document not open".to_owned()));
    }
    Ok(ok())
}

async fn workspace_active(
    State(state): State<HttpState>,
    Json(body): Json<DocIdReq>,
) -> Result<Json<serde_json::Value>, ServeError> {
    state.pool.set_active(&body.doc_id)?;
    Ok(ok())
}

#[derive(Deserialize)]
struct TabOrderReq {
    tab_order: Vec<String>,
}

async fn workspace_order(
    State(state): State<HttpState>,
    Json(body): Json<TabOrderReq>,
) -> Json<serde_json::Value> {
    state.pool.reorder_tabs(&body.tab_order);
    ok()
}

async fn workspace_delete_recent(
    State(state): State<HttpState>,
    AxumPath(doc_id): AxumPath<String>,
) -> Result<Json<serde_json::Value>, ServeError> {
    if !state.pool.remove_recent(&doc_id) {
        return Err(ServeError::NotFound("recent entry not found".to_owned()));
    }
    Ok(ok())
}

#[derive(Deserialize)]
struct MountFolderReq {
    path: PathBuf,
}

#[derive(Serialize)]
struct MountFolderReply {
    folder_id: String,
}

async fn workspace_mount_folder(
    State(state): State<HttpState>,
    Json(body): Json<MountFolderReq>,
) -> Result<Json<MountFolderReply>, ServeError> {
    let folder_id = state.pool.mount_folder(&body.path)?;
    Ok(Json(MountFolderReply { folder_id }))
}

async fn workspace_unmount_folder(
    State(state): State<HttpState>,
    AxumPath(folder_id): AxumPath<String>,
) -> Result<Json<serde_json::Value>, ServeError> {
    if !state.pool.unmount_folder(&folder_id) {
        return Err(ServeError::NotFound("folder not mounted".to_owned()));
    }
    Ok(ok())
}

async fn doc_meta(
    State(state): State<HttpState>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<DocMetaReply>, ServeError> {
    Ok(Json(state.pool.doc_meta(&id).await?))
}

#[derive(Deserialize)]
struct PagePngQuery {
    dpi: Option<u32>,
    rev: Option<String>,
}

async fn doc_page_png(
    State(state): State<HttpState>,
    AxumPath((id, raw_page)): AxumPath<(String, String)>,
    Query(query): Query<PagePngQuery>,
) -> Result<Response, ServeError> {
    let page_num = parse_page_segment(&raw_page)?;
    let dpi = query.dpi.unwrap_or(144);
    let (rev, bytes) = state
        .pool
        .render_page_png(&id, page_num, dpi, query.rev.as_deref())
        .await?;
    Ok(png_response(&rev, bytes, query.rev.is_some()))
}

fn png_response(rev: &str, bytes: Vec<u8>, immutable: bool) -> Response {
    let mut response = (StatusCode::OK, bytes).into_response();
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static("image/png"));
    let cache_ctrl = if immutable {
        "private, max-age=31536000, immutable"
    } else {
        "private, no-cache"
    };
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static(cache_ctrl));
    if let Ok(etag) = HeaderValue::from_str(&format!("\"{rev}\"")) {
        response.headers_mut().insert(header::ETAG, etag);
    }
    response
}

/// The page number, from 1, of the path segment `raw`, with or without `.png`.
fn parse_page_segment(raw: &str) -> Result<usize, ServeError> {
    let trimmed = raw.strip_suffix(".png").unwrap_or(raw);
    (trimmed.parse::<usize>().ok())
        .filter(|n| *n >= 1)
        .ok_or_else(|| ServeError::BadRequest("invalid page number".to_owned()))
}

async fn doc_page_words(
    State(state): State<HttpState>,
    AxumPath((id, raw_page)): AxumPath<(String, String)>,
) -> Result<Json<PageWordsReply>, ServeError> {
    let page_num = parse_page_segment(&raw_page)?;
    Ok(Json(state.pool.page_words(&id, page_num).await?))
}

#[derive(Deserialize)]
struct HighlightsReq {
    #[serde(alias = "paths")]
    addresses: Vec<String>,
    kind: Option<String>,
}

async fn doc_highlights(
    State(state): State<HttpState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<HighlightsReq>,
) -> Result<Json<Vec<HighlightItemJson>>, ServeError> {
    let items = state
        .pool
        .resolve_highlights(&id, &body.addresses, body.kind.as_deref())
        .await?;
    Ok(Json(items))
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
}

async fn doc_search(
    State(state): State<HttpState>,
    AxumPath(id): AxumPath<String>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Vec<SearchHit>>, ServeError> {
    Ok(Json(state.pool.search_doc(&id, &query.q).await?))
}

async fn doc_download(
    State(state): State<HttpState>,
    AxumPath(id): AxumPath<String>,
) -> Result<Response, ServeError> {
    let (name, bytes) = state.pool.download_bytes(&id)?;
    Ok(attachment(
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        &name,
        bytes,
    ))
}

/// The reply that gives `bytes` of the media type `mime` as a file to save as `filename`.
fn attachment(mime: &'static str, filename: &str, bytes: Vec<u8>) -> Response {
    let mut response = (StatusCode::OK, bytes).into_response();
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
    let safe_name = filename.replace(['"', '\r', '\n'], "_");
    if let Ok(disp) = HeaderValue::from_str(&format!("attachment; filename=\"{safe_name}\"")) {
        response
            .headers_mut()
            .insert(header::CONTENT_DISPOSITION, disp);
    }
    response
}

#[derive(Deserialize)]
struct ExportQuery {
    format: String,
}

async fn doc_export(
    State(state): State<HttpState>,
    AxumPath(id): AxumPath<String>,
    Query(query): Query<ExportQuery>,
) -> Result<Response, ServeError> {
    let (mime, filename, bytes) = state.pool.export_doc(&id, &query.format).await?;
    Ok(attachment(mime, &filename, bytes))
}

#[derive(Deserialize)]
struct SelectionReq {
    page: usize,
    #[serde(default, alias = "paths")]
    addresses: Vec<String>,
    text_preview: Option<String>,
}

async fn doc_update_state(
    State(state): State<HttpState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<SelectionReq>,
) -> Result<Json<serde_json::Value>, ServeError> {
    (state.pool).update_selection(&id, body.page, body.addresses, body.text_preview)?;
    Ok(ok())
}

#[derive(Deserialize)]
struct AddAnnotationReq {
    #[serde(alias = "paths")]
    addresses: Vec<String>,
    note: String,
}

async fn doc_add_annotation(
    State(state): State<HttpState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<AddAnnotationReq>,
) -> Result<(StatusCode, Json<Annotation>), ServeError> {
    let ann = state.pool.add_annotation(&id, body.addresses, body.note)?;
    Ok((StatusCode::CREATED, Json(ann)))
}

async fn doc_delete_annotation(
    State(state): State<HttpState>,
    AxumPath((id, ann_id)): AxumPath<(String, String)>,
) -> Result<Json<serde_json::Value>, ServeError> {
    state.pool.delete_annotation(&id, &ann_id)?;
    Ok(ok())
}

#[derive(Deserialize)]
struct PinReq {
    rev: Option<String>,
}

async fn doc_pin(
    State(state): State<HttpState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<PinReq>,
) -> Result<Json<serde_json::Value>, ServeError> {
    state.pool.pin_rev(&id, body.rev).await?;
    Ok(ok())
}

#[derive(Serialize)]
struct RevisionReply {
    restored_rev: String,
}

async fn doc_undo(
    State(state): State<HttpState>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<RevisionReply>, ServeError> {
    let restored_rev = state.pool.undo_doc(&id).await?;
    Ok(Json(RevisionReply { restored_rev }))
}

async fn doc_redo(
    State(state): State<HttpState>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<RevisionReply>, ServeError> {
    let restored_rev = state.pool.redo_doc(&id).await?;
    Ok(Json(RevisionReply { restored_rev }))
}

#[derive(Deserialize)]
struct RestoreReq {
    rev: String,
}

async fn doc_restore(
    State(state): State<HttpState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<RestoreReq>,
) -> Result<Json<RevisionReply>, ServeError> {
    let restored_rev = state.pool.restore_rev(&id, &body.rev).await?;
    Ok(Json(RevisionReply { restored_rev }))
}

async fn doc_reload(
    State(state): State<HttpState>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<serde_json::Value>, ServeError> {
    state.pool.force_reload(&id).await?;
    Ok(ok())
}
