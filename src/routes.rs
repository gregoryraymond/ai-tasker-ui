use dioxus::prelude::*;
use dioxus_router::Routable;

use crate::views;

#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[layout(views::Layout)]
    #[route("/")]
    Dashboard {},

    #[route("/projects/:project_id")]
    Project { project_id: String },

    #[route("/projects/:project_id/planning")]
    PlanningOverview { project_id: String },

    #[route("/projects/:project_id/planning/conversation")]
    PlanningConversation { project_id: String },

    #[route("/projects/:project_id/planning/prd")]
    PRDDocument { project_id: String },

    #[route("/projects/:project_id/planning/breakdown")]
    WorkBreakdown { project_id: String },

    #[route("/projects/:project_id/planning/board")]
    PlanningBoard { project_id: String },

    #[route("/projects/:project_id/development")]
    DevelopmentBoard { project_id: String },

    #[route("/projects/:project_id/implementation")]
    ImplementationDashboard { project_id: String },

    #[route("/settings/tools")]
    ToolsSettings {},

    #[route("/settings/mcp")]
    McpSettings {},

    #[end_layout]
    #[route("/:..route")]
    NotFound { route: Vec<String> },
}

#[component]
pub fn Dashboard() -> Element {
    rsx! { views::dashboard::Dashboard {} }
}

#[component]
pub fn Project(project_id: String) -> Element {
    rsx! { views::project::Project { project_id } }
}

#[component]
pub fn PlanningOverview(project_id: String) -> Element {
    rsx! { views::planning::PlanningOverview { project_id } }
}

#[component]
pub fn PlanningConversation(project_id: String) -> Element {
    rsx! { views::planning::PlanningConversation { project_id } }
}

#[component]
pub fn PRDDocument(project_id: String) -> Element {
    rsx! { views::planning::PRDDocument { project_id } }
}

#[component]
pub fn WorkBreakdown(project_id: String) -> Element {
    rsx! { views::work_breakdown::WorkBreakdown { project_id } }
}

#[component]
pub fn PlanningBoard(project_id: String) -> Element {
    rsx! { views::planning_board::PlanningBoard { project_id } }
}

#[component]
pub fn ImplementationDashboard(project_id: String) -> Element {
    rsx! { views::implementation::ImplementationDashboard { project_id } }
}

#[component]
pub fn DevelopmentBoard(project_id: String) -> Element {
    rsx! { views::development::DevelopmentBoard { project_id } }
}

#[component]
pub fn ToolsSettings() -> Element {
    rsx! { views::tools::ToolsSettings {} }
}

#[component]
pub fn McpSettings() -> Element {
    rsx! { views::mcp::McpSettings {} }
}

#[component]
pub fn NotFound(route: Vec<String>) -> Element {
    let joined = route.join("/");
    rsx! {
        div { class: "text-sm text-gray-600",
            div { class: "font-semibold text-gray-900", "Not found" }
            div { class: "mt-2", "/{joined}" }
        }
    }
}
