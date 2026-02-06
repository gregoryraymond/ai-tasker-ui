use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
};

use axum::{
    extract::{Path as AxPath, Query, State},
    http::StatusCode,
    routing::{get, post, put},
    Json, Router,
};
use serde::Deserialize;
use shared::{
    ChatMessage, ChatRole, CreateMcpServerRequest, CreateProjectRequest, CreateSessionRequest,
    ExecCommandRequest, ExecCommandResponse, GitBranchesResponse, GitCheckoutRequest,
    GitCommitRequest, GitStageRequest, GitStatusResponse, HealthResponse, ListFilesResponse,
    McpServer, Project, ReadFileResponse, SendMessageRequest, Session, ToolsSettings,
    UpdateMcpServerRequest, UpdateProjectRequest, WriteFileRequest,
};
use tokio::{process::Command, sync::RwLock};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing::Level;
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    data: Arc<RwLock<AppData>>,
    projects_root: PathBuf,
}

struct AppData {
    projects: HashMap<Uuid, Project>,
    sessions: HashMap<Uuid, Session>,
    messages: HashMap<Uuid, Vec<ChatMessage>>,
    tools: ToolsSettings,
    mcp_servers: HashMap<Uuid, McpServer>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::builder()
                .with_default_directive(Level::INFO.into())
                .from_env_lossy(),
        )
        .init();

    let projects_root = std::env::var("PROJECTS_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let state = AppState {
        data: Arc::new(RwLock::new(AppData {
            projects: HashMap::new(),
            sessions: HashMap::new(),
            messages: HashMap::new(),
            tools: ToolsSettings {
                items: default_tools(),
            },
            mcp_servers: HashMap::new(),
        })),
        projects_root,
    };

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/projects", get(list_projects).post(create_project))
        .route(
            "/api/projects/:project_id",
            put(update_project).delete(delete_project),
        )
        .route(
            "/api/projects/:project_id/sessions",
            get(list_sessions).post(create_session),
        )
        .route(
            "/api/sessions/:session_id/messages",
            get(list_messages).post(send_message),
        )
        .route(
            "/api/projects/:project_id/files",
            get(list_files).post(write_file),
        )
        .route("/api/projects/:project_id/file", get(read_file))
        .route("/api/projects/:project_id/git/status", get(git_status))
        .route("/api/projects/:project_id/git/branches", get(git_branches))
        .route("/api/projects/:project_id/git/stage", post(git_stage))
        .route("/api/projects/:project_id/git/commit", post(git_commit))
        .route("/api/projects/:project_id/git/checkout", post(git_checkout))
        .route("/api/settings/tools", get(get_tools).put(put_tools))
        .route("/api/mcp/servers", get(list_mcp).post(create_mcp))
        .route(
            "/api/mcp/servers/:server_id",
            put(update_mcp).delete(delete_mcp),
        )
        .route("/api/terminal/execute", post(exec_command))
        .with_state(state)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:4000").await?;
    tracing::info!("server listening on http://0.0.0.0:4000");
    axum::serve(listener, app).await?;
    Ok(())
}

fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn default_tools() -> Vec<shared::ToolSetting> {
    [
        "read_files",
        "write_files",
        "run_commands",
        "network",
        "git",
        "kubernetes",
        "docker",
    ]
    .into_iter()
    .map(|tool| shared::ToolSetting {
        tool: tool.to_string(),
        enabled: false,
    })
    .collect()
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { ok: true })
}

async fn list_projects(State(state): State<AppState>) -> Json<Vec<Project>> {
    let data = state.data.read().await;
    let mut projects: Vec<Project> = data.projects.values().cloned().collect();
    projects.sort_by_key(|p| p.updated_at_ms);
    projects.reverse();
    Json(projects)
}

async fn create_project(
    State(state): State<AppState>,
    Json(req): Json<CreateProjectRequest>,
) -> Result<Json<Project>, (StatusCode, String)> {
    let root_path = resolve_project_path(&state.projects_root, &req.root_path)?;

    let now = now_ms();
    let project = Project {
        id: Uuid::new_v4(),
        name: req.name,
        root_path: root_path.to_string_lossy().to_string(),
        cli: req.cli,
        created_at_ms: now,
        updated_at_ms: now,
    };

    let mut data = state.data.write().await;
    data.projects.insert(project.id, project.clone());
    Ok(Json(project))
}

