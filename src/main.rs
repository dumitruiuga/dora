mod collector;
mod docker;
mod model;

use axum::{
    extract::{Path, Query, State},
    http::{header, Request, StatusCode},
    middleware::{self, Next},
    response::{sse::{Event, Sse}, IntoResponse, Json},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::convert::Infallible;
use std::fs;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

use collector::{canonicalize_safe, Collector};
use docker::DockerClient;
use model::*;

#[derive(Clone)]
struct User {
    name: String,
    token: String,
    role: String,
}

fn parse_users(raw: &str) -> Vec<User> {
    let mut out = Vec::new();
    for entry in raw.split(',') {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        let parts: Vec<&str> = entry.split(':').collect();
        if parts.len() != 3 || parts[0].is_empty() || parts[1].is_empty() {
            continue;
        }
        let role = match parts[2].to_lowercase().as_str() {
            "admin" | "operator" | "viewer" => parts[2].to_lowercase(),
            _ => continue,
        };
        out.push(User {
            name: parts[0].to_string(),
            token: parts[1].to_string(),
            role,
        });
    }
    out
}

fn role_rank(role: &str) -> u8 {
    match role {
        "admin" => 3,
        "operator" => 2,
        "viewer" => 1,
        _ => 0,
    }
}

fn find_user<'a>(users: &'a [User], token: &str) -> Option<&'a User> {
    users.iter().find(|u| token_eq(token, &u.token))
}

fn is_admin_only(path: &str) -> bool {
    path == "/api/images/prune"
        || path == "/api/volumes/prune"
        || path == "/api/networks/prune"
        || path == "/api/containers/prune"
        || path == "/api/system/prune"
        || path == "/api/stacks/deploy"
        || path.starts_with("/api/images/") && path.ends_with("/prune")
        || path.starts_with("/api/stacks/") && (path.ends_with("/stop") || path.ends_with("/remove"))
}

fn can_write(role: &str, method: &str, path: &str) -> bool {
    if method == "GET" || method == "HEAD" {
        return true;
    }
    let rank = role_rank(role);
    if rank < 2 {
        return false;
    }
    if is_admin_only(path) && rank < 3 {
        return false;
    }
    true
}

#[derive(Clone)]
struct AppState {
    tx: tokio::sync::broadcast::Sender<Snapshot>,
    history: Arc<Mutex<VecDeque<HistoryPoint>>>,
    collector: Arc<Mutex<Collector>>,
    docker: Arc<Mutex<DockerClient>>,
    last_snapshot: Arc<Mutex<Option<Snapshot>>>,
    docker_cache: Arc<Mutex<Option<(DockerInfo, Vec<ContainerInfo>, Option<GpuInfo>)>>>,
    gpu_cache: Arc<Mutex<Option<GpuInfo>>>,
    gpu_stats: Arc<Mutex<GpuStats>>,
    users: Arc<Vec<User>>,
}

#[derive(Deserialize)]
struct FilesQuery {
    path: Option<String>,
}

#[derive(Deserialize)]
struct LogsQuery {
    tail: Option<u32>,
}

#[derive(Deserialize)]
struct LoginReq {
    token: String,
}

#[derive(Serialize)]
struct LoginResp {
    ok: bool,
    user: Option<String>,
    role: Option<String>,
}

#[derive(Serialize)]
struct MeResp {
    user: String,
    role: String,
}

fn token_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.bytes().zip(b.bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn cookie_token(req: &Request<axum::body::Body>) -> Option<String> {
    let header = req.headers().get(header::COOKIE)?.to_str().ok()?;
    for part in header.split(';') {
        let part = part.trim();
        if let Some(v) = part.strip_prefix("dora_token=") {
            return Some(v.to_string());
        }
    }
    None
}

async fn auth_middleware(
    State(state): State<AppState>,
    req: Request<axum::body::Body>,
    next: Next,
) -> axum::response::Response {
    if state.users.is_empty()
        || req.uri().path() == "/api/login"
        || req.uri().path() == "/api/logout"
        || req.uri().path() == "/healthz"
        || req.uri().path() == "/"
        || req.uri().path() == "/app.js"
        || req.uri().path() == "/app.css"
        || req.uri().path() == "/favicon.ico"
    {
        return next.run(req).await;
    }
    let token = cookie_token(&req).or_else(|| {
        req.headers()
            .get(header::AUTHORIZATION)
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "))
            .map(|s| s.to_string())
    });
    let Some(user) = token.and_then(|t| find_user(&state.users, &t)) else {
        return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"error": "unauthorized"}))).into_response();
    };
    if !can_write(&user.role, req.method().as_str(), req.uri().path()) {
        return (StatusCode::FORBIDDEN, Json(serde_json::json!({"error": "forbidden"}))).into_response();
    }
    next.run(req).await
}

