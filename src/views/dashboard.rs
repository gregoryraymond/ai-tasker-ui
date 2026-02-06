use dioxus::prelude::*;
use dioxus_router::Link;
use shared::{CliKind, CreateProjectRequest, UpdateProjectRequest};
use crate::{api, routes::Route};
use super::components::*;

#[component]
pub fn Dashboard() -> Element {
    let mut projects = use_resource(|| async move { api::list_projects().await });

    let mut name = use_signal(String::new);
    let mut root_path = use_signal(|| "repos".to_string());
    let mut cli = use_signal(|| CliKind::ClaudeCode);
    let mut error = use_signal(|| Option::<String>::None);
    let mut search = use_signal(String::new);
    let mut toast = use_signal(|| None as Option<(String, ToastType)>);

    let on_create = {
        let projects = projects.clone();
        let name = name.clone();
        let root_path = root_path.clone();
        let cli = cli.clone();
        let error = error.clone();
        let toast = toast.clone();
        move |_| {
            let mut projects = projects.clone();
            let mut name = name.clone();
            let mut error = error.clone();
            let mut toast = toast.clone();

            let name_v = name.read().trim().to_string();
            if name_v.is_empty() {
                error.set(Some("Project name is required".to_string()));
                return;
            }

            let req = CreateProjectRequest {
                name: name_v,
                root_path: root_path.read().trim().to_string(),
                cli: *cli.read(),
            };

            spawn(async move {
                error.set(None);
                match api::create_project(req).await {
                    Ok(_) => {
                        name.set(String::new());
                        projects.restart();
                        toast.set(Some(("Project created successfully".to_string(), ToastType::Success)));
                    }
                    Err(e) => error.set(Some(e)),
                }
            });
        }
    };

    rsx! {
        ToastContainer {}
        div { class: "max-w-6xl mx-auto",
            h1 { class: "text-2xl font-semibold", "Projects" }
            p { class: "text-sm text-gray-600 mt-1", "Local dev uses an in-memory backend; discovery/import comes next." }

            div { class: "mt-6 grid grid-cols-1 lg:grid-cols-3 gap-6",
                div { class: "bg-white border rounded-xl p-4",
                    h2 { class: "font-semibold", "Create project" }
                    div { class: "mt-3 space-y-3",
                        Field { label: "Name", value: name, placeholder: "my-repo" }
                        Field { label: "Root path (relative to server PROJECTS_ROOT)", value: root_path, placeholder: "repos/my-repo" }
                        div {
                            label { class: "block text-xs font-medium text-gray-600", "CLI" }
                            select {
                                class: "mt-1 w-full border rounded-md px-3 py-2 text-sm",
                                value: format!("{:?}", *cli.read()),
                                onchange: move |evt| {
                                    let v = evt.value();
                                    let next = match v.as_str() {
                                        "CursorCli" => CliKind::CursorCli,
                                        "Codex" => CliKind::Codex,
                                        _ => CliKind::ClaudeCode,
                                    };
                                    let mut cli = cli.clone();
                                    cli.set(next);
                                },
                                option { value: "ClaudeCode", "Claude Code" }
                                option { value: "CursorCli", "Cursor CLI" }
                                option { value: "Codex", "Codex" }
                            }
                        }
                        if let Some(err) = error.read().as_ref() {
                            div { class: "text-sm text-red-600", "{err}" }
                        }
                        button {
                            class: "w-full bg-gray-900 text-white rounded-md px-3 py-2 text-sm hover:bg-gray-800",
                            onclick: on_create,
                            "Create"
                        }
                    }
                }

                div { class: "lg:col-span-2",
                    div { class: "bg-white border rounded-xl",
                        div { class: "px-4 py-3 border-b flex items-center justify-between gap-3",
                            h2 { class: "font-semibold", "All projects" }
                            div { class: "flex gap-2",
                                input {
                                    class: "border rounded-md px-3 py-2 text-sm w-56",
                                    placeholder: "Search...",
                                    value: "{search}",
                                    oninput: move |evt| {
                                        let mut search = search.clone();
                                        search.set(evt.value())
                                    },
                                }
                                button {
                                    class: "text-sm text-gray-700 hover:text-gray-900",
                                    onclick: move |_| projects.restart(),
                                    "Refresh"
                                }
                            }
                        }
                        div { class: "p-4",
                            {render_projects(projects.clone(), search.clone(), toast.clone())}
                        }
                    }
                }
            }
        }
    }
}

