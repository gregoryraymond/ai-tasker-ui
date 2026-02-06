use dioxus::prelude::*;
use shared::{CreateMcpServerRequest, UpdateMcpServerRequest};

use crate::api;
use super::components::*;

#[component]
pub fn McpSettings() -> Element {
    let mut servers = use_resource(|| async move { api::list_mcp().await });
    let error = use_signal(|| Option::<String>::None);
    let toast = use_signal(|| None as Option<(String, ToastType)>);
    let mut search = use_signal(String::new);

    let mut name = use_signal(String::new);
    let mut endpoint = use_signal(|| "http://localhost:8080".to_string());
    let mut enabled = use_signal(|| true);

    let on_create = {
        let mut name = name.clone();
        let mut endpoint = endpoint.clone();
        let mut enabled = enabled.clone();
        let mut error = error.clone();
        let servers = servers.clone();
        let toast = toast.clone();
        move |_| {
            let n = name.read().trim().to_string();
            let e = endpoint.read().trim().to_string();
            if n.is_empty() || e.is_empty() {
                error.set(Some("Name and endpoint are required".to_string()));
                return;
            }
            let enabled_value = *enabled.read();
            spawn(async move {
                let mut error = error.clone();
                let mut name = name.clone();
                let mut servers = servers.clone();
                let mut toast = toast.clone();
                error.set(None);
                let req = CreateMcpServerRequest {
                    name: n,
                    endpoint: e,
                    enabled: enabled_value,
                };
                match api::create_mcp(req).await {
                    Ok(_) => {
                        name.set(String::new());
                        servers.restart();
                        toast.set(Some(("Server created successfully".to_string(), ToastType::Success)));
                    }
                    Err(e) => error.set(Some(e)),
                }
            });
        }
    };

    rsx! {
        ToastContainer {}
        div { class: "max-w-4xl mx-auto",
            h1 { class: "text-2xl font-semibold", "MCP Servers" }
            p { class: "text-sm text-gray-600 mt-1", "Manage Model Context Protocol server connections." }

            if let Some(e) = error.read().as_ref() {
                div { class: "mt-4 text-sm text-red-600", "{e}" }
            }

            div { class: "mt-6 grid grid-cols-1 lg:grid-cols-3 gap-6",
                div { class: "bg-white border rounded-xl p-4",
                    div { class: "font-semibold", "Add server" }
                    div { class: "mt-3 space-y-3",
                        input { class: "w-full border rounded-md px-3 py-2 text-sm", placeholder: "Name", value: "{name}", oninput: move |evt| name.set(evt.value()) }
                        input { class: "w-full border rounded-md px-3 py-2 text-sm", placeholder: "Endpoint", value: "{endpoint}", oninput: move |evt| endpoint.set(evt.value()) }
                        label { class: "flex items-center gap-2 text-sm text-gray-700",
                            input { r#type: "checkbox", checked: *enabled.read(), onchange: move |evt| enabled.set(evt.value() == "true" || evt.checked()) }
                            span { "Enabled" }
                        }
                        button { class: "w-full bg-gray-900 text-white rounded-md px-3 py-2 text-sm hover:bg-gray-800", onclick: on_create, "Add" }
                    }
                }

                div { class: "lg:col-span-2",
                    div { class: "bg-white border rounded-xl",
                        div { class: "px-4 py-3 border-b flex items-center justify-between",
                            div { class: "font-semibold", "Servers" }
                            div { class: "flex gap-2",
                                input {
                                    class: "border rounded-md px-3 py-2 text-sm w-48",
                                    placeholder: "Search servers...",
                                    value: "{search}",
                                    oninput: move |evt| {
                                        let mut search = search.clone();
                                        search.set(evt.value())
                                    },
                                }
                                button {
                                    class: "text-sm text-gray-700 hover:text-gray-900",
                                    onclick: move |_| {
                                        let mut servers = servers.clone();
                                        servers.restart();
                                    },
                                    "Refresh"
                                }
                            }
                        }
                        div { class: "p-4",
                            {render_servers(servers.clone(), error.clone(), &search, &toast)}
                        }
                    }
                }
            }
        }
    }
}

fn render_servers(
    servers: Resource<Result<Vec<shared::McpServer>, String>>,
    error: Signal<Option<String>>,
    search: &Signal<String>,
    toast: &Signal<Option<(String, ToastType)>>,
) -> Element {
    match servers.read().as_ref() {
        None => rsx! { div { class: "space-y-3", for _ in 0..2 { CardLoadingSkeleton {} } } },
        Some(Err(e)) => rsx! { div { class: "text-sm text-red-600", "{e}" } },
        Some(Ok(list)) if list.is_empty() => {
            rsx! {
                EmptyState {
                    icon: "🔌",
                    title: "No servers yet".to_string(),
                    description: "Add your first MCP server to get started.".to_string(),
                    action_label: None,
                    on_action: None,
                }
            }
        }
        Some(Ok(list)) => {
            let query = search.read().to_lowercase();
            let filtered: Vec<_> = list
                .iter()
                .filter(|s| query.is_empty() || s.name.to_lowercase().contains(&query) || s.endpoint.to_lowercase().contains(&query))
                .collect();

            if filtered.is_empty() && !query.is_empty() {
                return rsx! {
                    EmptyState {
                        icon: "🔍",
                        title: "No matching servers".to_string(),
                        description: "Try adjusting your search terms.".to_string(),
                        action_label: None,
                        on_action: None,
                    }
                };
            }

            rsx! {
                div { class: "space-y-3",
                    for s in filtered.iter() {
                        McpRow {
                            key: "{s.id}",
                            server: s.clone().clone(),
                            error: error.clone(),
                            toast: toast.clone(),
                            on_change: {
                                let servers = servers.clone();
                                move |_| {
                                    let mut servers = servers.clone();
                                    servers.restart();
                                }
                            }
                        }
                    }
                }
            }
        },
    }
}

#[component]
fn McpRow(server: shared::McpServer, error: Signal<Option<String>>, toast: Signal<Option<(String, ToastType)>>, on_change: EventHandler<()>) -> Element {
    let mut name = use_signal(|| server.name.clone());
    let mut endpoint = use_signal(|| server.endpoint.clone());
    let mut enabled = use_signal(|| server.enabled);
    let mut saving = use_signal(|| false);
    let mut show_delete_confirm = use_signal(|| false);

    let on_save = {
        let id = server.id;
        let mut error = error.clone();
        let on_change = on_change.clone();
        let mut saving = saving.clone();
        let mut toast = toast.clone();
        move |_| {
            let req = UpdateMcpServerRequest {
                name: Some(name.read().trim().to_string()),
                endpoint: Some(endpoint.read().trim().to_string()),
                enabled: Some(*enabled.read()),
            };
            spawn(async move {
                saving.set(true);
                error.set(None);
                let res = api::update_mcp(id, req).await;
                saving.set(false);
                match res {
                    Ok(_) => {
                        on_change.call(());
                        toast.set(Some(("Server updated successfully".to_string(), ToastType::Success)));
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
        let id = server.id;
        let error = error.clone();
        let on_change = on_change.clone();
        let toast = toast.clone();
        move |_| {
            spawn(async move {
                let mut error = error.clone();
                let mut toast = toast.clone();
                error.set(None);
                match api::delete_mcp(id).await {
                    Ok(_) => {
                        on_change.call(());
                        toast.set(Some(("Server deleted successfully".to_string(), ToastType::Success)));
                    }
                    Err(e) => error.set(Some(e)),
                }
            });
        }
    };

    rsx! {
        div { class: "border rounded-xl p-4",
            if *show_delete_confirm.read() {
                ConfirmationDialog {
                    title: "Delete Server".to_string(),
                    message: format!("Are you sure you want to delete \"{}\"? This action cannot be undone.", server.name),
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
                div { class: "flex-1",
                    div { class: "text-xs text-gray-500", "ID: {server.id}" }
                }
                button { class: "text-xs text-red-600 hover:text-red-700", onclick: on_delete, "Delete" }
            }
            div { class: "mt-3 grid grid-cols-1 md:grid-cols-3 gap-2",
                input { class: "border rounded-md px-3 py-2 text-sm", value: "{name}", oninput: move |evt| name.set(evt.value()) }
                input { class: "border rounded-md px-3 py-2 text-sm", value: "{endpoint}", oninput: move |evt| endpoint.set(evt.value()) }
                label { class: "border rounded-md px-3 py-2 text-sm flex items-center gap-2",
                    input { r#type: "checkbox", checked: *enabled.read(), onchange: move |evt| enabled.set(evt.value() == "true" || evt.checked()) }
                    span { "Enabled" }
                }
            }
            div { class: "mt-3 flex justify-end",
                button {
                    class: "bg-gray-900 text-white rounded-md px-3 py-2 text-sm hover:bg-gray-800 disabled:opacity-50",
                    disabled: *saving.read(),
                    onclick: on_save,
                    "Save"
                }
            }
        }
    }
}