async fn me_handler(State(state): State<AppState>, req: Request<axum::body::Body>) -> axum::response::Response {
    if state.users.is_empty() {
        return (StatusCode::OK, Json(MeResp { user: "anonymous".into(), role: "admin".into() })).into_response();
    }
    let token = cookie_token(&req).or_else(|| {
        req.headers()
            .get(header::AUTHORIZATION)
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "))
            .map(|s| s.to_string())
    });
    match token.and_then(|t| find_user(&state.users, &t)) {
        Some(u) => (StatusCode::OK, Json(MeResp { user: u.name.clone(), role: u.role.clone() })).into_response(),
        None => (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"error": "unauthorized"}))).into_response(),
    }
}

async fn login_handler(State(state): State<AppState>, Json(body): Json<LoginReq>) -> axum::response::Response {
    if state.users.is_empty() {
        return (StatusCode::OK, Json(LoginResp { ok: true, user: None, role: None })).into_response();
    }
    let Some(user) = find_user(&state.users, &body.token) else {
        return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"error": "invalid token"}))).into_response();
    };
    let mut resp = (StatusCode::OK, Json(LoginResp {
        ok: true,
        user: Some(user.name.clone()),
        role: Some(user.role.clone()),
    })).into_response();
    resp.headers_mut().insert(
        header::SET_COOKIE,
        format!(
            "dora_token={}; HttpOnly; SameSite=Strict; Max-Age=2592000; Path=/",
            body.token
        )
        .parse()
        .unwrap(),
    );
    resp
}

async fn logout_handler() -> axum::response::Response {
    let mut resp = (StatusCode::OK, Json(LoginResp { ok: true, user: None, role: None })).into_response();
    resp.headers_mut().insert(
        header::SET_COOKIE,
        "dora_token=; HttpOnly; SameSite=Strict; Max-Age=0; Path=/".parse().unwrap(),
    );
    resp
}

async fn index() -> axum::response::Response {
    axum::response::Response::builder()
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(include_str!("../static/index.html").into())
        .unwrap()
}

async fn favicon() -> axum::response::Response {
    axum::response::Response::builder()
        .header(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")
        .body("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 32 32\"><circle cx=\"16\" cy=\"16\" r=\"14\" fill=\"none\" stroke=\"#2ea6ff\" stroke-width=\"3\"/><circle cx=\"16\" cy=\"16\" r=\"5\" fill=\"#22c55e\"/></svg>".into())
        .unwrap()
}

async fn app_js() -> axum::response::Response {
    axum::response::Response::builder()
        .header(header::CONTENT_TYPE, "text/javascript; charset=utf-8")
        .body(include_str!("../static/app.js").into())
        .unwrap()
}

async fn app_css() -> axum::response::Response {
    axum::response::Response::builder()
        .header(header::CONTENT_TYPE, "text/css; charset=utf-8")
        .body(include_str!("../static/app.css").into())
        .unwrap()
}

async fn healthz(State(state): State<AppState>) -> impl IntoResponse {
    let has = state.last_snapshot.lock().unwrap().is_some();
    if has {
        (StatusCode::OK, "ok").into_response()
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, "warming up").into_response()
    }
}