async fn update_project(
    State(state): State<AppState>,
    AxPath(project_id): AxPath<Uuid>,
    Json(req): Json<UpdateProjectRequest>,
) -> Result<Json<Project>, (StatusCode, String)> {
    let mut data = state.data.write().await;
    let project = data
        .projects
        .get_mut(&project_id)
        .ok_or((StatusCode::NOT_FOUND, "project not found".to_string()))?;

    if let Some(name) = req.name {
        project.name = name;
    }
    if let Some(cli) = req.cli {
        project.cli = cli;
    }
    if let Some(root_path) = req.root_path {
        let resolved = resolve_project_path(&state.projects_root, &root_path)?;
        project.root_path = resolved.to_string_lossy().to_string();
    }

    project.updated_at_ms = now_ms();
    Ok(Json(project.clone()))
}

async fn delete_project(
    State(state): State<AppState>,
    AxPath(project_id): AxPath<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let mut data = state.data.write().await;
    data.projects
        .remove(&project_id)
        .ok_or((StatusCode::NOT_FOUND, "project not found".to_string()))?;

    let removed_sessions = data
        .sessions
        .iter()
        .filter_map(|(id, s)| (s.project_id == project_id).then_some(*id))
        .collect::<std::collections::HashSet<_>>();
    data.sessions.retain(|id, _| !removed_sessions.contains(id));
    for session_id in removed_sessions {
        data.messages.remove(&session_id);
    }

    Ok(StatusCode::NO_CONTENT)
}

async fn list_sessions(
    State(state): State<AppState>,
    AxPath(project_id): AxPath<Uuid>,
) -> Result<Json<Vec<Session>>, (StatusCode, String)> {
    let data = state.data.read().await;
    if !data.projects.contains_key(&project_id) {
        return Err((StatusCode::NOT_FOUND, "project not found".to_string()));
    }
    let mut sessions: Vec<Session> = data
        .sessions
        .values()
        .filter(|s| s.project_id == project_id)
        .cloned()
        .collect();
    sessions.sort_by_key(|s| s.updated_at_ms);
    sessions.reverse();
    Ok(Json(sessions))
}

async fn create_session(
    State(state): State<AppState>,
    AxPath(project_id): AxPath<Uuid>,
    Json(req): Json<CreateSessionRequest>,
) -> Result<Json<Session>, (StatusCode, String)> {
    let now = now_ms();
    let mut data = state.data.write().await;
    if !data.projects.contains_key(&project_id) {
        return Err((StatusCode::NOT_FOUND, "project not found".to_string()));
    }
    let session = Session {
        id: Uuid::new_v4(),
        project_id,
        title: req.title,
        created_at_ms: now,
        updated_at_ms: now,
    };
    data.sessions.insert(session.id, session.clone());
    data.messages.insert(session.id, Vec::new());
    Ok(Json(session))
}

async fn list_messages(
    State(state): State<AppState>,
    AxPath(session_id): AxPath<Uuid>,
) -> Result<Json<Vec<ChatMessage>>, (StatusCode, String)> {
    let data = state.data.read().await;
    if !data.sessions.contains_key(&session_id) {
        return Err((StatusCode::NOT_FOUND, "session not found".to_string()));
    }
    Ok(Json(
        data.messages
            .get(&session_id)
            .cloned()
            .unwrap_or_default(),
    ))
}

async fn send_message(
    State(state): State<AppState>,
    AxPath(session_id): AxPath<Uuid>,
    Json(req): Json<SendMessageRequest>,
) -> Result<Json<Vec<ChatMessage>>, (StatusCode, String)> {
    let mut data = state.data.write().await;
    if !data.sessions.contains_key(&session_id) {
        return Err((StatusCode::NOT_FOUND, "session not found".to_string()));
    }

    let now = now_ms();
    let user_msg = ChatMessage {
        id: Uuid::new_v4(),
        session_id,
        role: ChatRole::User,
        content: req.content,
        created_at_ms: now,
    };

    let assistant_msg = ChatMessage {
        id: Uuid::new_v4(),
        session_id,
        role: ChatRole::Assistant,
        content: "(stub) server received your message. wire this to CLI/runner next.".to_string(),
        created_at_ms: now_ms(),
    };

    {
        let messages = data.messages.entry(session_id).or_default();
        messages.push(user_msg);
        messages.push(assistant_msg);
    }

    if let Some(session) = data.sessions.get_mut(&session_id) {
        session.updated_at_ms = now_ms();
    }

    Ok(Json(
        data.messages.get(&session_id).cloned().unwrap_or_default(),
    ))
}

