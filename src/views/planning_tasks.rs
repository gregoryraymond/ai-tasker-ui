use dioxus::prelude::*;
use dioxus_router::Navigator;
use shared::{Task, TaskStatus};
use uuid::Uuid;

use crate::routes::Route;
use super::components::*;

fn use_navigator() -> Navigator<crate::routes::Route> {
    dioxus_router::use_navigator()
}

#[component]
pub fn PlanningTasksColumn(project_id: String) -> Element {
    let nav = use_navigator();
    let tasks = use_signal(|| vec![
        Task {
            id: Uuid::new_v4(),
            project_id: Uuid::new_v4(),
            epic_id: None,
            feature_id: None,
            user_story_id: None,
            title: "Define project goals and objectives".to_string(),
            description: Some("Establish clear success criteria and measurable outcomes.".to_string()),
            status: TaskStatus::Completed,
            priority: shared::TaskPriority::High,
            estimated_hours: Some(2.0),
            actual_hours: Some(1.5),
            tags: vec!["planning".to_string(), "requirements".to_string()],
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
            title: "Specify technology stack".to_string(),
            description: Some("Define preferred frameworks, libraries, and tools.".to_string()),
            status: TaskStatus::Completed,
            priority: shared::TaskPriority::High,
            estimated_hours: Some(3.0),
            actual_hours: Some(3.0),
            tags: vec!["planning".to_string(), "technology".to_string()],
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
            title: "Define architectural style".to_string(),
            description: Some("Describe patterns, conventions, and design preferences.".to_string()),
            status: TaskStatus::InProgress,
            priority: shared::TaskPriority::Medium,
            estimated_hours: Some(2.0),
            actual_hours: None,
            tags: vec!["planning".to_string(), "architecture".to_string()],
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
            title: "Generate PRD document".to_string(),
            description: Some("Create comprehensive requirements document.".to_string()),
            status: TaskStatus::New,
            priority: shared::TaskPriority::High,
            estimated_hours: Some(4.0),
            actual_hours: None,
            tags: vec!["planning".to_string(), "documentation".to_string()],
            assigned_tools: vec![],
            assigned_mcp_servers: vec![],
            created_at_ms: 0,
            updated_at_ms: 0,
        },
    ]);

    let mut selected_task = use_signal(|| None as Option<Uuid>);

    let on_task_click = {
        move |task_id: Uuid| {
            selected_task.set(Some(task_id));
        }
    };

    let on_close_detail = {
        move |_| selected_task.set(None)
    };

    rsx! {
        ToastContainer {}
        div { class: "max-w-6xl mx-auto",
            div { class: "mb-6 flex items-center justify-between",
                button {
                    class: "text-sm text-gray-700 hover:text-gray-900",
                    onclick: move |_| {
                        nav.replace(Route::Dashboard {});
                    },
                    "← Back to Projects"
                }
                h1 { class: "text-2xl font-semibold", "Planning Tasks" }
            }

            div { class: "grid grid-cols-1 lg:grid-cols-3 gap-6",
                div { class: "lg:col-span-1 bg-white border rounded-xl",
                    div { class: "px-6 py-4 border-b",
                        h2 { class: "text-lg font-semibold", "Tasks" }
                        p { class: "text-sm text-gray-600 mt-1", "Drag to reorder, click to view details" }
                    }
                    div { class: "p-4 space-y-3 overflow-auto",
                        for task in tasks.read().iter() {
                            PlanningTaskCard {
                                key: "{task.id}",
                                task: task.clone(),
                                selected: *selected_task.read() == Some(task.id),
                                onclick: on_task_click,
                            }
                        }
                    }
                }

                div { class: "lg:col-span-2",
                    if let Some(task_id) = *selected_task.read() {
                        TaskDetailPanel {
                            task_id,
                            tasks: tasks.clone(),
                            on_close: on_close_detail,
                        }
                    } else {
                        EmptyState {
                            icon: "📋",
                            title: "Select a task".to_string(),
                            description: "Click on a task to view its details and context.".to_string(),
                            action_label: None,
                            on_action: None,
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn PlanningTaskCard(task: Task, selected: bool, onclick: EventHandler<Uuid>) -> Element {
    rsx! {
        div {
            class: format_args!("p-4 rounded-lg border-2 cursor-pointer transition-all hover:shadow-md {}",
                if selected { "border-gray-900 bg-gray-50" } else { "border-gray-200 bg-white" }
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
            div { class: "flex items-center gap-2 mt-3 pt-3 border-t",
                for tag in task.tags.iter() {
                    Tag { label: tag.clone(), color: "gray" }
                }
                div { class: "flex-1" }
                if task.status == TaskStatus::Completed {
                    span { class: "text-xs text-green-600 font-medium", "✓ Done" }
                } else if task.status == TaskStatus::InProgress {
                    span { class: "text-xs text-blue-600 font-medium", "⋯ In Progress" }
                } else {
                    span { class: "text-xs text-gray-600 font-medium", "○ Pending" }
                }
            }
        }
    }
}

#[component]
fn TaskDetailPanel(task_id: Uuid, tasks: Signal<Vec<Task>>, on_close: EventHandler<()>) -> Element {
    let task = use_memo(move || {
        tasks.read().iter().find(|t| t.id == task_id).cloned()
    });

    rsx! {
        div { class: "bg-white border rounded-xl p-6",
            div { class: "flex items-center justify-between mb-6",
                h2 { class: "text-xl font-semibold", "Task Details" }
                button {
                    class: "text-gray-600 hover:text-gray-900",
                    onclick: move |_| on_close.call(()),
                    "✕"
                }
            }

            if let Some(t) = task.read().as_ref() {
                div { class: "space-y-6",
                    div {
                        h3 { class: "text-sm font-semibold text-gray-600 mb-2", "Description" }
                        p { class: "text-sm", "{t.title}" }
                        if let Some(desc) = &t.description {
                            p { class: "text-sm text-gray-600 mt-2", "{desc}" }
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
                div { class: "text-center py-12 text-gray-500", "Task not found" }
            }
        }
    }
}

#[component]
pub fn PriorityBadge(priority: shared::TaskPriority) -> Element {
    let (label, color_class) = match priority {
        shared::TaskPriority::Low => ("Low", "bg-gray-100 text-gray-800"),
        shared::TaskPriority::Medium => ("Medium", "bg-yellow-100 text-yellow-800"),
        shared::TaskPriority::High => ("High", "bg-orange-100 text-orange-800"),
        shared::TaskPriority::Critical => ("Critical", "bg-red-100 text-red-800"),
    };
    rsx! {
        span { class: "text-xs px-2 py-1 rounded-full font-medium {color_class}", "{label}" }
    }
}

#[component]
pub fn StatusBadge(status: TaskStatus) -> Element {
    let (label, color_class) = match status {
        TaskStatus::New => ("New", "bg-blue-100 text-blue-800"),
        TaskStatus::InProgress => ("In Progress", "bg-purple-100 text-purple-800"),
        TaskStatus::Blocked => ("Blocked", "bg-red-100 text-red-800"),
        TaskStatus::Completed => ("Completed", "bg-green-100 text-green-800"),
        TaskStatus::Cancelled => ("Cancelled", "bg-gray-100 text-gray-800"),
    };
    rsx! {
        span { class: "text-xs px-2 py-1 rounded-full font-medium {color_class}", "{label}" }
    }
}

#[component]
pub fn Tag(label: String, color: String) -> Element {
    let bg_class = format_args!("bg-{}-100", color);
    let text_class = format_args!("text-{}-800", color);
    rsx! {
        span { class: "text-xs px-2 py-1 rounded-full font-medium {bg_class} {text_class}", "{label}" }
    }
}

#[component]
fn ToolBadge(tool: String) -> Element {
    rsx! {
        span { class: "text-xs px-2 py-1 rounded-full bg-indigo-100 text-indigo-800 font-medium", "⚙️ {tool}" }
    }
}

#[component]
fn MCPServerBadge(server_id: Uuid) -> Element {
    rsx! {
        span { class: "text-xs px-2 py-1 rounded-full bg-teal-100 text-teal-800 font-medium", "🔌 Server: {server_id}" }
    }
}