async fn snapshot_handler(State(state): State<AppState>) -> impl IntoResponse {
    if let Some(snap) = state.last_snapshot.lock().unwrap().clone() {
        return (StatusCode::OK, axum::Json(snap));
    }
    let (docker_info, containers) = {
        let cached = state.docker_cache.lock().unwrap().clone();
        match cached {
            Some((info, conts, _)) => (info, conts),
            None => (DockerInfo::default(), Vec::new()),
        }
    };
    let gpu = state.gpu_cache.lock().unwrap().clone();
    let gpu_stats = state.gpu_stats.lock().unwrap().clone();
    let history: Vec<HistoryPoint> = state.history.lock().unwrap().iter().cloned().collect();
    (StatusCode::OK, axum::Json(Snapshot {
        ts: collector::now(),
        host: None,
        gpu,
        gpu_stats,
        docker: docker_info,
        containers,
        history,
    }))
}

async fn stream_handler(State(state): State<AppState>) -> Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>> {
    let rx = state.tx.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|msg| {
        let snap = msg.ok()?;
        Some(Event::default().data(serde_json::to_string(&snap).unwrap()))
    }).map(|event| Ok::<_, Infallible>(event));
    Sse::new(stream).keep_alive(axum::response::sse::KeepAlive::new().interval(Duration::from_secs(15)))
}

async fn files_handler(Query(q): Query<FilesQuery>) -> impl IntoResponse {
    let requested = q.path.unwrap_or_else(|| "/".to_string());
    let Some(canon) = canonicalize_safe(&requested) else {
        return (StatusCode::BAD_REQUEST, axum::Json(FilesResponse {
            path: requested,
            parent: None,
            entries: vec![],
            error: Some("forbidden or nonexistent path".into()),
        }));
    };
    if !canon.is_dir() {
        return (StatusCode::BAD_REQUEST, axum::Json(FilesResponse {
            path: canon.to_string_lossy().to_string(),
            parent: None,
            entries: vec![],
            error: Some("not a directory".into()),
        }));
    }
    let mut entries = Vec::new();
    if let Ok(rd) = fs::read_dir(&canon) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let meta = e.metadata();
            let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
            let modified = match &meta {
                Ok(m) => m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64),
                Err(_) => None,
            };
            entries.push(FileEntry {
                path: e.path().to_string_lossy().to_string(),
                name,
                is_dir,
                size,
                modified,
            });
        }
    }
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    let parent = canon.parent().map(|p| p.to_string_lossy().to_string());
    (StatusCode::OK, axum::Json(FilesResponse {
        path: canon.to_string_lossy().to_string(),
        parent,
        entries,
        error: None,
    }))
}

fn docker_err(e: String) -> axum::response::Response {
    (StatusCode::BAD_GATEWAY, Json(serde_json::json!({"error": e}))).into_response()
}

