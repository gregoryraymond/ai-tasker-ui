use gloo_net::http::Request;
use shared::*;
use uuid::Uuid;

const API_BASE: &str = "http://localhost:4000";

fn url(path: &str) -> String {
    format!("{API_BASE}{path}")
}

pub async fn health() -> Result<HealthResponse, String> {
    Request::get(&url("/api/health"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<HealthResponse>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn list_projects() -> Result<Vec<Project>, String> {
    Request::get(&url("/api/projects"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<Project>>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn create_project(req: CreateProjectRequest) -> Result<Project, String> {
    Request::post(&url("/api/projects"))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Project>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn update_project(project_id: Uuid, req: UpdateProjectRequest) -> Result<Project, String> {
    Request::put(&url(&format!("/api/projects/{project_id}")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Project>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn get_project(project_id: Uuid) -> Result<Project, String> {
    Request::get(&url(&format!("/api/projects/{project_id}")))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Project>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn delete_project(project_id: Uuid) -> Result<(), String> {
    Request::delete(&url(&format!("/api/projects/{project_id}")))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn list_sessions(project_id: Uuid) -> Result<Vec<Session>, String> {
    Request::get(&url(&format!("/api/projects/{project_id}/sessions")))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<Session>>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn create_session(project_id: Uuid, req: CreateSessionRequest) -> Result<Session, String> {
    Request::post(&url(&format!("/api/projects/{project_id}/sessions")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Session>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn list_messages(session_id: Uuid) -> Result<Vec<ChatMessage>, String> {
    Request::get(&url(&format!("/api/sessions/{session_id}/messages")))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<ChatMessage>>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn send_message(session_id: Uuid, req: SendMessageRequest) -> Result<Vec<ChatMessage>, String> {
    Request::post(&url(&format!("/api/sessions/{session_id}/messages")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<ChatMessage>>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn list_files(project_id: Uuid, path: &str) -> Result<ListFilesResponse, String> {
    let qs = if path.is_empty() {
        "".to_string()
    } else {
        format!("?path={}", urlencoding::encode(path))
    };
    Request::get(&url(&format!("/api/projects/{project_id}/files{qs}")))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<ListFilesResponse>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn read_file(project_id: Uuid, path: &str) -> Result<ReadFileResponse, String> {
    let qs = format!("?path={}", urlencoding::encode(path));
    Request::get(&url(&format!("/api/projects/{project_id}/file{qs}")))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<ReadFileResponse>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn write_file(project_id: Uuid, req: WriteFileRequest) -> Result<(), String> {
    Request::post(&url(&format!("/api/projects/{project_id}/files")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn git_status(project_id: Uuid) -> Result<GitStatusResponse, String> {
    Request::get(&url(&format!("/api/projects/{project_id}/git/status")))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<GitStatusResponse>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn git_branches(project_id: Uuid) -> Result<GitBranchesResponse, String> {
    Request::get(&url(&format!("/api/projects/{project_id}/git/branches")))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<GitBranchesResponse>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn git_stage(project_id: Uuid, req: GitStageRequest) -> Result<(), String> {
    Request::post(&url(&format!("/api/projects/{project_id}/git/stage")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn git_commit(project_id: Uuid, req: GitCommitRequest) -> Result<(), String> {
    Request::post(&url(&format!("/api/projects/{project_id}/git/commit")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn git_checkout(project_id: Uuid, req: GitCheckoutRequest) -> Result<(), String> {
    Request::post(&url(&format!("/api/projects/{project_id}/git/checkout")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn get_tools() -> Result<ToolsSettings, String> {
    Request::get(&url("/api/settings/tools"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<ToolsSettings>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn put_tools(req: ToolsSettings) -> Result<ToolsSettings, String> {
    Request::put(&url("/api/settings/tools"))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<ToolsSettings>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn list_mcp() -> Result<Vec<McpServer>, String> {
    Request::get(&url("/api/mcp/servers"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<McpServer>>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn create_mcp(req: CreateMcpServerRequest) -> Result<McpServer, String> {
    Request::post(&url("/api/mcp/servers"))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<McpServer>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn update_mcp(server_id: Uuid, req: UpdateMcpServerRequest) -> Result<McpServer, String> {
    Request::put(&url(&format!("/api/mcp/servers/{server_id}")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<McpServer>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn delete_mcp(server_id: Uuid) -> Result<(), String> {
    Request::delete(&url(&format!("/api/mcp/servers/{server_id}")))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn exec_command(req: ExecCommandRequest) -> Result<ExecCommandResponse, String> {
    Request::post(&url("/api/terminal/execute"))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<ExecCommandResponse>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn list_epics(project_id: Uuid) -> Result<Vec<Epic>, String> {
    Request::get(&url(&format!("/api/projects/{project_id}/epics")))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<Epic>>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn create_epic(project_id: Uuid, req: CreateEpicRequest) -> Result<Epic, String> {
    Request::post(&url(&format!("/api/projects/{project_id}/epics")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Epic>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn update_epic(epic_id: Uuid, req: UpdateEpicRequest) -> Result<Epic, String> {
    Request::put(&url(&format!("/api/epics/{epic_id}")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Epic>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn delete_epic(epic_id: Uuid) -> Result<(), String> {
    Request::delete(&url(&format!("/api/epics/{epic_id}")))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn list_features(epic_id: Uuid) -> Result<Vec<Feature>, String> {
    Request::get(&url(&format!("/api/epics/{epic_id}/features")))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<Feature>>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn create_feature(epic_id: Uuid, project_id: Uuid, req: CreateFeatureRequest) -> Result<Feature, String> {
    Request::post(&url(&format!("/api/epics/{epic_id}/features")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Feature>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn update_feature(feature_id: Uuid, req: UpdateFeatureRequest) -> Result<Feature, String> {
    Request::put(&url(&format!("/api/features/{feature_id}")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Feature>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn delete_feature(feature_id: Uuid) -> Result<(), String> {
    Request::delete(&url(&format!("/api/features/{feature_id}")))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn list_user_stories(feature_id: Uuid) -> Result<Vec<UserStory>, String> {
    Request::get(&url(&format!("/api/features/{feature_id}/user-stories")))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<UserStory>>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn create_user_story(feature_id: Uuid, project_id: Uuid, req: CreateUserStoryRequest) -> Result<UserStory, String> {
    Request::post(&url(&format!("/api/features/{feature_id}/user-stories")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<UserStory>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn update_user_story(user_story_id: Uuid, req: UpdateUserStoryRequest) -> Result<UserStory, String> {
    Request::put(&url(&format!("/api/user-stories/{user_story_id}")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<UserStory>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn delete_user_story(user_story_id: Uuid) -> Result<(), String> {
    Request::delete(&url(&format!("/api/user-stories/{user_story_id}")))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn list_tasks(project_id: Uuid, epic_id: Option<Uuid>, feature_id: Option<Uuid>, user_story_id: Option<Uuid>) -> Result<Vec<Task>, String> {
    let mut qs = String::new();
    if let Some(eid) = epic_id {
        qs.push_str(&format!("&epic_id={eid}"));
    }
    if let Some(fid) = feature_id {
        qs.push_str(&format!("&feature_id={fid}"));
    }
    if let Some(uid) = user_story_id {
        qs.push_str(&format!("&user_story_id={uid}"));
    }
    
    let path = if qs.is_empty() {
        format!("/api/projects/{project_id}/tasks")
    } else {
        format!("/api/projects/{project_id}/tasks?{}", &qs[1..])
    };
    
    Request::get(&url(&path))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<Task>>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn create_task(req: CreateTaskRequest) -> Result<Task, String> {
    Request::post(&url("/api/tasks"))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Task>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn update_task(task_id: Uuid, req: UpdateTaskRequest) -> Result<Task, String> {
    Request::put(&url(&format!("/api/tasks/{task_id}")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Task>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn delete_task(task_id: Uuid) -> Result<(), String> {
    Request::delete(&url(&format!("/api/tasks/{task_id}")))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn get_prd(project_id: Uuid) -> Result<PRDDocument, String> {
    Request::get(&url(&format!("/api/projects/{project_id}/prd")))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<PRDDocument>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn create_prd(req: CreatePRDRequest) -> Result<PRDDocument, String> {
    Request::post(&url(&format!("/api/projects/{}/prd", req.project_id)))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<PRDDocument>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn update_prd(prd_id: Uuid, req: UpdatePRDRequest) -> Result<PRDDocument, String> {
    Request::put(&url(&format!("/api/prds/{prd_id}")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<PRDDocument>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn get_planning_conversation(project_id: Uuid) -> Result<PlanningConversation, String> {
    Request::get(&url(&format!("/api/projects/{project_id}/planning-conversation")))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<PlanningConversation>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn send_planning_message(conversation_id: Uuid, req: SendPlanningMessageRequest) -> Result<PlanningConversation, String> {
    Request::post(&url(&format!("/api/planning-conversations/{conversation_id}/messages")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<PlanningConversation>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn get_planning_board(project_id: Uuid) -> Result<GetPlanningBoardResponse, String> {
    Request::get(&url(&format!("/api/projects/{project_id}/planning-board")))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<GetPlanningBoardResponse>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn set_planning_state(project_id: Uuid, req: SetPlanningStateRequest) -> Result<Project, String> {
    Request::put(&url(&format!("/api/projects/{project_id}/planning-state")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Project>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn generate_prd(project_id: Uuid, req: GeneratePRDRequest) -> Result<PRDDocument, String> {
    Request::post(&url(&format!("/api/projects/{project_id}/prd/generate")))
        .json(&req)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<PRDDocument>()
        .await
        .map_err(|e| e.to_string())
}