#[derive(Debug, Deserialize)]
struct FilesQuery {
    path: Option<String>,
}

async fn list_files(
    State(state): State<AppState>,
    AxPath(project_id): AxPath<Uuid>,
    Query(q): Query<FilesQuery>,
) -> Result<Json<ListFilesResponse>, (StatusCode, String)> {
    let project_root = project_root_path(&state, project_id).await?;
    let rel = q.path.unwrap_or_else(|| "".to_string());
    let dir_path = resolve_child_path(&project_root, &rel)?;

    let mut entries = Vec::new();
    let mut rd = tokio::fs::read_dir(&dir_path)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    while let Some(entry) = rd
        .next_entry()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    {
        let meta = entry
            .metadata()
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        let is_dir = meta.is_dir();
        let name = entry.file_name().to_string_lossy().to_string();
        let rel_path = Path::new(&rel).join(&name);
        entries.push(shared::FileEntry {
            name,
            path: rel_path.to_string_lossy().replace('\\', "/"),
            is_dir,
        });
    }
    entries.sort_by(|a, b| {
        match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        }
    });

    Ok(Json(ListFilesResponse { entries }))
}

#[derive(Debug, Deserialize)]
struct FileQuery {
    path: String,
}

async fn read_file(
    State(state): State<AppState>,
    AxPath(project_id): AxPath<Uuid>,
    Query(q): Query<FileQuery>,
) -> Result<Json<ReadFileResponse>, (StatusCode, String)> {
    let project_root = project_root_path(&state, project_id).await?;
    let file_path = resolve_child_path(&project_root, &q.path)?;
    let content = tokio::fs::read_to_string(&file_path)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(ReadFileResponse {
        path: q.path,
        content,
    }))
}

async fn write_file(
    State(state): State<AppState>,
    AxPath(project_id): AxPath<Uuid>,
    Json(req): Json<WriteFileRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let project_root = project_root_path(&state, project_id).await?;
    let file_path = resolve_child_path(&project_root, &req.path)?;

    if let Some(parent) = file_path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    }
    tokio::fs::write(&file_path, req.content)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn git_status(
    State(state): State<AppState>,
    AxPath(project_id): AxPath<Uuid>,
) -> Result<Json<GitStatusResponse>, (StatusCode, String)> {
    let project_root = project_root_path(&state, project_id).await?;
    let out = run_git(&project_root, ["status", "--porcelain=v1"]).await?;
    Ok(Json(GitStatusResponse { porcelain: out }))
}

async fn git_branches(
    State(state): State<AppState>,
    AxPath(project_id): AxPath<Uuid>,
) -> Result<Json<GitBranchesResponse>, (StatusCode, String)> {
    let project_root = project_root_path(&state, project_id).await?;
    let branches_out = run_git(&project_root, ["branch", "--list"]).await?;
    let mut current = None;
    let branches = branches_out
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return None;
            }
            if let Some(rest) = trimmed.strip_prefix('*') {
                let b = rest.trim().to_string();
                current = Some(b.clone());
                return Some(b);
            }
            Some(trimmed.to_string())
        })
        .collect::<Vec<_>>();
    Ok(Json(GitBranchesResponse { current, branches }))
}