fn render_projects(
    projects: Resource<Result<Vec<shared::Project>, String>>,
    search: Signal<String>,
    toast: Signal<Option<(String, ToastType)>>,
) -> Element {
    let q = search.read().trim().to_lowercase();
    match projects.read().as_ref() {
        None => rsx! { div { class: "space-y-3", for _ in 0..2 { CardLoadingSkeleton {} } } },
        Some(Err(e)) => rsx! { div { class: "text-sm text-red-600", "{e}" } },
        Some(Ok(list)) => {
            let mut filtered = list
                .iter()
                .cloned()
                .filter(|p| q.is_empty() || p.name.to_lowercase().contains(&q))
                .collect::<Vec<_>>();
            filtered.sort_by_key(|p| p.updated_at_ms);
            filtered.reverse();

            if filtered.is_empty() {
                if q.is_empty() {
                    return rsx! {
                        EmptyState {
                            icon: "📁",
                            title: "No projects yet".to_string(),
                            description: "Create your first project to get started with AI-powered task management.".to_string(),
                            action_label: None,
                            on_action: None,
                        }
                    };
                } else {
                    return rsx! {
                        EmptyState {
                            icon: "🔍",
                            title: "No matching projects".to_string(),
                            description: "Try adjusting your search terms.".to_string(),
                            action_label: None,
                            on_action: None,
                        }
                    };
                }
            }

            rsx! {
                div { class: "grid grid-cols-1 md:grid-cols-2 gap-3",
                    for project in filtered.iter() {
                        ProjectCard {
                            key: "{project.id}",
                            project: project.clone(),
                            on_changed: {
                                let projects = projects.clone();
                                move |_| {
                                    let mut projects = projects.clone();
                                    projects.restart();
                                }
                            },
                            toast: toast.clone(),
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ProjectCard(project: shared::Project, on_changed: EventHandler<()>, toast: Signal<Option<(String, ToastType)>>) -> Element {
    let mut name = use_signal(|| project.name.clone());
    let mut saving = use_signal(|| false);
    let mut error = use_signal(|| Option::<String>::None);
    let mut show_delete_confirm = use_signal(|| false);

    let on_save = {
        let on_changed = on_changed.clone();
        let project_id = project.id;
        let mut saving = saving.clone();
        let mut error = error.clone();
        let mut toast = toast.clone();
        move |_| {
            let next = name.read().trim().to_string();
            if next.is_empty() {
                error.set(Some("Name is required".to_string()));
                return;
            }

            let req = UpdateProjectRequest {
                name: Some(next),
                root_path: None,
                cli: None,
                planning_state: None,
            };

            spawn(async move {
                saving.set(true);
                error.set(None);
                let res = api::update_project(project_id, req).await;
                saving.set(false);
                match res {
                    Ok(_) => {
                        on_changed.call(());
                        toast.set(Some(("Project renamed successfully".to_string(), ToastType::Success)));
                    }
                    Err(e) => error.set(Some(e)),
                }
            });
        }
    };

    let on_delete = {
        move |_| show_delete_confirm.set(true)
    };

    let on_delete_confirm = {
        let on_changed = on_changed.clone();
        let project_id = project.id;
        let toast = toast.clone();
        move |_| {
            spawn(async move {
                let mut toast = toast.clone();
                match api::delete_project(project_id).await {
                    Ok(_) => {
                        on_changed.call(());
                        toast.set(Some(("Project deleted successfully".to_string(), ToastType::Success)));
                    }
                    Err(e) => {
                        toast.set(Some((format!("Failed to delete project: {}", e), ToastType::Error)));
                    }
                }
            });
        }
    };

    let cli_label = match project.cli {
        CliKind::ClaudeCode => "Claude Code",
        CliKind::CursorCli => "Cursor CLI",
        CliKind::Codex => "Codex",
    };

    rsx! {
        div { class: "border rounded-lg p-4 hover:bg-gray-50",
            if *show_delete_confirm.read() {
                ConfirmationDialog {
                    title: "Delete Project".to_string(),
                    message: format!("Are you sure you want to delete \"{}\"? This action cannot be undone.", project.name),
                    confirm_label: "Delete".to_string(),
                    cancel_label: "Cancel".to_string(),
                    on_confirm: move |_| {
                        show_delete_confirm.set(false);
                        on_delete_confirm(());
                    },
                    on_cancel: move |_| show_delete_confirm.set(false),
                }
            }
            div { class: "flex items-start justify-between gap-3",
                Link { to: Route::Project { project_id: project.id.to_string() }, class: "flex-1",
                    div { class: "font-semibold", "{project.name}" }
                    div { class: "text-xs text-gray-500 mt-1", "{cli_label} · {project.root_path}" }
                }
                button { class: "text-xs text-red-600 hover:text-red-700", onclick: on_delete, "Delete" }
            }
            div { class: "mt-3 flex gap-2",
                input {
                    class: "flex-1 border rounded-md px-3 py-2 text-sm",
                    value: "{name}",
                    oninput: move |evt| name.set(evt.value()),
                }
                button {
                    class: "border rounded-md px-3 py-2 text-sm hover:bg-white disabled:opacity-50",
                    disabled: *saving.read(),
                    onclick: on_save,
                    "Rename"
                }
            }
            if let Some(e) = error.read().as_ref() {
                div { class: "text-xs text-red-600 mt-2", "{e}" }
            }
        }
    }
}

#[component]
fn Field(label: &'static str, value: Signal<String>, placeholder: &'static str) -> Element {
    rsx! {
        div {
            label { class: "block text-xs font-medium text-gray-600", "{label}" }
            input {
                class: "mt-1 w-full border rounded-md px-3 py-2 text-sm",
                value: "{value}",
                placeholder,
                oninput: move |evt| value.set(evt.value()),
            }
        }
    }
}