async fn container_action(State(state): State<AppState>, Path((id, action)): Path<(String, String)>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.container_action(&id, &action) {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn container_inspect(State(state): State<AppState>, Path(id): Path<String>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.inspect_container(&id) {
        Some(d) => (StatusCode::OK, axum::Json(d)).into_response(),
        None => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

async fn container_logs(State(state): State<AppState>, Path(id): Path<String>, Query(q): Query<LogsQuery>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.container_logs(&id, q.tail.unwrap_or(100)) {
        Some(text) => axum::response::Response::builder()
            .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
            .body(axum::body::Body::from(text))
            .unwrap(),
        None => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

async fn container_exec(State(state): State<AppState>, Path(id): Path<String>, Json(body): Json<ExecReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.exec(&id, &body) {
        Ok(text) => axum::response::Response::builder()
            .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
            .body(axum::body::Body::from(text))
            .unwrap(),
        Err(e) => docker_err(e),
    }
}

async fn create_container(State(state): State<AppState>, Json(body): Json<CreateContainerReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.create_container(&body) {
        Ok(id) => (StatusCode::CREATED, axum::Json(serde_json::json!({"id": id}))).into_response(),
        Err(e) => docker_err(e),
    }
}

async fn pull_image(State(state): State<AppState>, Query(q): Query<std::collections::HashMap<String, String>>) -> axum::response::Response {
    let image = q.get("image").map(|s| s.as_str()).unwrap_or("");
    let docker = state.docker.lock().unwrap();
    match docker.pull_image(image) {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn rename_container(State(state): State<AppState>, Path(id): Path<String>, Json(body): Json<RenameContainerReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.rename_container(&id, &body) {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn inspect_image(State(state): State<AppState>, Path(id): Path<String>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.inspect_image(&id) {
        Some(d) => (StatusCode::OK, axum::Json(d)).into_response(),
        None => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

async fn prune_images(State(state): State<AppState>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.prune_images() {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn prune_volumes(State(state): State<AppState>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.prune_volumes() {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn prune_networks(State(state): State<AppState>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.prune_networks() {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn list_images(State(state): State<AppState>) -> impl IntoResponse {
    let docker = state.docker.lock().unwrap();
    axum::Json(docker.images())
}

async fn image_action(State(state): State<AppState>, Path((id, action)): Path<(String, String)>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.image_action(&id, &action) {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn create_image(State(state): State<AppState>, Json(body): Json<CreateImageReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.create_image(&body) {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn build_image(State(state): State<AppState>, Json(body): Json<BuildImageReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.build_image(&body) {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn list_volumes(State(state): State<AppState>) -> impl IntoResponse {
    let docker = state.docker.lock().unwrap();
    axum::Json(docker.volumes())
}

async fn create_volume(State(state): State<AppState>, Json(body): Json<CreateVolumeReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.create_volume(&body) {
        Ok(()) => (StatusCode::CREATED, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn remove_volume(State(state): State<AppState>, Path(name): Path<String>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.remove_volume(&name) {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn list_networks(State(state): State<AppState>) -> impl IntoResponse {
    let docker = state.docker.lock().unwrap();
    axum::Json(docker.networks())
}

async fn create_network(State(state): State<AppState>, Json(body): Json<CreateNetworkReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.create_network(&body) {
        Ok(()) => (StatusCode::CREATED, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn remove_network(State(state): State<AppState>, Path(id): Path<String>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.remove_network(&id) {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn list_stacks(State(state): State<AppState>) -> impl IntoResponse {
    let docker = state.docker.lock().unwrap();
    axum::Json(docker.stacks())
}

async fn stack_yaml(State(state): State<AppState>, Path(name): Path<String>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.stack_yaml(&name) {
        Some(yaml) => (StatusCode::OK, axum::Json(serde_json::json!({"name": name, "yaml": yaml}))).into_response(),
        None => (StatusCode::NOT_FOUND, "stack not found").into_response(),
    }
}

async fn validate_stack(State(state): State<AppState>, Json(body): Json<StackValidateReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    let resp = docker.validate_stack(&body);
    let status = if resp.ok { StatusCode::OK } else { StatusCode::BAD_REQUEST };
    (status, axum::Json(resp)).into_response()
}

async fn deploy_stack(State(state): State<AppState>, Json(body): Json<StackDeployReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.deploy_stack(&body) {
        Ok(ids) => (StatusCode::CREATED, axum::Json(serde_json::json!({"created": ids}))).into_response(),
        Err(e) => docker_err(e),
    }
}

async fn container_top(State(state): State<AppState>, Path(id): Path<String>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.container_top(&id) {
        Some(rows) => (StatusCode::OK, axum::Json(rows)).into_response(),
        None => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

async fn container_stats(State(state): State<AppState>, Path(id): Path<String>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.container_stats(&id) {
        Some(v) => (StatusCode::OK, axum::Json(v)).into_response(),
        None => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

async fn update_container(State(state): State<AppState>, Path(id): Path<String>, Json(body): Json<UpdateContainerReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.update_container(&id, &body) {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn duplicate_container(State(state): State<AppState>, Path(id): Path<String>, Json(body): Json<DuplicateReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.duplicate_container(&id, &body) {
        Ok(new_id) => (StatusCode::CREATED, axum::Json(serde_json::json!({"id": new_id}))).into_response(),
        Err(e) => docker_err(e),
    }
}

async fn prune_containers(State(state): State<AppState>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.prune_containers() {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn image_history(State(state): State<AppState>, Path(id): Path<String>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.image_history(&id) {
        Some(rows) => (StatusCode::OK, axum::Json(rows)).into_response(),
        None => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

async fn push_image(State(state): State<AppState>, Path(id): Path<String>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.push_image(&id) {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn tag_image(State(state): State<AppState>, Path(id): Path<String>, Json(body): Json<TagReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.tag_image(&id, &body) {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn commit_container(State(state): State<AppState>, Path(id): Path<String>, Json(body): Json<CommitReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.commit_container(&id, &body) {
        Ok(image_id) => (StatusCode::CREATED, axum::Json(serde_json::json!({"id": image_id}))).into_response(),
        Err(e) => docker_err(e),
    }
}

async fn inspect_volume(State(state): State<AppState>, Path(name): Path<String>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.inspect_volume(&name) {
        Some(d) => (StatusCode::OK, axum::Json(d)).into_response(),
        None => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

async fn inspect_network(State(state): State<AppState>, Path(id): Path<String>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.inspect_network(&id) {
        Some(d) => (StatusCode::OK, axum::Json(d)).into_response(),
        None => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

async fn connect_network(State(state): State<AppState>, Path(network): Path<String>, Json(body): Json<ConnectReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.connect_network(&network, &body) {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn disconnect_network(State(state): State<AppState>, Path((network, container)): Path<(String, String)>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.disconnect_network(&network, &container) {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

#[derive(Deserialize)]
struct EventsQuery {
    since: Option<u64>,
}

async fn events_handler(State(state): State<AppState>, Query(q): Query<EventsQuery>) -> impl IntoResponse {
    let docker = state.docker.lock().unwrap();
    axum::Json(docker.events(q.since))
}

async fn disk_usage(State(state): State<AppState>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.disk_usage() {
        Some(d) => (StatusCode::OK, axum::Json(d)).into_response(),
        None => (StatusCode::BAD_GATEWAY, "unavailable").into_response(),
    }
}

async fn prune_system(State(state): State<AppState>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.prune_system() {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

#[derive(Deserialize)]
struct SearchQuery {
    query: Option<String>,
}

async fn search_registry(State(state): State<AppState>, Query(q): Query<SearchQuery>) -> impl IntoResponse {
    let docker = state.docker.lock().unwrap();
    let query = q.query.unwrap_or_default();
    axum::Json(docker.search_registry(&query))
}

async fn stack_action(State(state): State<AppState>, Path((name, action)): Path<(String, String)>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.stack_action(&name, &action) {
        Ok(()) => (StatusCode::OK, "ok").into_response(),
        Err(e) => docker_err(e),
    }
}

async fn backup_container(State(state): State<AppState>, Path(id): Path<String>, Json(body): Json<BackupReq>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.backup_container(&id, &body) {
        Ok(info) => (StatusCode::CREATED, axum::Json(info)).into_response(),
        Err(e) => docker_err(e),
    }
}

async fn restore_backup(State(state): State<AppState>, Json(body): Json<BackupInfo>) -> axum::response::Response {
    let docker = state.docker.lock().unwrap();
    match docker.restore_backup(&body, &RestoreReq { name: None }) {
        Ok(new_id) => (StatusCode::CREATED, axum::Json(serde_json::json!({"id": new_id}))).into_response(),
        Err(e) => docker_err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_users_accepts_valid_entries() {
        let users = parse_users("alice:tok1:admin,bob:tok2:viewer");
        assert_eq!(users.len(), 2);
        assert_eq!(users[0].name, "alice");
        assert_eq!(users[0].role, "admin");
        assert_eq!(users[1].role, "viewer");
    }

    #[test]
    fn parse_users_skips_bad_entries() {
        let users = parse_users("bad,carol:tok:superuser,,dave:tok:operator");
        assert_eq!(users.len(), 1);
        assert_eq!(users[0].name, "dave");
    }

    #[test]
    fn viewer_can_read_but_not_write() {
        assert!(can_write("viewer", "GET", "/api/snapshot"));
        assert!(!can_write("viewer", "POST", "/api/containers"));
    }

    #[test]
    fn operator_writes_but_not_prune() {
        assert!(can_write("operator", "POST", "/api/containers"));
        assert!(!can_write("operator", "POST", "/api/volumes/prune"));
        assert!(can_write("admin", "POST", "/api/volumes/prune"));
    }
}

#[tokio::main]
async fn main() {
    let (tx, _) = tokio::sync::broadcast::channel::<Snapshot>(16);
    let mut users = parse_users(&std::env::var("DORA_USERS").unwrap_or_default());
    if users.is_empty() {
        if let Ok(t) = std::env::var("DORA_TOKEN") {
            if !t.is_empty() {
                users.push(User { name: "admin".into(), token: t, role: "admin".into() });
            }
        }
    }
    let users = Arc::new(users);
    let state = AppState {
        tx: tx.clone(),
        history: Arc::new(Mutex::new(VecDeque::new())),
        collector: Arc::new(Mutex::new(Collector::new())),
        docker: Arc::new(Mutex::new(DockerClient::new())),
        last_snapshot: Arc::new(Mutex::new(None)),
        docker_cache: Arc::new(Mutex::new(None)),
        gpu_cache: Arc::new(Mutex::new(None)),
        gpu_stats: Arc::new(Mutex::new(GpuStats::default())),
        users: users.clone(),
    };
    if users.is_empty() {
        eprintln!("WARNING: no DORA_USERS / DORA_TOKEN set — authentication is disabled.");
    } else {
        eprintln!("auth: {} user(s) configured", users.len());
    }

    let host_interval = std::env::var("HOST_INTERVAL_SECS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(1);
    let docker_interval = std::env::var("DOCKER_INTERVAL_SECS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(15);
    let gpu_interval = std::env::var("GPU_INTERVAL_SECS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(5);

    {
        let state = state.clone();
        tokio::spawn(async move {
            loop {
                let (docker_info, containers) = {
                    let cached = state.docker_cache.lock().unwrap().clone();
                    match cached {
                        Some((info, conts, _)) => (info, conts),
                        None => (DockerInfo::default(), Vec::new()),
                    }
                };
                let gpu = state.gpu_cache.lock().unwrap().clone();
                let gpu_stats = state.gpu_stats.lock().unwrap().clone();
                let host = {
                    let mut c = state.collector.lock().unwrap();
                    c.collect()
                };
                let history: Vec<HistoryPoint> = {
                    let mut hist = state.history.lock().unwrap();
                    hist.push_back(HistoryPoint {
                        ts: host.ts,
                        cpu: host.cpu.total,
                        mem_pct: host.mem.percent,
                        rx_bps: host.net.iter().map(|n| n.rx_bps).sum(),
                        tx_bps: host.net.iter().map(|n| n.tx_bps).sum(),
                        gpu_temp: gpu.as_ref().and_then(|g| g.temp_c),
                        gpu_util: gpu.as_ref().and_then(|g| g.util_pct),
                        gpu_mem_pct: gpu.as_ref().and_then(|g| g.mem_used_mib.and_then(|u| g.mem_total_mib.map(|t| if t > 0.0 { u / t * 100.0 } else { 0.0 }))),
                    });
                    while hist.len() > 360 {
                        hist.pop_front();
                    }
                    hist.iter().cloned().collect()
                };
                let snap = Snapshot {
                    ts: host.ts,
                    host: Some(host),
                    gpu,
                    gpu_stats,
                    docker: docker_info,
                    containers,
                    history,
                };
                let _ = state.tx.send(snap.clone());
                *state.last_snapshot.lock().unwrap() = Some(snap);
                tokio::time::sleep(Duration::from_secs(host_interval)).await;
            }
        });
    }

    {
        let state = state.clone();
        tokio::spawn(async move {
            loop {
                let result = {
                    let docker = state.docker.lock().unwrap();
                    (docker.info(), docker.containers(), docker.gpu())
                };
                *state.docker_cache.lock().unwrap() = Some(result);
                tokio::time::sleep(Duration::from_secs(docker_interval)).await;
            }
        });
    }

    {
        let state = state.clone();
        tokio::spawn(async move {
            loop {
                let gpu = {
                    let docker = state.docker.lock().unwrap();
                    docker.gpu()
                };
                if let Some(g) = &gpu {
                    let mut stats = state.gpu_stats.lock().unwrap();
                    stats.samples += 1;
                    if let Some(t) = g.temp_c {
                        stats.temp_min = Some(stats.temp_min.map(|m| m.min(t)).unwrap_or(t));
                        stats.temp_max = Some(stats.temp_max.map(|m| m.max(t)).unwrap_or(t));
                    }
                    if let Some(u) = g.util_pct {
                        stats.util_min = Some(stats.util_min.map(|m| m.min(u)).unwrap_or(u));
                        stats.util_max = Some(stats.util_max.map(|m| m.max(u)).unwrap_or(u));
                    }
                    if let (Some(u), Some(t)) = (g.mem_used_mib, g.mem_total_mib) {
                        if t > 0.0 {
                            let pct = u / t * 100.0;
                            stats.mem_min_pct = Some(stats.mem_min_pct.map(|m| m.min(pct)).unwrap_or(pct));
                            stats.mem_max_pct = Some(stats.mem_max_pct.map(|m| m.max(pct)).unwrap_or(pct));
                        }
                    }
                }
                *state.gpu_cache.lock().unwrap() = gpu;
                tokio::time::sleep(Duration::from_secs(gpu_interval)).await;
            }
        });
    }

    let app = Router::new()
        .route("/", get(index))
        .route("/healthz", get(healthz))
        .route("/app.js", get(app_js))
        .route("/app.css", get(app_css))
        .route("/favicon.ico", get(favicon))
        .route("/api/login", post(login_handler))
        .route("/api/logout", post(logout_handler))
        .route("/api/me", get(me_handler))
        .route("/api/snapshot", get(snapshot_handler))
        .route("/api/stream", get(stream_handler))
        .route("/api/files", get(files_handler))
        .route("/api/containers/{id}/{action}", post(container_action))
        .route("/api/containers/{id}", get(container_inspect))
        .route("/api/containers/{id}/logs", get(container_logs))
        .route("/api/containers/{id}/exec", post(container_exec))
        .route("/api/containers/{id}/rename", post(rename_container))
        .route("/api/containers/{id}/top", get(container_top))
        .route("/api/containers/{id}/stats", get(container_stats))
        .route("/api/containers/{id}/update", post(update_container))
        .route("/api/containers/{id}/duplicate", post(duplicate_container))
        .route("/api/containers/{id}/commit", post(commit_container))
        .route("/api/containers/prune", post(prune_containers))
        .route("/api/containers", post(create_container))
        .route("/api/images/pull", post(pull_image))
        .route("/api/images", get(list_images))
        .route("/api/images/prune", post(prune_images))
        .route("/api/images/{id}", get(inspect_image))
        .route("/api/images/{id}/history", get(image_history))
        .route("/api/images/{id}/push", post(push_image))
        .route("/api/images/{id}/tag", post(tag_image))
        .route("/api/images/{id}/{action}", post(image_action))
        .route("/api/images/create", post(create_image))
        .route("/api/images/build", post(build_image))
        .route("/api/volumes", get(list_volumes))
        .route("/api/volumes", post(create_volume))
        .route("/api/volumes/prune", post(prune_volumes))
        .route("/api/volumes/{name}", post(remove_volume))
        .route("/api/volumes/{name}/inspect", get(inspect_volume))
        .route("/api/networks", get(list_networks))
        .route("/api/networks", post(create_network))
        .route("/api/networks/prune", post(prune_networks))
        .route("/api/networks/{id}", post(remove_network))
        .route("/api/networks/{id}/inspect", get(inspect_network))
        .route("/api/networks/{network}/connect", post(connect_network))
        .route("/api/networks/{network}/disconnect/{container}", post(disconnect_network))
        .route("/api/events", get(events_handler))
        .route("/api/system/df", get(disk_usage))
        .route("/api/system/prune", post(prune_system))
        .route("/api/registry/search", get(search_registry))
        .route("/api/stacks", get(list_stacks))
        .route("/api/stacks/validate", post(validate_stack))
        .route("/api/stacks/deploy", post(deploy_stack))
        .route("/api/stacks/{name}/yaml", get(stack_yaml))
        .route("/api/stacks/{name}/{action}", post(stack_action))
        .route("/api/containers/{id}/backup", post(backup_container))
        .route("/api/backups/restore", post(restore_backup))
        .layer(middleware::from_fn_with_state(state.clone(), auth_middleware))
        .with_state(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8888".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .expect("cannot listen on port");
    println!("dora listening on 0.0.0.0:{}", port);
    axum::serve(listener, app).await.unwrap();
}
