use dioxus::prelude::*;
use dioxus_router::Navigator;
use shared::{PlanningState, ChatRole, PlanningMessage, TaskStatus, TaskPriority, Epic, Feature, UserStory};
use uuid::Uuid;

use crate::{api, routes::Route};
use super::components::*;
use super::planning_tasks::*;

use web_sys::wasm_bindgen::JsCast;

fn use_navigator() -> Navigator<crate::routes::Route> {
    dioxus_router::use_navigator()
}

fn export_as_markdown(content: &str) -> Result<(), String> {
    let encoded = urlencoding::encode_binary(content.as_bytes());
    let data_url = format!("data:text/markdown;charset=utf-8,{}", encoded);
    let window = web_sys::window()
        .ok_or("Failed to get window")?;
    
    let document = window.document()
        .ok_or("Failed to get document")?;
    
    let anchor = document.create_element("a")
        .map_err(|e| format!("Failed to create anchor: {:?}", e))?
        .dyn_into::<web_sys::HtmlAnchorElement>()
        .map_err(|e| format!("Failed to cast to anchor: {:?}", e))?;
    
    anchor.set_href(&data_url);
    anchor.set_download("prd.md");
    anchor.click();
    
    Ok(())
}

#[component]
pub fn PlanningOverview(project_id: String) -> Element {
    let nav = use_navigator();
    let project_id_clone = project_id.clone();
    let parsed_id = use_memo(move || Uuid::parse_str(&project_id_clone).ok());
    
    let project = use_resource(move || {
        let id = parsed_id.read().clone();
        async move {
            if let Some(id) = id {
                Some(api::get_project(id).await)
            } else {
                None
            }
        }
    });
    
    let epics = use_resource(move || {
        let id = parsed_id.read().clone();
        async move {
            if let Some(id) = id {
                Some(api::list_epics(id).await)
            } else {
                None
            }
        }
    });
    
    let prd = use_resource(move || {
        let id = parsed_id.read().clone();
        async move {
            if let Some(id) = id {
                Some(api::get_prd(id).await)
            } else {
                None
            }
        }
    });
    
    let planning_conversation = use_resource(move || {
        let id = parsed_id.read().clone();
        async move {
            if let Some(id) = id {
                Some(api::get_planning_conversation(id).await)
            } else {
                None
            }
        }
    });

    let on_start_planning = {
        let project_id = project_id.clone();
        let nav = nav.clone();
        let parsed_id = parsed_id.clone();
        move |_| {
            if let Some(id) = parsed_id.read().clone() {
                let nav = nav.clone();
                let id = id.clone();
                let project_id = project_id.clone();
                spawn(async move {
                    let _ = api::set_planning_state(id, shared::SetPlanningStateRequest {
                        state: shared::PlanningState::Planning,
                    }).await;
                    nav.push(Route::PlanningConversation { project_id });
                });
            }
        }
    };
    
    let on_view_breakdown = {
        let project_id = project_id.clone();
        let nav = nav.clone();
        let parsed_id = parsed_id.clone();
        move |_| {
            if let Some(id) = parsed_id.read().clone() {
                let nav = nav.clone();
                let id = id.clone();
                let project_id = project_id.clone();
                spawn(async move {
                    let _ = api::set_planning_state(id, shared::SetPlanningStateRequest {
                        state: shared::PlanningState::Breakdown,
                    }).await;
                    nav.push(Route::WorkBreakdown { project_id });
                });
            }
        }
    };
    
    let on_view_implementation = {
        let project_id = project_id.clone();
        let nav = nav.clone();
        move |_| {
            nav.push(Route::ImplementationDashboard { project_id: project_id.clone() });
        }
    };

    rsx! {
        ToastContainer {}
        div { class: "max-w-6xl mx-auto",
            div { class: "mb-6",
                button {
                    class: "text-sm text-gray-700 hover:text-gray-900",
                    onclick: move |_| {
                        nav.replace(Route::Dashboard {});
                    },
                    "← Back to Projects"
                }
            }

            match &*project.read() {
                Some(Some(Ok(proj))) => rsx! {
                    div { class: "bg-white border rounded-xl p-8",
                        div { class: "flex items-start gap-6",
                            div { class: "flex-1",
                                h1 { class: "text-3xl font-bold mb-2", "{proj.name}" }
                                div { class: "flex items-center gap-2 text-sm text-gray-600 mb-6",
                                    span { class: "flex items-center gap-1",
                                        span { "📁" }
                                        span { "{proj.root_path}" }
                                    }
                                    span { "•" }
                                    span { class: "flex items-center gap-1",
                                        match proj.cli {
                                            shared::CliKind::ClaudeCode => rsx! { "🤖 Claude Code" },
                                            shared::CliKind::CursorCli => rsx! { "🤖 Cursor CLI" },
                                            shared::CliKind::Codex => rsx! { "🤖 Codex" },
                                        }
                                    }
                                }
                            }

                            div { class: "w-80 border-l pl-6",
                                h3 { class: "text-lg font-semibold mb-3", "Planning Status" }
                                div { class: "space-y-2",
                                    StatusItem {
                                        label: "Current Phase",
                                        value: match proj.planning_state {
                                            PlanningState::Overview => "Overview",
                                            PlanningState::Planning => "Planning",
                                            PlanningState::Breakdown => "Work Breakdown",
                                            PlanningState::Implementation => "Implementation",
                                        },
                                        icon: "📋",
                                    }
                                    StatusItem {
                                        label: "Planning Progress",
                                        value: get_progress_display(proj.planning_state),
                                        icon: "📊",
                                    }
                                }
                            }
                        }

                        div { class: "mt-8 pt-8 border-t",
                            h2 { class: "text-xl font-semibold mb-4", "Project Overview" }
                            div { class: "grid grid-cols-1 md:grid-cols-3 gap-6 mb-8",
                                OverviewCard {
                                    icon: "🎯",
                                    title: "Goals",
                                    description: "Define your project objectives and success criteria.",
                                }
                                OverviewCard {
                                    icon: "⚙️",
                                    title: "Technology",
                                    description: "Specify your preferred tech stack and frameworks.",
                                }
                                OverviewCard {
                                    icon: "🎨",
                                    title: "Style & Customization",
                                    description: "Describe architectural patterns and design preferences.",
                                }
                            }

                            div { class: "flex justify-center gap-4",
                                button {
                                    class: "bg-gray-900 text-white rounded-lg px-8 py-4 text-lg font-semibold hover:bg-gray-800 transition-colors",
                                    onclick: on_start_planning,
                                    "Start Planning"
                                }
                                if proj.planning_state == PlanningState::Breakdown || proj.planning_state == PlanningState::Implementation {
                                    button {
                                        class: "bg-white border border-gray-300 text-gray-700 rounded-lg px-8 py-4 text-lg font-semibold hover:bg-gray-50 transition-colors",
                                        onclick: on_view_breakdown,
                                        "View Breakdown"
                                    }
                                }
                                if proj.planning_state == PlanningState::Implementation {
                                    button {
                                        class: "bg-white border border-gray-300 text-gray-700 rounded-lg px-8 py-4 text-lg font-semibold hover:bg-gray-50 transition-colors",
                                        onclick: on_view_implementation,
                                        "View Implementation"
                                    }
                                }
                            }
                        }
                    }
                },
                Some(Some(Err(e))) => rsx! {
                    EmptyState {
                        icon: "❌",
                        title: "Error loading project".to_string(),
                        description: format!("Failed to load project data: {}", e),
                        action_label: None,
                        on_action: None,
                    }
                },
                _ => rsx! {
                    div { class: "flex items-center justify-center p-8", "Loading..." }
                }
            }
        }
    }
}

