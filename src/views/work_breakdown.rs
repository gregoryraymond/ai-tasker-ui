use dioxus::prelude::*;
use dioxus_router::Navigator;
use shared::{TaskStatus, TaskPriority, Epic, Feature, UserStory};
use uuid::Uuid;

use crate::{api, routes::Route};
use super::components::*;
use super::planning_tasks::*;

fn use_navigator() -> Navigator<crate::routes::Route> {
    dioxus_router::use_navigator()
}

#[component]
pub fn WorkBreakdown(project_id: String) -> Element {
    let nav = use_navigator();
    let project_id_uuid = use_memo(move || match Uuid::parse_str(&project_id) {
        Ok(id) => Some(id),
        Err(_) => None,
    });
    
    let expanded_epics = use_signal(|| Vec::<Uuid>::new());
    let expanded_features = use_signal(|| Vec::<Uuid>::new());
    let expanded_stories = use_signal(|| Vec::<Uuid>::new());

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
    
    let user_stories = use_memo(move || {
        match &*planning_board.read() {
            Some(Some(Ok(board))) => board.user_stories.clone(),
            _ => Vec::new(),
        }
    });
    
    let completed_count = use_memo(move || {
        let epics = epics.read();
        let features = features.read();
        let stories = user_stories.read();
        let total = epics.len() + features.len() + stories.len();
        let completed = epics.iter().filter(|e| e.status == TaskStatus::Completed).count()
            + features.iter().filter(|f| f.status == TaskStatus::Completed).count()
            + stories.iter().filter(|s| s.status == TaskStatus::Completed).count();
        
        if total == 0 {
            "0%".to_string()
        } else {
            format!("{}%", (completed * 100 / total))
        }
    });

    let on_toggle_epic = {
        let mut expanded_epics = expanded_epics.clone();
        move |id: Uuid| {
            let mut current = expanded_epics.read().clone();
            if current.contains(&id) {
                current.retain(|x| x != &id);
            } else {
                current.push(id);
            }
            expanded_epics.set(current);
        }
    };

    let on_toggle_feature = {
        let mut expanded_features = expanded_features.clone();
        move |id: Uuid| {
            let mut current = expanded_features.read().clone();
            if current.contains(&id) {
                current.retain(|x| x != &id);
            } else {
                current.push(id);
            }
            expanded_features.set(current);
        }
    };

    let on_toggle_story = {
        let mut expanded_stories = expanded_stories.clone();
        move |id: Uuid| {
            let mut current = expanded_stories.read().clone();
            if current.contains(&id) {
                current.retain(|x| x != &id);
            } else {
                current.push(id);
            }
            expanded_stories.set(current);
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
                h1 { class: "text-2xl font-semibold", "Work Breakdown" }
            }

            div { class: "grid grid-cols-1 lg:grid-cols-4 gap-6",
                div { class: "lg:col-span-1 bg-white border rounded-xl p-6",
                    h2 { class: "text-lg font-semibold mb-4", "Summary" }
                    div { class: "space-y-4",
                        SummaryCard {
                            icon: "📚",
                            label: "Epics",
                            value: format!("{}", epics.read().len()),
                            color: "blue",
                        }
                        SummaryCard {
                            icon: "⚡",
                            label: "Features",
                            value: format!("{}", features.read().len()),
                            color: "purple",
                        }
                        SummaryCard {
                            icon: "📖",
                            label: "User Stories",
                            value: format!("{}", user_stories.read().len()),
                            color: "green",
                        }
                        SummaryCard {
                            icon: "✅",
                            label: "Completed",
                            value: completed_count.read().clone(),
                            color: "gray",
                        }
                    }
                }

                div { class: "lg:col-span-3 bg-white border rounded-xl p-6",
                    div { class: "flex items-center justify-between mb-6",
                        h2 { class: "text-lg font-semibold", "Hierarchy Browser" }
                        div { class: "flex gap-2",
                            button {
                                class: "px-3 py-2 border rounded-md text-sm hover:bg-gray-50",
                                "Expand All"
                            }
                            button {
                                class: "px-3 py-2 border rounded-md text-sm hover:bg-gray-50",
                                "Collapse All"
                            }
                        }
                    }
                    div { class: "space-y-4",
                        for epic in epics.read().iter() {
                            EpicTreeNode {
                                key: "{epic.id}",
                                epic: epic.clone(),
                                is_expanded: expanded_epics.read().contains(&epic.id),
                                features: features.read().iter().filter(|f| f.epic_id == epic.id).cloned().collect(),
                                user_stories: user_stories.read().iter().filter(|s| features.read().iter().any(|f| f.id == s.feature_id)).cloned().collect(),
                                on_toggle: on_toggle_epic,
                                expanded_features: expanded_features.clone(),
                                expanded_stories: expanded_stories.clone(),
                                on_toggle_feature: on_toggle_feature,
                                on_toggle_story: on_toggle_story,
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SummaryCard(icon: String, label: String, value: String, color: String) -> Element {
    rsx! {
        div { class: "flex items-center gap-3 p-3 bg-gray-50 rounded-lg",
            span { class: "text-2xl", "{icon}" }
            div { class: "flex-1",
                div { class: "text-xs text-gray-600", "{label}" }
                div { class: "text-2xl font-bold", "{value}" }
            }
        }
    }
}

#[component]
fn EpicTreeNode(
    epic: Epic,
    is_expanded: bool,
    features: Vec<Feature>,
    user_stories: Vec<UserStory>,
    on_toggle: EventHandler<Uuid>,
    expanded_features: Signal<Vec<Uuid>>,
    expanded_stories: Signal<Vec<Uuid>>,
    on_toggle_feature: EventHandler<Uuid>,
    on_toggle_story: EventHandler<Uuid>,
) -> Element {
    rsx! {
        div { class: "border rounded-lg",
            div { class: "flex items-center gap-3 p-4 cursor-pointer hover:bg-gray-50 transition-colors",
                onclick: move |_| on_toggle.call(epic.id),
                span { class: "text-xl", if is_expanded { "▼" } else { "▶" } }
                div { class: "flex-1",
                    div { class: "flex items-center gap-2",
                        h3 { class: "font-semibold", "{epic.title}" }
                        PriorityBadge { priority: epic.priority }
                    }
                    if let Some(desc) = &epic.description {
                        p { class: "text-sm text-gray-600 mt-1", "{desc}" }
                    }
                }
                StatusBadge { status: epic.status }
            }
            if is_expanded {
                div { class: "border-t p-4 space-y-3 ml-4",
                    for feature in features.iter() {
                        FeatureTreeNode {
                            key: "{feature.id}",
                            feature: feature.clone(),
                            is_expanded: expanded_features.read().contains(&feature.id),
                            user_stories: user_stories.iter().filter(|s| s.feature_id == feature.id).cloned().collect(),
                            on_toggle: on_toggle_feature,
                            expanded_stories: expanded_stories.clone(),
                            on_toggle_story: on_toggle_story,
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn FeatureTreeNode(
    feature: Feature,
    is_expanded: bool,
    user_stories: Vec<UserStory>,
    on_toggle: EventHandler<Uuid>,
    expanded_stories: Signal<Vec<Uuid>>,
    on_toggle_story: EventHandler<Uuid>,
) -> Element {
    rsx! {
        div { class: "border rounded-lg",
            div { class: "flex items-center gap-3 p-3 cursor-pointer hover:bg-gray-50 transition-colors",
                onclick: move |_| on_toggle.call(feature.id),
                span { class: "text-lg", if is_expanded { "▼" } else { "▶" } }
                div { class: "flex-1",
                    h4 { class: "font-medium text-sm", "{feature.title}" }
                    if let Some(desc) = &feature.description {
                        p { class: "text-xs text-gray-600 mt-1", "{desc}" }
                    }
                }
                StatusBadge { status: feature.status }
            }
            if is_expanded {
                div { class: "border-t p-3 space-y-2 ml-4",
                    for story in user_stories.iter() {
                        StoryTreeNode {
                            key: "{story.id}",
                            story: story.clone(),
                            is_expanded: expanded_stories.read().contains(&story.id),
                            on_toggle: on_toggle_story,
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn StoryTreeNode(story: UserStory, is_expanded: bool, on_toggle: EventHandler<Uuid>) -> Element {
    rsx! {
        div { class: "border rounded-lg",
            div { class: "flex items-center gap-3 p-3 cursor-pointer hover:bg-gray-50 transition-colors",
                onclick: move |_| on_toggle.call(story.id),
                span { class: "text-base", if is_expanded { "▼" } else { "▶" } }
                div { class: "flex-1",
                    h5 { class: "font-medium text-sm", "{story.title}" }
                }
                StatusBadge { status: story.status }
            }
            if is_expanded {
                div { class: "border-t p-3 space-y-2 ml-4",
                    div { class: "text-xs text-gray-600",
                        p { class: "mb-2", "{story.description}" }
                        if let Some(criteria) = &story.acceptance_criteria {
                            div {
                                strong { "Acceptance Criteria:" }
                                p { "{criteria}" }
                            }
                        }
                    }
                    div { class: "flex gap-3 pt-2 border-t",
                        div {
                            span { class: "text-xs text-gray-600", "Priority: " }
                            PriorityBadge { priority: story.priority }
                        }
                        div {
                            span { class: "text-xs text-gray-600", "Story Points: " }
                            span { class: "font-semibold", if let Some(points) = story.story_points { format!("{}", points) } else { "N/A" } }
                        }
                    }
                }
            }
        }
    }
}
