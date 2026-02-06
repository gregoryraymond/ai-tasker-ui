use dioxus::prelude::*;
use shared::{Task, TaskStatus, TaskPriority};
use uuid::Uuid;

use crate::{api, routes::Route};
use super::components::*;
use super::planning_tasks::*;

fn use_navigator() -> Navigator<crate::routes::Route> {
    dioxus_router::use_navigator()
}

#[component]
pub fn ImplementationDashboard(project_id: String) -> Element {
    let nav = use_navigator();
    let project_id_uuid = use_memo(move || match Uuid::parse_str(&project_id) {
        Ok(id) => Some(id),
        Err(_) => None,
    });
    
    let selected_sprint = use_signal(|| 0);
    let selected_task = use_signal(|| None as Option<Uuid>);
    let toast = use_signal(|| None as Option<(String, ToastType)>);

    let tasks = use_resource(move || {
        let id = project_id_uuid.read().clone();
        async move {
            if let Some(id) = id {
                Some(api::list_tasks(id, None, None, None).await)
            } else {
                None
            }
        }
    });
    
    let sprints = use_memo(move || {
        let tasks = tasks.read().as_ref()
            .and_then(|o| o.as_ref())
            .and_then(|r| r.as_ref().ok())
            .cloned()
            .unwrap_or_default();
        
        let mut sorted_tasks = tasks.clone();
        sorted_tasks.sort_by(|a, b| {
            let priority_order = |p: &TaskPriority| match p {
                TaskPriority::Critical => 0,
                TaskPriority::High => 1,
                TaskPriority::Medium => 2,
                TaskPriority::Low => 3,
            };
            let status_order = |s: &TaskStatus| match s {
                TaskStatus::New => 0,
                TaskStatus::InProgress => 1,
                TaskStatus::Blocked => 2,
                TaskStatus::Completed => 3,
                TaskStatus::Cancelled => 4,
            };
            
            match priority_order(&a.priority).cmp(&priority_order(&b.priority)) {
                std::cmp::Ordering::Equal => status_order(&a.status).cmp(&status_order(&b.status)),
                other => other,
            }
        });
        
        let total_tasks = sorted_tasks.len();
        let tasks_per_sprint = ((total_tasks + 2) / 3).max(1);
        
        let mut result = Vec::new();
        for (i, chunk) in sorted_tasks.chunks(tasks_per_sprint).enumerate() {
            result.push(Sprint {
                id: (i + 1) as i32,
                name: format!("Sprint {}: {}", i + 1, match i {
                    0 => "Foundation",
                    1 => "Development",
                    2 => "Refinement",
                    _ => "Finalization",
                }),
                tasks: chunk.to_vec(),
            });
        }
        
        if result.is_empty() {
            result.push(Sprint {
                id: 1,
                name: "Sprint 1: Empty".to_string(),
                tasks: vec![],
            });
        }
        
        result
    });

    let on_task_complete = {
        let project_id = project_id_uuid.read().clone();
        let tasks = tasks.clone();
        let toast = toast.clone();
        move |task_id: Uuid| {
            let project_id = project_id.clone();
            let tasks = tasks.clone();
            let toast = toast.clone();
            spawn(async move {
                let tasks_read = tasks.read();
                let current_tasks = match &*tasks_read {
                    Some(Some(Ok(tasks))) => Some(tasks),
                    _ => None,
                };

                if let Some(current_tasks) = current_tasks {
                    if let Some(task) = current_tasks.iter().find(|t| t.id == task_id) {
                        let new_status = match task.status {
                            TaskStatus::Completed => TaskStatus::InProgress,
                            _ => TaskStatus::Completed,
                        };
                        match api::update_task(task_id, shared::UpdateTaskRequest {
                            title: None,
                            description: None,
                            status: Some(new_status),
                            priority: None,
                            estimated_hours: None,
                            actual_hours: None,
                            tags: None,
                            assigned_tools: None,
                            assigned_mcp_servers: None,
                        }).await {
                            Ok(_) => {
                                toast.set(Some(("Task updated successfully".to_string(), ToastType::Success)));
                            }
                            Err(e) => {
                                toast.set(Some((format!("Failed to update task: {}", e), ToastType::Error)));
                            }
                        }
                    }
                }
            });
        }
    };

    let on_sprint_change = {
        move |sprint_id: i32| {
            selected_sprint.set((sprint_id - 1).max(0) as usize);
        }
    };

    rsx! {
        ToastContainer {}
        div { class: "max-w-7xl mx-auto",
            div { class: "mb-6 flex items-center justify-between",
                button {
                    class: "text-sm text-gray-700 hover:text-gray-900",
                    onclick: move |_| {
                        nav.replace(Route::Dashboard {});
                    },
                    "← Back to Projects"
                }
                h1 { class: "text-2xl font-semibold", "Implementation Dashboard" }
            }

            div { class: "grid grid-cols-1 lg:grid-cols-4 gap-6",
                div { class: "lg:col-span-1 space-y-6",
                    SprintSelector {
                        sprints: sprints.read().clone(),
                        selected: (*selected_sprint.read() + 1) as i32,
                        on_select: on_sprint_change,
                    }

                    if !sprints.read().is_empty() {
                        let sprint_idx = *selected_sprint.read().min(sprints.read().len() - 1);
                        BurndownChart {
                            tasks: sprints.read()[sprint_idx].tasks.clone(),
                        }
                    }

                    if !sprints.read().is_empty() {
                        ProgressSummary {
                            total: sprints.read().iter().flat_map(|s| s.tasks.iter()).count(),
                            completed: sprints.read().iter().flat_map(|s| s.tasks.iter()).filter(|t| t.status == TaskStatus::Completed).count(),
                            blocked: sprints.read().iter().flat_map(|s| s.tasks.iter()).filter(|t| t.status == TaskStatus::Blocked).count(),
                        }
                    }
                }

                div { class: "lg:col-span-3",
                    if !sprints.read().is_empty() {
                        let sprint_idx = *selected_sprint.read().min(sprints.read().len() - 1);
                        SprintBoard {
                            sprint: &sprints.read()[sprint_idx],
                            on_task_complete: on_task_complete,
                            selected_task: selected_task.clone(),
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq)]
struct Sprint {
    id: i32,
    name: String,
    tasks: Vec<Task>,
}

#[component]
fn SprintSelector(sprints: Vec<Sprint>, selected: i32, on_select: EventHandler<i32>) -> Element {
    rsx! {
        div { class: "bg-white border rounded-xl p-6",
            h2 { class: "text-lg font-semibold mb-4", "Sprints" }
            div { class: "space-y-2",
                for sprint in sprints.iter() {
                    let sprint_id = sprint.id;
                    button {
                        class: format_args!("w-full text-left px-4 py-3 rounded-lg transition-colors {}",
                            if sprint.id == selected { "bg-gray-900 text-white" } else { "bg-gray-50 hover:bg-gray-100 text-gray-900" }
                        ),
                        onclick: move |_| on_select.call(sprint_id),
                        div { class: "flex items-center justify-between",
                            span { class: "font-medium", "{sprint.name}" }
                            SprintProgress { tasks: sprint.tasks.clone() }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SprintProgress(tasks: Vec<Task>) -> Element {
    let completed = tasks.iter().filter(|t| t.status == TaskStatus::Completed).count();
    let total = tasks.len();
    let percentage = if total > 0 { (completed * 100) / total } else { 0 };

    rsx! {
        span { class: "text-sm text-gray-600", "{completed}/{total} ({percentage}%)" }
    }
}

#[component]
fn BurndownChart(tasks: Vec<Task>) -> Element {
    let completed = tasks.iter().filter(|t| t.status == TaskStatus::Completed).count() as f64;
    let total = tasks.len() as f64;
    let remaining = total - completed;
    let max_estimated = tasks.iter().map(|t| t.estimated_hours.unwrap_or(0.0)).sum::<f64>();

    rsx! {
        div { class: "bg-white border rounded-xl p-6",
            h2 { class: "text-lg font-semibold mb-4", "Burndown Chart" }
            div { class: "space-y-4",
                div {
                    h3 { class: "text-sm font-semibold text-gray-600 mb-2", "Sprint Progress" }
                    div { class: "flex items-center gap-3",
                        div { class: "flex-1 bg-gray-200 rounded-full h-4",
                            div {
                                class: "bg-green-500 h-4 rounded-full transition-all duration-500",
                                style: "width: {max(0.0, (completed / total) * 100.0)}%"
                            }
                        }
                        span { class: "text-sm font-medium", format!("{:.0}%", (completed / total) * 100.0) }
                    }
                }
                div {
                    h3 { class: "text-sm font-semibold text-gray-600 mb-2", "Task Breakdown" }
                    div { class: "grid grid-cols-3 gap-2 text-center",
                        div {
                            div { class: "text-2xl font-bold text-green-600", "{completed}" }
                            div { class: "text-xs text-gray-600", "Completed" }
                        }
                        div {
                            div { class: "text-2xl font-bold text-blue-600", "{remaining}" }
                            div { class: "text-xs text-gray-600", "Remaining" }
                        }
                        div {
                            div { class: "text-2xl font-bold text-gray-900", "{total}" }
                            div { class: "text-xs text-gray-600", "Total" }
                        }
                    }
                }
                div {
                    h3 { class: "text-sm font-semibold text-gray-600 mb-2", "Time Tracking" }
                    div { class: "space-y-2",
                        TimeTrackingRow {
                            label: "Total Estimated",
                            value: format!("{:.1}h", max_estimated),
                            color: "blue",
                        }
                        TimeTrackingRow {
                            label: "Total Actual",
                            value: format!("{:.1}h", tasks.iter().map(|t| t.actual_hours.unwrap_or(0.0)).sum::<f64>()),
                            color: "green",
                        }
                        TimeTrackingRow {
                            label: "Variance",
                            value: format!("{:+.1}h", tasks.iter().map(|t| t.actual_hours.unwrap_or(0.0) - t.estimated_hours.unwrap_or(0.0)).sum::<f64>()),
                            color: if tasks.iter().map(|t| t.actual_hours.unwrap_or(0.0) - t.estimated_hours.unwrap_or(0.0)).sum::<f64>() < 0.0 { "green" } else { "red" },
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TimeTrackingRow(label: String, value: String, color: String) -> Element {
    rsx! {
        div { class: "flex justify-between",
            span { class: "text-sm text-gray-600", "{label}" }
            span { class: "text-sm font-semibold", "{value}" }
        }
    }
}

#[component]
fn ProgressSummary(total: usize, completed: usize, blocked: usize) -> Element {
    let in_progress = total - completed - blocked;
    let completed_pct = if total > 0 { (completed * 100) / total } else { 0 };
    let in_progress_pct = if total > 0 { (in_progress * 100) / total } else { 0 };
    let blocked_pct = if total > 0 { (blocked * 100) / total } else { 0 };

    rsx! {
        div { class: "bg-white border rounded-xl p-6",
            h2 { class: "text-lg font-semibold mb-4", "Overall Progress" }
            div { class: "space-y-4",
                ProgressRing {
                    label: "Completed",
                    count: completed,
                    percentage: completed_pct,
                    color: "green",
                }
                ProgressRing {
                    label: "In Progress",
                    count: in_progress,
                    percentage: in_progress_pct,
                    color: "blue",
                }
                ProgressRing {
                    label: "Blocked",
                    count: blocked,
                    percentage: blocked_pct,
                    color: "red",
                }
            }
        }
    }
}

#[component]
fn ProgressRing(label: String, count: usize, percentage: usize, color: String) -> Element {
    let color_class = format_args!("text-{}", color);
    let fill_class = format_args!("text-{}-600", color);

    rsx! {
        div { class: "flex items-center gap-3",
            svg { class: "w-16 h-16",
                circle {
                    r: "24",
                    cx: "32",
                    cy: "32",
                    fill: "none",
                    stroke: "#e5e7eb",
                    "stroke-width": "4"
                }
                circle {
                    r: "24",
                    cx: "32",
                    cy: "32",
                    fill: "none",
                    stroke: "{color}",
                    "stroke-width": "4",
                    "stroke-dasharray": format!("{}", (percentage as f64) * 1.5),
                    "stroke-dashoffset": format!("{}", 150.0 - (percentage as f64) * 1.5),
                    "stroke-linecap": "round",
                    "transform": "rotate(-90 32 32)"
                }
            }
            div { class: "flex-1",
                div { class: "text-3xl font-bold {color_class}", "{count}" }
                div { class: "text-xs text-gray-600", "{label}" }
                div { class: "text-sm font-medium {fill_class}", "{percentage}%" }
            }
        }
    }
}

#[component]
pub fn SprintBoard<'a>(sprint: &'a Sprint, on_task_complete: EventHandler<Uuid>, selected_task: Signal<Option<Uuid>>) -> Element {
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
        div { class: "bg-white border rounded-xl p-6",
            div { class: "flex items-center justify-between mb-6",
                div {
                    h2 { class: "text-lg font-semibold", "{sprint.name}" }
                    SprintProgress { tasks: sprint.tasks.clone() }
                }
            }

            div { class: "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4",
                for task in sprint.tasks.iter() {
                    TaskCard {
                        key: "{task.id}",
                        task: task.clone(),
                        is_selected: *selected_task.read() == Some(task.id),
                        onclick: on_task_click,
                        on_complete: on_task_complete.clone(),
                    }
                }
            }
        }
    }
}

#[component]
fn TaskCard(task: Task, is_selected: bool, onclick: EventHandler<Uuid>, on_complete: EventHandler<Uuid>) -> Element {
    rsx! {
        div {
            class: format_args!("border-2 rounded-lg p-4 cursor-pointer transition-all hover:shadow-md {}",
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
            div { class: "flex items-center gap-2 mt-3 pt-3 border-t",
                for tag in task.tags.iter() {
                    Tag { label: tag.clone(), color: "gray" }
                }
                div { class: "flex-1" }
                StatusBadge { status: task.status }
                if task.status != TaskStatus::Completed {
                    button {
                        class: "px-3 py-1 text-xs bg-green-600 text-white rounded-md hover:bg-green-700",
                        onclick: move |evt| {
                            evt.stop_propagation();
                            on_complete.call(task.id);
                        },
                        "Complete"
                    }
                }
            }
        }
    }
}
