use dioxus::prelude::*;
use dioxus_router::Navigator;
use shared::{Task, TaskStatus, TaskPriority};
use uuid::Uuid;

use crate::routes::Route;
use super::components::*;

fn use_navigator() -> Navigator<crate::routes::Route> {
    dioxus_router::use_navigator()
}

#[component]
pub fn DevelopmentBoard(project_id: String) -> Element {
    let nav = use_navigator();
    let selected_task = use_signal(|| None as Option<Uuid>);
    let toast = use_signal(|| None as Option<(String, ToastType)>);
    let show_workflow_help = use_signal(|| false);

    let agents = use_signal(|| vec![
        AgentColumn {
            id: 1,
            name: "Developer".to_string(),
            description: "Core implementation and coding".to_string(),
            color: "blue".to_string(),
            tasks: vec![
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Implement responsive layouts".to_string(),
                    description: Some("Create responsive grid layouts for mobile and desktop views.".to_string()),
                    status: TaskStatus::Completed,
                    priority: TaskPriority::High,
                    estimated_hours: Some(6.0),
                    actual_hours: Some(5.5),
                    tags: vec!["frontend".to_string(), "css".to_string()],
                    assigned_tools: vec!["dioxus".to_string()],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Implement REST endpoints".to_string(),
                    description: Some("Build CRUD API endpoints for all resources.".to_string()),
                    status: TaskStatus::InProgress,
                    priority: TaskPriority::High,
                    estimated_hours: Some(8.0),
                    actual_hours: Some(5.0),
                    tags: vec!["backend".to_string(), "api".to_string()],
                    assigned_tools: vec!["rust".to_string()],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Add authentication layer".to_string(),
                    description: Some("Implement JWT-based authentication and authorization.".to_string()),
                    status: TaskStatus::New,
                    priority: TaskPriority::High,
                    estimated_hours: Some(6.0),
                    actual_hours: None,
                    tags: vec!["backend".to_string(), "security".to_string()],
                    assigned_tools: vec!["rust".to_string()],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
            ],
        },
        AgentColumn {
            id: 2,
            name: "Reviewer".to_string(),
            description: "Code review and quality assurance".to_string(),
            color: "green".to_string(),
            tasks: vec![
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Review API endpoint implementation".to_string(),
                    description: Some("Review code quality, security, and best practices.".to_string()),
                    status: TaskStatus::Completed,
                    priority: TaskPriority::High,
                    estimated_hours: Some(2.0),
                    actual_hours: Some(2.0),
                    tags: vec!["review".to_string(), "api".to_string()],
                    assigned_tools: vec![],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Review frontend component library".to_string(),
                    description: Some("Ensure consistency and reusability across components.".to_string()),
                    status: TaskStatus::InProgress,
                    priority: TaskPriority::High,
                    estimated_hours: Some(3.0),
                    actual_hours: Some(1.5),
                    tags: vec!["review".to_string(), "frontend".to_string()],
                    assigned_tools: vec![],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
            ],
        },
        AgentColumn {
            id: 3,
            name: "Architect".to_string(),
            description: "System design and technical decisions".to_string(),
            color: "purple".to_string(),
            tasks: vec![
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Design system architecture".to_string(),
                    description: Some("Define microservices structure and communication patterns.".to_string()),
                    status: TaskStatus::Completed,
                    priority: TaskPriority::High,
                    estimated_hours: Some(4.0),
                    actual_hours: Some(4.0),
                    tags: vec!["architecture".to_string(), "design".to_string()],
                    assigned_tools: vec![],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Define database schema".to_string(),
                    description: Some("Create efficient data models and relationships.".to_string()),
                    status: TaskStatus::Completed,
                    priority: TaskPriority::High,
                    estimated_hours: Some(3.0),
                    actual_hours: Some(3.0),
                    tags: vec!["architecture".to_string(), "database".to_string()],
                    assigned_tools: vec![],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Plan scalability strategy".to_string(),
                    description: Some("Design for horizontal scaling and load balancing.".to_string()),
                    status: TaskStatus::InProgress,
                    priority: TaskPriority::Medium,
                    estimated_hours: Some(4.0),
                    actual_hours: None,
                    tags: vec!["architecture".to_string(), "scalability".to_string()],
                    assigned_tools: vec![],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
            ],
        },
        AgentColumn {
            id: 4,
            name: "Security".to_string(),
            description: "Security audits and compliance".to_string(),
            color: "red".to_string(),
            tasks: vec![
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Conduct security audit".to_string(),
                    description: Some("Review authentication and authorization implementation.".to_string()),
                    status: TaskStatus::New,
                    priority: TaskPriority::High,
                    estimated_hours: Some(6.0),
                    actual_hours: None,
                    tags: vec!["security".to_string(), "audit".to_string()],
                    assigned_tools: vec![],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Implement rate limiting".to_string(),
                    description: Some("Add protection against DDoS and brute force attacks.".to_string()),
                    status: TaskStatus::New,
                    priority: TaskPriority::High,
                    estimated_hours: Some(4.0),
                    actual_hours: None,
                    tags: vec!["security".to_string(), "api".to_string()],
                    assigned_tools: vec![],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
            ],
        },
        AgentColumn {
            id: 5,
            name: "DevOps".to_string(),
            description: "Deployment and infrastructure".to_string(),
            color: "orange".to_string(),
            tasks: vec![
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Setup CI/CD pipeline".to_string(),
                    description: Some("Configure automated testing and deployment workflows.".to_string()),
                    status: TaskStatus::Completed,
                    priority: TaskPriority::Medium,
                    estimated_hours: Some(5.0),
                    actual_hours: Some(4.5),
                    tags: vec!["devops".to_string(), "ci-cd".to_string()],
                    assigned_tools: vec![],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Configure monitoring".to_string(),
                    description: Some("Set up logging, metrics, and alerting systems.".to_string()),
                    status: TaskStatus::InProgress,
                    priority: TaskPriority::Medium,
                    estimated_hours: Some(4.0),
                    actual_hours: None,
                    tags: vec!["devops".to_string(), "monitoring".to_string()],
                    assigned_tools: vec![],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Set up container orchestration".to_string(),
                    description: Some("Configure Kubernetes for deployment scaling.".to_string()),
                    status: TaskStatus::New,
                    priority: TaskPriority::Medium,
                    estimated_hours: Some(8.0),
                    actual_hours: None,
                    tags: vec!["devops".to_string(), "kubernetes".to_string()],
                    assigned_tools: vec![],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
            ],
        },
        AgentColumn {
            id: 6,
            name: "UX/UI".to_string(),
            description: "User experience and interface design".to_string(),
            color: "pink".to_string(),
            tasks: vec![
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Design user interface mockups".to_string(),
                    description: Some("Create wireframes and high-fidelity designs.".to_string()),
                    status: TaskStatus::Completed,
                    priority: TaskPriority::High,
                    estimated_hours: Some(8.0),
                    actual_hours: Some(7.5),
                    tags: vec!["design".to_string(), "ui".to_string()],
                    assigned_tools: vec![],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Conduct usability testing".to_string(),
                    description: Some("Test user flows and gather feedback.".to_string()),
                    status: TaskStatus::InProgress,
                    priority: TaskPriority::Medium,
                    estimated_hours: Some(6.0),
                    actual_hours: Some(3.0),
                    tags: vec!["ux".to_string(), "testing".to_string()],
                    assigned_tools: vec![],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
                Task {
                    id: Uuid::new_v4(),
                    project_id: Uuid::new_v4(),
                    epic_id: None,
                    feature_id: None,
                    user_story_id: None,
                    title: "Design accessibility standards".to_string(),
                    description: Some("Ensure WCAG compliance and inclusive design.".to_string()),
                    status: TaskStatus::New,
                    priority: TaskPriority::High,
                    estimated_hours: Some(4.0),
                    actual_hours: None,
                    tags: vec!["ux".to_string(), "accessibility".to_string()],
                    assigned_tools: vec![],
                    assigned_mcp_servers: vec![],
                    created_at_ms: 0,
                    updated_at_ms: 0,
                },
            ],
        },
    ]);

    let on_task_complete = {
        let toast = toast.clone();
        move |task_id: Uuid| {
            toast.set(Some(("Task marked as completed".to_string(), ToastType::Success)));
        }
    };

    let on_task_click = {
        let selected_task = selected_task.clone();
        move |task_id: Uuid| {
            let current = *selected_task.read();
            if current == Some(task_id) {
                selected_task.set(None);
            } else {
                selected_task.set(Some(task_id));
            }
        }
    };

    rsx! {
        ToastContainer {}
        div { class: "max-w-full mx-auto",
            div { class: "mb-6 flex items-center justify-between",
                button {
                    class: "text-sm text-gray-700 hover:text-gray-900",
                    onclick: move |_| nav.replace(Route::Dashboard {}),
                    "← Back to Projects"
                }
                div { class: "flex items-center gap-3",
                    h1 { class: "text-2xl font-semibold", "Development Board" }
                    button {
                        class: "text-sm text-gray-600 hover:text-gray-900",
                        onclick: move |_| {
                            let mut show_workflow_help = show_workflow_help.clone();
                            show_workflow_help.set(!*show_workflow_help.read())
                        },
                        "ℹ️ Workflow"
                    }
                }
            }

            if *show_workflow_help.read() {
                div { class: "mb-6 bg-blue-50 border border-blue-200 rounded-xl p-4",
                    h3 { class: "font-semibold text-blue-900 mb-2", "Agent Workflow" }
                    p { class: "text-sm text-blue-800 mb-2",
                        "All agents operate in parallel as subagents. Each agent works on their specialized tasks and feeds the results back to the Developer agent for implementation."
                    }
                    div { class: "text-sm text-blue-700",
                        ul { class: "list-disc list-inside space-y-1",
                            li { "Developer: Central hub receiving tasks from all agents" }
                            li { "Reviewer: Code review and quality assurance → feeds back to Developer" }
                            li { "Architect: System design and decisions → feeds back to Developer" }
                            li { "Security: Security audits and compliance → feeds back to Developer" }
                            li { "DevOps: Infrastructure and deployment → feeds back to Developer" }
                            li { "UX/UI: Design and user experience → feeds back to Developer" }
                        }
                    }
                }
            }

            div { class: "px-4",
                    div { class: "flex gap-4 overflow-x-auto pb-4",
                        for agent in agents.read().iter() {
                            AgentColumnCard {
                                key: "{agent.id}",
                                agent: agent.clone(),
                                is_developer: agent.name == "Developer",
                                on_task_click: on_task_click,
                                on_task_complete: on_task_complete,
                                on_feed_back: {
                                    let toast = toast.clone();
                                    let agents = agents.clone();
                                    move |task_id: Uuid, from_agent: String| {
                                        let mut agents = agents.clone();
                                        let mut toast = toast.clone();
                                        spawn(async move {
                                            let mut agents = agents.write();
                                            if let Some(dev_agent) = agents.iter_mut().find(|a| a.name == "Developer") {
                                                if let Some(from_agent) = agents.iter().find(|a| a.id == from_agent.parse::<i32>().unwrap_or(0)) {
                                                    if let Some(task) = from_agent.tasks.iter().find(|t| t.id == task_id).cloned() {
                                                        let mut updated_task = task.clone();
                                                        updated_task.status = TaskStatus::New;
                                                        updated_task.title = format!("{} (from {})", task.title, from_agent.name);
                                                        dev_agent.tasks.push(updated_task);
                                                        toast.set(Some((format!("Task fed back from {} to Developer", from_agent.name), ToastType::Success)));
                                                    }
                                                }
                                            }
                                        });
                                    }
                                },
                                selected_task: selected_task.clone(),
                            }
                        }
                    }
                }

            if let Some(task_id) = *selected_task.read() {
                let all_tasks: Vec<Task> = agents.read().iter().flat_map(|a| a.tasks.clone()).collect();
                TaskDetailModal {
                    task_id,
                    tasks: all_tasks,
                    on_close: move |_| selected_task.set(None),
                }
            }
        }
    }
}