async fn git_stage(
    State(state): State<AppState>,
    AxPath(project_id): AxPath<Uuid>,
    Json(req): Json<GitStageRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let project_root = project_root_path(&state, project_id).await?;
    let _ = run_git(&project_root, ["add", &req.pathspec]).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn git_commit(
    State(state): State<AppState>,
    AxPath(project_id): AxPath<Uuid>,
    Json(req): Json<GitCommitRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let project_root = project_root_path(&state, project_id).await?;
    let _ = run_git(&project_root, ["commit", "-m", &req.message]).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn git_checkout(
    State(state): State<AppState>,
    AxPath(project_id): AxPath<Uuid>,
    Json(req): Json<GitCheckoutRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let project_root = project_root_path(&state, project_id).await?;
    let _ = run_git(&project_root, ["checkout", &req.branch]).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_tools(State(state): State<AppState>) -> Json<ToolsSettings> {
    let data = state.data.read().await;
    Json(data.tools.clone())
}

async fn put_tools(
    State(state): State<AppState>,
    Json(req): Json<ToolsSettings>,
) -> Result<Json<ToolsSettings>, (StatusCode, String)> {
    let mut data = state.data.write().await;
    data.tools = req;
    Ok(Json(data.tools.clone()))
}

async fn list_mcp(State(state): State<AppState>) -> Json<Vec<McpServer>> {
    let data = state.data.read().await;
    let mut servers: Vec<McpServer> = data.mcp_servers.values().cloned().collect();
    servers.sort_by_key(|s| s.updated_at_ms);
    servers.reverse();
    Json(servers)
}

async fn create_mcp(
    State(state): State<AppState>,
    Json(req): Json<CreateMcpServerRequest>,
) -> Result<Json<McpServer>, (StatusCode, String)> {
    let now = now_ms();
    let server = McpServer {
        id: Uuid::new_v4(),
        name: req.name,
        endpoint: req.endpoint,
        enabled: req.enabled,
        created_at_ms: now,
        updated_at_ms: now,
    };
    let mut data = state.data.write().await;
    data.mcp_servers.insert(server.id, server.clone());
    Ok(Json(server))
}

async fn update_mcp(
    State(state): State<AppState>,
    AxPath(server_id): AxPath<Uuid>,
    Json(req): Json<UpdateMcpServerRequest>,
) -> Result<Json<McpServer>, (StatusCode, String)> {
    let mut data = state.data.write().await;
    let server = data
        .mcp_servers
        .get_mut(&server_id)
        .ok_or((StatusCode::NOT_FOUND, "mcp server not found".to_string()))?;

    if let Some(name) = req.name {
        server.name = name;
    }
    if let Some(endpoint) = req.endpoint {
        server.endpoint = endpoint;
    }
    if let Some(enabled) = req.enabled {
        server.enabled = enabled;
    }
    server.updated_at_ms = now_ms();
    Ok(Json(server.clone()))
}

async fn delete_mcp(
    State(state): State<AppState>,
    AxPath(server_id): AxPath<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let mut data = state.data.write().await;
    data.mcp_servers
        .remove(&server_id)
        .ok_or((StatusCode::NOT_FOUND, "mcp server not found".to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn exec_command(
    State(state): State<AppState>,
    Json(req): Json<ExecCommandRequest>,
) -> Result<Json<ExecCommandResponse>, (StatusCode, String)> {
    let cwd = if let Some(project_id) = req.project_id {
        project_root_path(&state, project_id).await?
    } else {
        state.projects_root.clone()
    };

    let (program, args) = split_command(&req.command);
    let output = Command::new(program)
        .args(args)
        .current_dir(&cwd)
        .output()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    Ok(Json(ExecCommandResponse {
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        exit_code: output.status.code().unwrap_or(-1),
    }))
}

fn split_command(input: &str) -> (String, Vec<String>) {
    let mut parts = input.split_whitespace();
    let program = parts.next().unwrap_or("").to_string();
    let args = parts.map(|s| s.to_string()).collect::<Vec<_>>();
    (program, args)
}

async fn project_root_path(
    state: &AppState,
    project_id: Uuid,
) -> Result<PathBuf, (StatusCode, String)> {
    let data = state.data.read().await;
    let project = data
        .projects
        .get(&project_id)
        .ok_or((StatusCode::NOT_FOUND, "project not found".to_string()))?;
    Ok(PathBuf::from(&project.root_path))
}

fn resolve_project_path(root: &Path, candidate: &str) -> Result<PathBuf, (StatusCode, String)> {
    let joined = root.join(candidate);
    let canon_root = root
        .canonicalize()
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let canon_joined = joined
        .canonicalize()
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    if !canon_joined.starts_with(&canon_root) {
        return Err((StatusCode::BAD_REQUEST, "invalid project path".to_string()));
    }
    Ok(canon_joined)
}

fn resolve_child_path(root: &Path, rel: &str) -> Result<PathBuf, (StatusCode, String)> {
    let rel_path = Path::new(rel);
    if rel_path.is_absolute() {
        return Err((StatusCode::BAD_REQUEST, "path must be relative".to_string()));
    }
    if rel.split('/').any(|p| p == "..") || rel.split('\\').any(|p| p == "..") {
        return Err((StatusCode::BAD_REQUEST, "invalid path".to_string()));
    }
    Ok(root.join(rel_path))
}

async fn run_git<const N: usize>(
    cwd: &Path,
    args: [&str; N],
) -> Result<String, (StatusCode, String)> {
    let output = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .output()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err((StatusCode::BAD_REQUEST, stderr));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}
