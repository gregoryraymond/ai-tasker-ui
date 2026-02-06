use dioxus::prelude::*;
use dioxus_router::Navigator;
use shared::{Epic, Feature, Task, TaskStatus};
use uuid::Uuid;

use crate::{api, routes::Route};
use super::components::*;

fn use_navigator() -> Navigator<crate::routes::Route> {
    dioxus_router::use_navigator()
}

#[component]
pub fn PlanningBoard(project_id: String) -> Element {
    let nav = use_navigator();
    let project_id_uuid = use_memo(move || match Uuid::parse_str(&project_id) {
        Ok(id) => Some(id),
        Err(_) => None,
    });
    
    let mut selected_node = use_signal(|| None as Option<String>);
    let mut show_labels = use_signal(|| true);
    let mut layout_mode = use_signal(|| "hierarchical");
    let mut toast = use_signal(|| None as Option<(String, ToastType)>);

    let planning_board = use_resource(move || {
        let id = project_id_uuid.read().clone();
        async move {
            if let Some(id) = id {
                Some(api::get_planning_board(id).await)
            } else {
                None
            }
        }
    });
    
    let epics = use_memo(move || {
        match &*planning_board.read() {
            Some(Some(Ok(board))) => board.epics.clone(),
            _ => Vec::new(),
        }
    });
    
    let features = use_memo(move || {
        match &*planning_board.read() {
            Some(Some(Ok(board))) => board.features.clone(),
            _ => Vec::new(),
        }
    });
    
    let tasks = use_memo(move || {
        match &*planning_board.read() {
            Some(Some(Ok(board))) => board.tasks.clone(),
            _ => Vec::new(),
        }
    });

    let on_node_click = {
        let mut selected_node = selected_node.clone();
        move |node_id: String| {
            selected_node.set(Some(node_id));
        }
    };

    let on_export = {
        let mut toast = toast.clone();
        move |_| {
            toast.set(Some(("Planning board exported successfully".to_string(), ToastType::Success)));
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
                h1 { class: "text-2xl font-semibold", "Planning Board" }
            }

            div { class: "grid grid-cols-1 lg:grid-cols-4 gap-6",
                div { class: "lg:col-span-3 bg-white border rounded-xl",
                    div { class: "px-6 py-4 border-b flex items-center justify-between",
                        div {
                            h2 { class: "text-lg font-semibold", "Visual Planning" }
                            p { class: "text-sm text-gray-600 mt-1", "Interactive task relationship graph" }
                        }
                        div { class: "flex gap-2",
                            BoardControlButton {
                                icon: "🔲",
                                label: "Hierarchy",
                                active: *layout_mode.read() == "hierarchical",
                                onclick: EventHandler::new(move |_| layout_mode.set("hierarchical")),
                            }
                            BoardControlButton {
                                icon: "📊",
                                label: "Graph",
                                active: *layout_mode.read() == "graph",
                                onclick: EventHandler::new(move |_| layout_mode.set("graph")),
                            }
                            BoardControlButton {
                                icon: "🏷️",
                                label: if *show_labels.read() { "Labels" } else { "No Labels" },
                                active: *show_labels.read(),
                                onclick: EventHandler::new(move |_| {
                                    let current = *show_labels.read();
                                    show_labels.set(!current);
                                }),
                            }
                            button {
                                class: "px-3 py-2 border rounded-md text-sm hover:bg-gray-50",
                                onclick: on_export,
                                "Export"
                            }
                        }
                    }

                    div { class: "p-6 min-h-[600px] bg-gray-50 border-t",
                        if *layout_mode.read() == "hierarchical" {
                            HierarchicalView {
                                epics: epics.read().clone(),
                                features: features.read().clone(),
                                tasks: tasks.read().clone(),
                                show_labels: *show_labels.read(),
                                selected_node: selected_node.read().clone(),
                                on_node_click: on_node_click,
                            }
                        } else {
                            GraphView {
                                epics: epics.read().clone(),
                                features: features.read().clone(),
                                tasks: tasks.read().clone(),
                                show_labels: *show_labels.read(),
                                selected_node: selected_node.read().clone(),
                                on_node_click: on_node_click,
                            }
                        }
                    }
                }

                div { class: "lg:col-span-1",
                    if let Some(node_id) = selected_node.read().as_ref() {
                        NodeDetailPanel {
                            node_id: node_id.clone(),
                            epics: epics.read().clone(),
                            features: features.read().clone(),
                            tasks: tasks.read().clone(),
                            on_close: move |_| selected_node.set(None),
                        }
                    } else {
                        EmptyState {
                            icon: "🔍",
                            title: "Select a node".to_string(),
                            description: "Click on any node to view its details and connections.".to_string(),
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
fn BoardControlButton(icon: String, label: String, active: bool, onclick: EventHandler<MouseEvent>) -> Element {
    rsx! {
        button {
            class: format_args!("px-3 py-2 rounded-md text-sm transition-colors {}",
                if active { "bg-gray-900 text-white" } else { "border hover:bg-gray-50" }
            ),
            onclick: move |e| onclick.call(e),
            span { class: "mr-1", "{icon}" }
            "{label}"
        }
    }
}

#[component]
fn HierarchicalView(
    epics: Vec<Epic>,
    features: Vec<Feature>,
    tasks: Vec<Task>,
    show_labels: bool,
    selected_node: Option<String>,
    on_node_click: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "h-full overflow-auto",
            div { class: "space-y-6",
                for (idx, epic) in epics.iter().enumerate() {
                    div { class: "border-2 border-blue-300 rounded-lg p-4 bg-white",
                        div { class: "flex items-center gap-3 mb-3",
                            div { class: "w-4 h-4 rounded-full bg-blue-500" }
                            h3 { class: "font-semibold", "{epic.title}" }
                            BoardStatusBadge { status: epic.status }
                        }
                        if show_labels {
                            if let Some(desc) = &epic.description {
                                p { class: "text-sm text-gray-600 mb-3", "{desc}" }
                            }
                        }

                        let epic_features: Vec<_> = features.iter().filter(|f| f.epic_id == epic.id).cloned().collect();
                        if !epic_features.is_empty() {
                            div { class: "space-y-3 ml-6",
                                for feature in epic_features.iter() {
                                    div { class: "border border-purple-300 rounded-lg p-3 bg-purple-50",
                                        div { class: "flex items-center gap-2 mb-2",
                                            div { class: "w-3 h-3 rounded-full bg-purple-500" }
                                            h4 { class: "font-medium text-sm", "{feature.title}" }
                                            BoardStatusBadge { status: feature.status }
                                        }
                                        if show_labels {
                                            if let Some(desc) = &feature.description {
                                                p { class: "text-xs text-gray-600 mb-2", "{desc}" }
                                            }
                                        }

                                        let feature_tasks: Vec<_> = tasks.iter().filter(|t| t.feature_id == Some(feature.id)).cloned().collect();
                                        if !feature_tasks.is_empty() {
                                            div { class="space-y-2 ml-4",
                                                for task in feature_tasks.iter() {
                                                    div {
                                                        class: format_args!("border border-green-300 rounded-lg p-3 cursor-pointer hover:shadow-md transition-shadow {}",
                                                            if *selected_node.as_ref() == Some(format!("task_{}", task.id)) { "ring-2 ring-green-500 bg-green-50" } else { "bg-green-50" }
                                                        ),
                                                        onclick: move |_| on_node_click.call(format!("task_{}", task.id)),
                                                        div { class: "flex items-center gap-2 mb-1",
                                                            div { class: "w-2 h-2 rounded-full bg-green-500" }
                                                            h5 { class: "font-medium text-xs", "{task.title}" }
                                                        }
                                                        if show_labels {
                                                            if let Some(desc) = &task.description {
                                                                p { class: "text-xs text-gray-600", "{desc}" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn GraphView(
    epics: Vec<Epic>,
    features: Vec<Feature>,
    tasks: Vec<Task>,
    show_labels: bool,
    selected_node: Option<String>,
    on_node_click: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "h-full relative",
            svg {
                class: "w-full h-full",
                viewBox: "0 0 800 600",
                for (idx, epic) in epics.iter().enumerate() {
                    g {
                        class: "cursor-pointer",
                        onclick: move |_| on_node_click.call(format!("epic_{}", epic.id)),
                        rect {
                            x: format!("{}", 100 + (idx % 2) * 300),
                            y: format!("{}", 50 + (idx / 2) * 250),
                            width: "280",
                            height: "120",
                            class: format_args!("fill-blue-100 stroke-blue-500 stroke-2 {}",
                                if *selected_node.as_ref() == Some(format!("epic_{}", epic.id)) { "stroke-blue-700 stroke-4" } else { "" }
                            ),
                            rx: "8"
                        }
                        text {
                            x: format!("{}", 240 + (idx % 2) * 300),
                            y: format!("{}", 110 + (idx / 2) * 250),
                            "font-size": "14",
                            "fill": "#1e293b",
                            "text-anchor": "middle",
                            "font-weight": "bold",
                            "{epic.title}"
                        }
                        if show_labels {
                            text {
                                x: format!("{}", 240 + (idx % 2) * 300),
                                y: format!("{}", 140 + (idx / 2) * 250),
                                "font-size": "11",
                                "fill": "#6b7280",
                                "text-anchor": "middle",
                                epic.description.as_ref().map(|d| &d[..=20.min(d.len())]).unwrap_or("")
                            }
                        }
                        BoardStatusIndicator {
                            x: format!("{}", 350 + (idx % 2) * 300),
                            y: format!("{}", 100 + (idx / 2) * 250),
                            status: epic.status,
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn BoardStatusBadge(status: TaskStatus) -> Element {
    let (color_class, icon) = match status {
        TaskStatus::New => ("bg-gray-100 text-gray-800", "○"),
        TaskStatus::InProgress => ("bg-blue-100 text-blue-800", "⋯"),
        TaskStatus::Completed => ("bg-green-100 text-green-800", "✓"),
        TaskStatus::Blocked => ("bg-red-100 text-red-800", "✕"),
        TaskStatus::Cancelled => ("bg-gray-100 text-gray-800", "—"),
    };
    rsx! {
        span { class: "text-xs px-2 py-1 rounded-full {color_class}", "{icon}" }
    }
}

#[component]
fn BoardStatusIndicator(x: String, y: String, status: TaskStatus) -> Element {
    let color = match status {
        TaskStatus::New => "#9ca3af",
        TaskStatus::InProgress => "#3b82f6",
        TaskStatus::Completed => "#10b981",
        TaskStatus::Blocked => "#ef4444",
        TaskStatus::Cancelled => "#6b7280",
    };
    rsx! {
        circle {
            cx: x,
            cy: y,
            r: "8",
            fill: color,
            stroke: "white",
            "stroke-width": "2"
        }
    }
}

#[component]
fn NodeDetailPanel(
    node_id: String,
    epics: Vec<Epic>,
    features: Vec<Feature>,
    tasks: Vec<Task>,
    on_close: EventHandler<()>,
) -> Element {
    let node_data = use_memo(move || {
        if let Some(task_id_str) = node_id.strip_prefix("task_") {
            task_id_str.parse::<Uuid>().ok()
                .and_then(|id| tasks.iter().find(|t| t.id == id))
                .map(|task| {
                    format!(
                        "Task: {}\n\nDescription: {}\n\nStatus: {:?}\nPriority: {:?}\n\nEstimated: {}h\nActual: {}h",
                        task.title,
                        task.description.as_ref().unwrap_or(&"N/A".to_string()),
                        task.status,
                        task.priority,
                        task.estimated_hours.unwrap_or(0.0),
                        task.actual_hours.unwrap_or(0.0)
                    )
                })
        } else if node_id.starts_with("epic_") {
            node_id.strip_prefix("epic_").unwrap()
                .parse::<Uuid>().ok()
                .and_then(|id| epics.iter().find(|e| e.id == id))
                .map(|epic| {
                    format!(
                        "Epic: {}\n\nDescription: {}\n\nStatus: {:?}\nPriority: {:?}",
                        epic.title,
                        epic.description.as_ref().unwrap_or(&"N/A".to_string()),
                        epic.status,
                        epic.priority
                    )
                })
        } else {
            None
        }
    });

    rsx! {
        div { class: "bg-white border rounded-xl p-6",
            div { class: "flex items-center justify-between mb-6",
                h2 { class: "text-xl font-semibold", "Node Details" }
                button {
                    class: "text-gray-600 hover:text-gray-900",
                    onclick: move |_| on_close.call(()),
                    "✕"
                }
            }

            if let Some(data) = node_data.read().as_ref() {
                div { class: "space-y-4",
                    div {
                        h3 { class: "text-sm font-semibold text-gray-600 mb-2", "Node Information" }
                        p { class: "text-sm whitespace-pre-wrap", "{data}" }
                    }
                }
            } else {
                div { class: "text-center py-8 text-gray-500", "Node not found" }
            }
        }
    }
}