#[derive(Clone, PartialEq)]
struct AgentColumn {
    id: i32,
    name: String,
    description: String,
    color: String,
    tasks: Vec<Task>,
}

#[component]
fn AgentColumnCard(
    agent: AgentColumn,
    is_developer: bool,
    on_task_click: EventHandler<Uuid>,
    on_task_complete: EventHandler<Uuid>,
    on_feed_back: EventHandler<(Uuid, String)>,
    selected_task: Signal<Option<Uuid>>,
) -> Element {
    let completed_count = agent.tasks.iter().filter(|t| t.status == TaskStatus::Completed).count();
    let total_count = agent.tasks.len();
    let progress = if total_count > 0 { (completed_count * 100) / total_count } else { 0 };

    rsx! {
        div { class: "flex-shrink-0 w-96",
            div { class: format_args!("bg-white border rounded-xl overflow-hidden {}",
                if is_developer { "border-2 border-blue-500 ring-2 ring-blue-200" } else { "border" }
            ),
                div { class: format_args!("px-4 py-3 border-b bg-{}-50", agent.color),
                    div { class: "flex items-center justify-between",
                        div { class: "flex items-center gap-2",
                            h3 { class: "font-semibold text-gray-900", "{agent.name}" }
                            if is_developer {
                                span { class: "px-2 py-0.5 text-xs bg-blue-600 text-white rounded-full", "Central Hub" }
                            } else {
                                span { class: "px-2 py-0.5 text-xs bg-gray-200 text-gray-700 rounded-full", "→ Developer" }
                            }
                        }
                        div { class: "text-right",
                            div { class: "text-2xl font-bold text-gray-900", "{progress}%" }
                            div { class: "text-xs text-gray-600", "{completed_count}/{total_count} done" }
                        }
                    }
                    p { class: "text-xs text-gray-600 mt-1", "{agent.description}" }
                    div { class: "mt-3",
                        div { class: "w-full bg-gray-200 rounded-full h-2",
                            div {
                                class: format_args!("bg-{}-500 h-2 rounded-full transition-all", agent.color),
                                style: "width: {progress}%"
                            }
                        }
                    }
                }

                div { class: "p-3 space-y-2 max-h-[calc(100vh-280px)] overflow-y-auto",
                    if agent.tasks.is_empty() {
                        div { class: "text-center py-8 text-gray-500",
                            "No tasks assigned"
                        }
                    } else {
                        for task in agent.tasks.iter() {
                            DevTaskCard {
                                key: "{task.id}",
                                task: task.clone(),
                                is_selected: *selected_task.read() == Some(task.id),
                                show_feed_back: !is_developer && task.status == TaskStatus::Completed,
                                onclick: on_task_click,
                                on_complete: on_task_complete,
                                on_feed_back: on_feed_back,
                                agent_id: agent.id.to_string(),
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DevTaskCard(
    task: Task,
    is_selected: bool,
    show_feed_back: bool,
    onclick: EventHandler<Uuid>,
    on_complete: EventHandler<Uuid>,
    on_feed_back: EventHandler<(Uuid, String)>,
    agent_id: String,
) -> Element {
    rsx! {
        div {
            class: format_args!("border-2 rounded-lg p-3 cursor-pointer transition-all hover:shadow-md {}",
                if is_selected { "border-gray-900 bg-gray-50" } else { "border-gray-200 bg-white" }
            ),
            onclick: move |_| onclick.call(task.id),
            div { class: "flex items-start justify-between gap-2",
                div { class: "flex-1",
                    h3 { class: "font-semibold text-sm mb-1", "{task.title}" }
                    if let Some(desc) = &task.description {
                        p { class: "text-xs text-gray-600 line-clamp-2", "{desc}" }
                    }
                }
                PriorityBadge { priority: task.priority }
            }
            div { class: "flex items-center gap-2 mt-2 pt-2 border-t",
                for tag in task.tags.iter() {
                    Tag { label: tag.clone(), color: "gray" }
                }
                div { class: "flex-1" }
                StatusBadge { status: task.status }
                if show_feed_back {
                    button {
                        class: "px-2 py-1 text-xs bg-blue-600 text-white rounded-md hover:bg-blue-700",
                        onclick: move |evt| {
                            evt.stop_propagation();
                            on_feed_back.call((task.id, agent_id.clone()));
                        },
                        "Feed Back →"
                    }
                }
                if task.status != TaskStatus::Completed {
                    button {
                        class: "px-2 py-1 text-xs bg-green-600 text-white rounded-md hover:bg-green-700",
                        onclick: move |evt| {
                            evt.stop_propagation();
                            on_complete.call(task.id);
                        },
                        "✓"
                    }
                }
            }
        }
    }
}

#[component]
fn TaskDetailModal(task_id: Uuid, tasks: Vec<Task>, on_close: EventHandler<()>) -> Element {
    let task = use_memo(move || {
        tasks.iter().find(|t| t.id == task_id).cloned()
    });

    rsx! {
        div { class: "fixed inset-0 bg-black/40 flex items-center justify-center p-4 z-50",
            div { class: "bg-white rounded-xl border shadow-xl max-w-2xl w-full max-h-[80vh] overflow-y-auto",
                div { class: "px-6 py-4 border-b flex items-center justify-between",
                    h2 { class: "text-xl font-semibold", "Task Details" }
                    button {
                        class: "text-gray-600 hover:text-gray-900 text-2xl",
                        onclick: move |_| on_close.call(()),
                        "✕"
                    }
                }

                if let Some(t) = task.read().as_ref() {
                    div { class: "p-6 space-y-6",
                        div {
                            h3 { class: "text-sm font-semibold text-gray-600 mb-2", "Title" }
                            p { class: "text-base font-medium", "{t.title}" }
                            if let Some(desc) = &t.description {
                                h3 { class: "text-sm font-semibold text-gray-600 mb-2 mt-4", "Description" }
                                p { class: "text-sm text-gray-700", "{desc}" }
                            }
                        }

                        div { class: "grid grid-cols-2 gap-6",
                            div {
                                h3 { class: "text-sm font-semibold text-gray-600 mb-2", "Priority" }
                                PriorityBadge { priority: t.priority }
                            }
                            div {
                                h3 { class: "text-sm font-semibold text-gray-600 mb-2", "Status" }
                                StatusBadge { status: t.status }
                            }
                        }

                        div { class: "grid grid-cols-2 gap-6",
                            div {
                                h3 { class: "text-sm font-semibold text-gray-600 mb-2", "Estimated" }
                                p { class: "text-sm font-medium",
                                    if let Some(estimate) = t.estimated_hours {
                                        "{estimate}h"
                                    } else {
                                        "Not specified"
                                    }
                                }
                            }
                            div {
                                h3 { class: "text-sm font-semibold text-gray-600 mb-2", "Actual" }
                                p { class: "text-sm font-medium",
                                    if let Some(actual) = t.actual_hours {
                                        "{actual}h"
                                    } else {
                                        "Not started"
                                    }
                                }
                            }
                        }

                        div {
                            h3 { class: "text-sm font-semibold text-gray-600 mb-2", "Tags" }
                            div { class: "flex flex-wrap gap-2",
                                for tag in t.tags.iter() {
                                    Tag { label: tag.clone(), color: "blue" }
                                }
                                if t.tags.is_empty() {
                                    span { class: "text-sm text-gray-500", "No tags" }
                                }
                            }
                        }

                        div {
                            h3 { class: "text-sm font-semibold text-gray-600 mb-2", "Assigned Tools" }
                            if t.assigned_tools.is_empty() {
                                p { class: "text-sm text-gray-500", "No tools assigned" }
                            } else {
                                div { class: "flex flex-wrap gap-2",
                                    for tool in t.assigned_tools.iter() {
                                        ToolBadge { tool: tool.clone() }
                                    }
                                }
                            }
                        }

                        div {
                            h3 { class: "text-sm font-semibold text-gray-600 mb-2", "Assigned MCP Servers" }
                            if t.assigned_mcp_servers.is_empty() {
                                p { class: "text-sm text-gray-500", "No MCP servers assigned" }
                            } else {
                                div { class: "space-y-2",
                                    for server_id in t.assigned_mcp_servers.iter() {
                                        MCPServerBadge { server_id: *server_id }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    div { class: "p-12 text-center text-gray-500", "Task not found" }
                }
            }
        }
    }
}