#[component]
fn StatusItem(label: String, value: String, icon: String) -> Element {
    rsx! {
        div { class: "flex items-center gap-3 p-3 bg-gray-50 rounded-lg",
            span { class: "text-2xl", "{icon}" }
            div { class: "flex-1",
                div { class: "text-xs text-gray-600", "{label}" }
                div { class: "font-semibold", "{value}" }
            }
        }
    }
}

#[component]
fn OverviewCard(icon: String, title: String, description: String) -> Element {
    rsx! {
        div { class: "bg-gray-50 border rounded-lg p-6 hover:bg-gray-100 transition-colors cursor-pointer",
            div { class: "text-4xl mb-3", "{icon}" }
            h3 { class: "text-lg font-semibold mb-2", "{title}" }
            p { class: "text-sm text-gray-600", "{description}" }
        }
    }
}

fn get_progress_display(state: PlanningState) -> &'static str {
    match state {
        PlanningState::Overview => "Not started",
        PlanningState::Planning => "In progress",
        PlanningState::Breakdown => "Breaking down work",
        PlanningState::Implementation => "Ready to implement",
    }
}

#[component]
pub fn PlanningConversation(project_id: String) -> Element {
    let nav = use_navigator();
    let project_id_clone = project_id.clone();
    let project_id_uuid = use_memo(move || match Uuid::parse_str(&project_id_clone) {
        Ok(id) => Some(id),
        Err(_) => None,
    });

    let input = use_signal(String::new);
    let conversation = use_resource(move || {
        let id = project_id_uuid.read().clone();
        async move {
            if let Some(id) = id {
                Some(api::get_planning_conversation(id).await)
            } else {
                None
            }
        }
    });
    let is_ai_typing = use_signal(|| false);
    let toast = use_signal(|| None as Option<(String, ToastType)>);

    let on_send = {
        let mut input = input.clone();
        let mut is_ai_typing = is_ai_typing.clone();
        let mut toast = toast.clone();
        let conversation = conversation.clone();
        let project_id_uuid = project_id_uuid.clone();
        move |_| {
            let content = input.read().trim().to_string();
            if content.is_empty() {
                return;
            }
            input.set(String::new());
            is_ai_typing.set(true);

            let conversation_id = conversation.read().as_ref()
                .and_then(|o| o.as_ref())
                .and_then(|r| r.as_ref().ok())
                .map(|c| c.id);
            let project_id = project_id_uuid.read().clone();

            spawn(async move {
                if let (Some(conversation_id), Some(_project_id)) = (conversation_id, project_id) {
                    match api::send_planning_message(conversation_id, shared::SendPlanningMessageRequest {
                        content: content.clone(),
                        question_type: Some(get_question_type(&content)),
                        answer: None,
                    }).await {
                        Ok(_) => {
                            is_ai_typing.set(false);
                        }
                        Err(e) => {
                            is_ai_typing.set(false);
                            toast.set(Some(("Failed to send message".to_string(), ToastType::Error)));
                        }
                    }
                } else {
                    is_ai_typing.set(false);
                }
            });
        }
    };

    let on_generate_tasks = {
        let nav = nav.clone();
        let project_id_for_nav = project_id.clone();
        let mut toast = toast.clone();
        move |_| {
            toast.set(Some(("Planning tasks generated successfully".to_string(), ToastType::Success)));
            nav.push(Route::WorkBreakdown { project_id: project_id_for_nav.clone() });
        }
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
                h1 { class: "text-2xl font-semibold", "Project Planning" }
            }

            div { class: "grid grid-cols-1 lg:grid-cols-3 gap-6",
                div { class: "lg:col-span-2 bg-white border rounded-xl flex flex-col",
                    div { class: "px-6 py-4 border-b",
                        h2 { class: "text-lg font-semibold", "Planning Conversation" }
                        p { class: "text-sm text-gray-600", "Answer AI questions to refine your project requirements" }
                    }
                    div { class: "flex-1 p-6 space-y-4 overflow-auto",
                        match &*conversation.read() {
                            Some(Some(Ok(conv))) => rsx! {
                                for msg in conv.messages.iter() {
                                    PlanningMessageItem { key: "{msg.id}", message: msg.clone() }
                                }
                            },
                            Some(Some(Err(e))) => rsx! {
                                div { class: "text-red-500", "Error loading conversation: {e}" }
                            },
                            _ => rsx! {}
                        }
                        if *is_ai_typing.read() {
                            div { class: "flex items-center gap-2 text-gray-600",
                                div { class: "animate-pulse", "AI is typing..." }
                            }
                        }
                    }
                    div { class: "px-6 py-4 border-t",
                        div { class: "flex gap-3",
                            textarea {
                                class: "flex-1 border rounded-lg px-4 py-3 resize-none",
                                placeholder: "Describe your requirements or ask questions...",
                                value: "{input}",
                                oninput: move |evt| {
                                    let mut input = input.clone();
                                    input.set(evt.value());
                                },
                            }
                            button {
                                class: "bg-gray-900 text-white rounded-lg px-6 py-3 font-medium hover:bg-gray-800",
                                onclick: on_send,
                                "Send"
                            }
                        }
                    }
                }

                div { class: "bg-white border rounded-xl p-6",
                    h3 { class: "text-lg font-semibold mb-4", "Planning Tasks" }
                    div { class: "space-y-3",
                        PlanningTaskItem {
                            icon: "🎯",
                            title: "Define project goals",
                            status: "completed",
                        }
                        PlanningTaskItem {
                            icon: "⚙️",
                            title: "Specify technology preferences",
                            status: "completed",
                        }
                        PlanningTaskItem {
                            icon: "🎨",
                            title: "Describe style & customization",
                            status: "in_progress",
                        }
                        PlanningTaskItem {
                            icon: "📋",
                            title: "Generate PRD document",
                            status: "pending",
                        }
                    }

                    div { class: "mt-6 pt-6 border-t",
                        button {
                            class: "w-full bg-gray-900 text-white rounded-lg py-3 font-medium hover:bg-gray-800 disabled:opacity-50",
                            disabled: false,
                            onclick: on_generate_tasks,
                            "Generate Planning Tasks"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn PlanningMessageItem(message: PlanningMessage) -> Element {
    let is_user = message.role == ChatRole::User;
    rsx! {
        div { class: if is_user { "flex justify-end" } else { "flex justify-start" },
            div { class: format_args!("max-w-[80%] rounded-xl px-4 py-3 {}",
                if is_user { "bg-gray-900 text-white" } else { "bg-gray-100 text-gray-900" }
            ),
                if let Some(q_type) = &message.question_type {
                    div { class: "text-xs text-gray-500 mb-2 font-medium",
                        match q_type.as_str() {
                            "technology" => "📋 Technology Question",
                            "goals" => "🎯 Goals Question",
                            "style" => "🎨 Style Question",
                            "customization" => "⚙️ Customization Question",
                            _ => "❓ Question",
                        }
                    }
                }
                p { class: "text-sm whitespace-pre-wrap", "{message.content}" }
            }
        }
    }
}

#[component]
fn PlanningTaskItem(icon: String, title: String, status: String) -> Element {
    let status_class = match status.as_str() {
        "completed" => "bg-green-100 text-green-800",
        "in_progress" => "bg-blue-100 text-blue-800",
        _ => "bg-gray-100 text-gray-600",
    };

    let status_icon = match status.as_str() {
        "completed" => "✓",
        "in_progress" => "⋯",
        _ => "○",
    };

    rsx! {
        div { class: "flex items-center gap-3 p-3 bg-gray-50 rounded-lg",
            span { class: "text-xl", "{icon}" }
            span { class: "flex-1 text-sm", "{title}" }
            span { class: "text-xs px-2 py-1 rounded-full {status_class}", "{status_icon}" }
        }
    }
}

fn generate_ai_response(user_input: &str) -> String {
    let input_lower = user_input.to_lowercase();

    if input_lower.contains("technology") || input_lower.contains("tech") || input_lower.contains("stack") {
        "I understand you want to specify technology preferences. What technologies or frameworks would you prefer to use for this project? For example:\n\n• Frontend: React, Vue, Svelte\n• Backend: Node.js, Python, Rust\n• Database: PostgreSQL, MongoDB, SQLite\n• Deployment: Docker, Kubernetes, Vercel".to_string()
    } else if input_lower.contains("goal") || input_lower.contains("objective") {
        "What are the main objectives for this project? Consider:\n\n• Primary business goals\n• Success metrics\n• Target users or audience\n• Timeline constraints\n• Budget considerations".to_string()
    } else if input_lower.contains("style") || input_lower.contains("design") || input_lower.contains("architect") {
        "What architectural styles and design patterns do you prefer? Think about:\n\n• Code structure and organization\n• Naming conventions\n• Design patterns (MVC, clean architecture, etc.)\n• UI/UX preferences\n• Accessibility requirements\n• Performance considerations".to_string()
    } else if input_lower.contains("custom") || input_lower.contains("prefer") {
        "What specific customizations or preferences do you have? For example:\n\n• Specific libraries or frameworks\n• Code formatting preferences\n• Documentation style\n• Testing approach\n• Deployment strategy".to_string()
    } else {
        "That's a great point! Let me help you plan this project effectively. Could you tell me more about:\n\n1. What are the main goals and objectives?\n2. What technologies would you like to use?\n3. Are there any specific architectural patterns or styles you prefer?\n4. What customizations or special requirements do you need?".to_string()
    }
}

fn get_question_type(input: &str) -> String {
    let input_lower = input.to_lowercase();
    if input_lower.contains("technology") || input_lower.contains("tech") || input_lower.contains("stack") {
        "technology".to_string()
    } else if input_lower.contains("goal") || input_lower.contains("objective") {
        "goals".to_string()
    } else if input_lower.contains("style") || input_lower.contains("design") || input_lower.contains("architect") {
        "style".to_string()
    } else if input_lower.contains("custom") || input_lower.contains("prefer") {
        "customization".to_string()
    } else {
        "general".to_string()
    }
}

#[component]
pub fn PRDDocument(project_id: String) -> Element {
    let nav = use_navigator();
    let project_id_uuid = use_memo(move || match Uuid::parse_str(&project_id) {
        Ok(id) => Some(id),
        Err(_) => None,
    });
    let mut is_editing = use_signal(|| false);
    let mut content = use_signal(String::new);
    let mut toast = use_signal(|| None as Option<(String, ToastType)>);

    let prd = use_resource(move || {
        let id = project_id_uuid.read().clone();
        async move {
            if let Some(id) = id {
                Some(api::get_prd(id).await)
            } else {
                None
            }
        }
    });

    let on_save = {
        let content = content.clone();
        let project_id_uuid = project_id_uuid.clone();
        let mut toast = toast.clone();
        let mut is_editing = is_editing.clone();
        move |_| {
            let prd_id = prd.read().as_ref()
                .and_then(|o| o.as_ref())
                .and_then(|r| r.as_ref().ok())
                .map(|p| p.id);
            let content = content.read().clone();
            let project_id = project_id_uuid.read().clone();

            if let (Some(prd_id), Some(_)) = (prd_id, project_id) {
                spawn(async move {
                    match api::update_prd(prd_id, shared::UpdatePRDRequest {
                        title: None,
                        content: Some(content),
                    }).await {
                        Ok(_) => {
                            toast.set(Some(("PRD saved successfully".to_string(), ToastType::Success)));
                            is_editing.set(false);
                        }
                        Err(e) => {
                            toast.set(Some((format!("Failed to save PRD: {}", e), ToastType::Error)));
                        }
                    }
                });
            }
        }
    };

    let on_generate = {
        let project_id_uuid = project_id_uuid.clone();
        let mut toast = toast.clone();
        move |_| {
            let project_id = project_id_uuid.read().clone();
            if let Some(project_id) = project_id {
                spawn(async move {
                    match api::generate_prd(project_id, shared::GeneratePRDRequest {
                        project_id,
                        include_tasks: false,
                    }).await {
                        Ok(_) => {
                            toast.set(Some(("PRD generated successfully".to_string(), ToastType::Success)));
                        }
                        Err(e) => {
                            toast.set(Some((format!("Failed to generate PRD: {}", e), ToastType::Error)));
                        }
                    }
                });
            }
        }
    };

    let on_export = {
        let prd = prd.clone();
        let mut toast = toast.clone();
        move |_| {
            let should_export = match &*prd.read() {
                Some(Some(Ok(_))) => true,
                _ => false,
            };
            
            if should_export {
                if let Some(Some(Ok(prd_data))) = &*prd.read() {
                    match export_as_markdown(&prd_data.content) {
                        Ok(_) => {
                            toast.set(Some(("PRD exported as Markdown".to_string(), ToastType::Success)));
                        }
                        Err(e) => {
                            toast.set(Some((format!("Failed to export PRD: {}", e), ToastType::Error)));
                        }
                    }
                }
            }
        }
    };

    let on_edit = {
        let mut is_editing = is_editing.clone();
        move |_| is_editing.set(true)
    };

    let on_cancel_edit = {
        let mut is_editing = is_editing.clone();
        move |_| is_editing.set(false)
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
                h1 { class: "text-2xl font-semibold", "Product Requirements Document" }
            }

            div { class: "grid grid-cols-1 lg:grid-cols-4 gap-6",
                div { class: "lg:col-span-3 bg-white border rounded-xl flex flex-col",
                    div { class: "px-6 py-4 border-b flex items-center justify-between",
                        div {
                            h2 { class: "text-lg font-semibold", "PRD Content" }
                            p { class: "text-sm text-gray-600 mt-1", "Comprehensive project requirements" }
                        }
                        div { class: "flex gap-2",
                            if *is_editing.read() {
                                button {
                                    class: "px-4 py-2 border rounded-md text-sm hover:bg-gray-50",
                                    onclick: on_cancel_edit,
                                    "Cancel"
                                }
                                button {
                                    class: "px-4 py-2 bg-gray-900 text-white rounded-md text-sm hover:bg-gray-800",
                                    onclick: on_save,
                                    "Save"
                                }
                            } else {
                                button {
                                    class: "px-4 py-2 border rounded-md text-sm hover:bg-gray-50",
                                    onclick: on_edit,
                                    "Edit"
                                }
                                button {
                                    class: "px-4 py-2 border rounded-md text-sm hover:bg-gray-50",
                                    onclick: on_generate,
                                    "Generate with AI"
                                }
                                button {
                                    class: "px-4 py-2 bg-gray-900 text-white rounded-md text-sm hover:bg-gray-800",
                                    onclick: on_export,
                                    "Export"
                                }
                            }
                        }
                    }

                    if *is_editing.read() {
                        textarea {
                            class: "flex-1 w-full p-6 font-mono text-sm resize-none outline-none min-h-[60vh]",
                            value: "{content}",
                            oninput: move |evt| {
                                let mut content = content.clone();
                                content.set(evt.value());
                            },
                        }
                    } else {
                        div { class: "flex-1 p-6 overflow-auto",
                            match &*prd.read() {
                                Some(Some(Ok(prd_data))) => rsx! {
                                    div { class: "prose prose-sm max-w-none",
                                        for (idx, section) in prd_data.content.split("\n\n").enumerate() {
                                            div { class: "mb-6",
                                                h3 { class: "text-lg font-semibold mb-3", "Section {idx + 1}" }
                                                p { "{section}" }
                                            }
                                        }
                                    }
                                },
                                Some(Some(Err(e))) => rsx! {
                                    div { class: "flex items-center justify-center h-full text-red-600", "Error loading PRD: {e}" }
                                },
                                _ => rsx! {
                                    div { class: "flex items-center justify-center h-full text-gray-600", "Loading PRD..." }
                                }
                            }
                        }
                    }
                }

                div { class: "bg-white border rounded-xl p-6",
                    h3 { class: "text-lg font-semibold mb-4", "Document Info" }
                    div { class: "space-y-4",
                        DocumentInfoRow {
                            label: "Version",
                            value: prd.read().as_ref()
                                .and_then(|o| o.as_ref())
                                .and_then(|r| r.as_ref().ok())
                                .map(|p| p.version.to_string()).unwrap_or_else(|| "-".to_string()),
                        }
                        DocumentInfoRow {
                            label: "Last Updated",
                            value: prd.read().as_ref()
                                .and_then(|o| o.as_ref())
                                .and_then(|r| r.as_ref().ok())
                                .map(|p| {
                                    let dt = chrono::DateTime::from_timestamp_millis(p.updated_at_ms);
                                    dt.map(|d| d.format("%Y-%m-%d %H:%M").to_string()).unwrap_or_else(|| "-".to_string())
                                }).unwrap_or_else(|| "-".to_string()),
                        }
                        DocumentInfoRow {
                            label: "Sections",
                            value: prd.read().as_ref()
                                .and_then(|o| o.as_ref())
                                .and_then(|r| r.as_ref().ok())
                                .map(|p| {
                                    p.content.split("\n\n").count().to_string()
                                }).unwrap_or_else(|| "-".to_string()),
                        }
                        DocumentInfoRow {
                            label: "Word Count",
                            value: prd.read().as_ref()
                                .and_then(|o| o.as_ref())
                                .and_then(|r| r.as_ref().ok())
                                .map(|p| {
                                    p.content.split_whitespace().count().to_string()
                                }).unwrap_or_else(|| "-".to_string()),
                        }

                        div { class: "pt-6 border-t",
                            h4 { class: "text-sm font-semibold mb-3", "Related Planning Tasks" }
                            div { class: "space-y-2",
                                RelatedTaskItem {
                                    title: "Define project goals",
                                    status: TaskStatus::Completed,
                                }
                                RelatedTaskItem {
                                    title: "Specify technology stack",
                                    status: TaskStatus::Completed,
                                }
                                RelatedTaskItem {
                                    title: "Generate PRD document",
                                    status: TaskStatus::Completed,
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
fn DocumentInfoRow(label: String, value: String) -> Element {
    rsx! {
        div { class: "flex justify-between py-2 border-b",
            span { class: "text-sm text-gray-600", "{label}" }
            span { class: "text-sm font-medium", "{value}" }
        }
    }
}

#[component]
fn RelatedTaskItem(title: String, status: TaskStatus) -> Element {
    rsx! {
        div { class: "flex items-center gap-2 p-2 bg-gray-50 rounded",
            div { class: "flex-1 text-sm", "{title}" }
            StatusBadge { status: status }
        }
    }
}

fn generate_sample_prd() -> String {
    "# Product Requirements Document

## Overview

This document outlines the comprehensive requirements for the AI-powered project planning system. The system will provide an interactive planning experience with AI assistance, task breakdown capabilities, and visual planning boards.

## Goals and Objectives

### Primary Goals

1. **Streamline Project Planning**: Provide a structured approach to project planning with AI-assisted guidance
2. **Enhance Collaboration**: Enable teams to plan together with real-time feedback
3. **Improve Visibility**: Visual planning boards to show task relationships and dependencies
4. **Automate Documentation**: Generate PRD documents from planning conversations

### Success Criteria

- Users can plan projects end-to-end with AI assistance
- Generated PRDs are exportable and editable
- Visual planning boards accurately represent task relationships
- Smooth transition from planning to implementation
- Tool/MCP integration reduces manual configuration

## Technology Stack

### Frontend

- **Framework**: Dioxus (Rust-based web framework)
- **Styling**: Tailwind CSS (utility-first CSS framework)
- **State Management**: Dioxus signals and use_memo
- **Routing**: dioxus-router for navigation

### Backend

- **Language**: Rust
- **API**: RESTful endpoints with JSON responses
- **Database**: In-memory storage (to be migrated to persistent storage)

### AI Integration

- **Chat Interface**: Conversational AI for planning assistance
- **Question Types**: Technology, Goals, Style, Customization
- **Response Generation**: Contextual responses based on user input

## User Stories

### US-1: Project Planning

**As a** project manager,
**I want to** start the planning process for a new project,
**So that** I can establish clear objectives and requirements.

**Acceptance Criteria:**
- Project overview page shows current planning state
- Start planning button initiates conversation
- Planning state is tracked and updated

### US-2: AI-Assisted Planning

**As a** developer,
**I want to** interact with an AI during planning,
**So that** I can get guidance on technology choices and architecture.

**Acceptance Criteria:**
- AI asks clarifying questions
- Questions are categorized (Technology, Goals, Style, Customization)
- Conversation history is preserved
- Planning tasks are generated from conversation

### US-3: PRD Generation

**As a** stakeholder,
**I want to** generate a PRD document from planning,
**So that** I have comprehensive requirements documentation.

**Acceptance Criteria:**
- PRD includes all planning decisions
- Document is editable and exportable
- Version history is maintained
- Related tasks are linked

## Technical Decisions

### Architecture

- **Component-Based**: Reusable UI components (Toast, ConfirmationDialog, etc.)
- **Modular Routes**: Separate routes for each planning phase
- **State Management**: Signals for reactive state updates

### Data Flow

1. **Planning Phase**: User input → AI response → Planning tasks
2. **Breakdown Phase**: Tasks → Epics → Features → User Stories
3. **PRD Generation**: Planning conversation → Structured document
4. **Implementation**: Tasks → Sprint planning → Execution

### Error Handling

- Validation on all user inputs
- Graceful error messages with toast notifications
- Confirmation dialogs for destructive actions
- Loading states for async operations

## Implementation Phases

### Phase 1: Foundation (High Priority)

- Data models for planning system
- Planning conversation UI
- Basic task breakdown

### Phase 2: Documentation (Medium Priority)

- PRD generation and display
- Export functionality
- Version control for documents

### Phase 3: Visualization (Medium Priority)

- Hierarchy browser for work breakdown
- Visual planning board
- Task relationship graph

### Phase 4: Integration (Lower Priority)

- Tool assignment UI
- MCP server integration
- Implementation dashboard
- Analytics and reporting".to_string()
}
