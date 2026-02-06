use dioxus::prelude::*;
use dioxus_router::Link;
use shared::{
    CreateSessionRequest, ExecCommandRequest, GitCheckoutRequest, GitCommitRequest, GitStageRequest,
    SendMessageRequest, WriteFileRequest,
};
use uuid::Uuid;

use crate::{api, routes::Route};
use super::components::*;

fn use_navigator() -> dioxus_router::Navigator<Route> {
    dioxus_router::use_navigator()
}

#[component]
pub fn Project(project_id: String) -> Element {
    let Ok(project_id) = Uuid::parse_str(&project_id) else {
        return rsx! { div { class: "text-sm text-red-600", "Invalid project id" } };
    };

    let nav = use_navigator();
    let projects = use_resource(|| async move { api::list_projects().await });
    let project = projects
        .read()
        .as_ref()
        .and_then(|r| r.as_ref().ok())
        .and_then(|list| list.iter().find(|p| p.id == project_id).cloned());

    let mut tab = use_signal(|| Tab::Sessions);
    let mut toast = use_signal(|| None as Option<(String, ToastType)>);

    rsx! {
        ToastContainer {}
        div { class: "max-w-6xl mx-auto",
            div { class: "flex items-start justify-between gap-3",
                div {
                    h1 { class: "text-2xl font-semibold",
                        if let Some(p) = project.as_ref() {
                            "{p.name}"
                        } else {
                            "Project"
                        }
                    }
                    if let Some(p) = project.as_ref() {
                        div { class: "text-xs text-gray-500 mt-1", "{p.root_path}" }
                    }
                }
                button {
                    class: "text-sm text-gray-700 hover:text-gray-900",
                    onclick: move |_| { nav.replace(Route::Dashboard {}); },
                    "Back"
                }
            }

            div { class: "mt-6 border-b flex gap-4 text-sm",
                TabButton {
                    label: "Sessions",
                    active: *tab.read() == Tab::Sessions,
                    onclick: {
                        let tab = tab.clone();
                        move |_| {
                            let mut tab = tab.clone();
                            tab.set(Tab::Sessions)
                        }
                    }
                }
                TabButton {
                    label: "Files",
                    active: *tab.read() == Tab::Files,
                    onclick: {
                        let tab = tab.clone();
                        move |_| {
                            let mut tab = tab.clone();
                            tab.set(Tab::Files)
                        }
                    }
                }
                TabButton {
                    label: "Git",
                    active: *tab.read() == Tab::Git,
                    onclick: {
                        let tab = tab.clone();
                        move |_| {
                            let mut tab = tab.clone();
                            tab.set(Tab::Git)
                        }
                    }
                }
                TabButton {
                    label: "Terminal",
                    active: *tab.read() == Tab::Terminal,
                    onclick: {
                        let tab = tab.clone();
                        move |_| {
                            let mut tab = tab.clone();
                            tab.set(Tab::Terminal)
                        }
                    }
                }
                div { class: "flex-1" }
                Link {
                    to: Route::DevelopmentBoard { project_id: project_id.to_string() },
                    class: "px-3 py-2 text-sm text-gray-700 hover:text-gray-900",
                    "Development Board"
                }
            }

            div { class: "mt-4",
                match *tab.read() {
                    Tab::Sessions => rsx!{ SessionsPane { project_id, toast: toast.clone() } },
                    Tab::Files => rsx!{ FilesPane { project_id, toast: toast.clone() } },
                    Tab::Git => rsx!{ GitPane { project_id, toast: toast.clone() } },
                    Tab::Terminal => rsx!{ TerminalPane { project_id, toast: toast.clone() } },
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Sessions,
    Files,
    Git,
    Terminal,
}

#[component]
fn TabButton(label: &'static str, active: bool, onclick: EventHandler<MouseEvent>) -> Element {
    let class = if active {
        "px-2 py-2 border-b-2 border-gray-900 text-gray-900"
    } else {
        "px-2 py-2 border-b-2 border-transparent text-gray-600 hover:text-gray-900"
    };
    rsx! {
        button { class, onclick, "{label}" }
    }
}

#[component]
fn SessionsPane(project_id: Uuid, toast: Signal<Option<(String, ToastType)>>) -> Element {
    let mut sessions = use_resource(move || async move { api::list_sessions(project_id).await });
    let mut selected = use_signal(|| Option::<Uuid>::None);
    let mut new_title = use_signal(|| "New session".to_string());
    let mut error = use_signal(|| Option::<String>::None);

    let on_create = {
        let sessions = sessions.clone();
        let selected = selected.clone();
        let new_title = new_title.clone();
        let error = error.clone();
        let toast = toast.clone();
        move |_| {
            let title = new_title.read().trim().to_string();
            if title.is_empty() {
                let mut error = error.clone();
                error.set(Some("Session title is required".to_string()));
                return;
            }
            let mut sessions = sessions.clone();
            let mut selected = selected.clone();
            let mut error = error.clone();
            let toast = toast.clone();
            spawn(async move {
                let mut error = error.clone();
                let mut selected = selected.clone();
                let mut sessions = sessions.clone();
                let mut toast = toast.clone();
                error.set(None);
                match api::create_session(project_id, CreateSessionRequest { title }).await {
                    Ok(s) => {
                        selected.set(Some(s.id));
                        sessions.restart();
                        toast.set(Some(("Session created successfully".to_string(), ToastType::Success)));
                    }
                    Err(e) => error.set(Some(e)),
                }
            });
        }
    };

    rsx! {
        div { class: "grid grid-cols-1 lg:grid-cols-3 gap-4",
            div { class: "bg-white border rounded-xl",
                div { class: "px-4 py-3 border-b",
                    div { class: "font-semibold", "Sessions" }
                    div { class: "text-xs text-gray-500", "Resume or start new." }
                }
                div { class: "p-4 space-y-3",
                    input {
                        class: "w-full border rounded-md px-3 py-2 text-sm",
                        value: "{new_title}",
                        oninput: move |evt| new_title.set(evt.value()),
                    }
                    button {
                        class: "w-full bg-gray-900 text-white rounded-md px-3 py-2 text-sm hover:bg-gray-800",
                        onclick: on_create,
                        "New session"
                    }
                    if let Some(e) = error.read().as_ref() {
                        div { class: "text-xs text-red-600", "{e}" }
                    }
                }
                div { class: "border-t",
                    {render_sessions(&sessions, &selected)}
                }
            }

            div { class: "lg:col-span-2",
                if let Some(id) = *selected.read() {
                    ChatPane { session_id: id, toast: toast.clone() }
                } else {
                    div { class: "bg-white border rounded-xl p-6 text-sm text-gray-500", "Select a session to open chat." }
                }
            }
        }
    }
}

fn render_sessions(
    sessions: &Resource<Result<Vec<shared::Session>, String>>,
    selected: &Signal<Option<Uuid>>,
) -> Element {
    match sessions.read().as_ref() {
        None => rsx! { div { class: "p-4 text-sm text-gray-500", "Loading..." } },
        Some(Err(e)) => rsx! { div { class: "p-4 text-sm text-red-600", "{e}" } },
        Some(Ok(list)) if list.is_empty() => rsx! { div { class: "p-4 text-sm text-gray-500", "No sessions yet." } },
        Some(Ok(list)) => rsx! {
            div {
                for s in list.iter() {
                    button {
                        key: "{s.id}",
                        class: if Some(s.id) == *selected.read() {
                            "w-full text-left px-4 py-3 border-b bg-gray-50"
                        } else {
                            "w-full text-left px-4 py-3 border-b hover:bg-gray-50"
                        },
                        onclick: {
                            let id = s.id;
                            let selected = selected.clone();
                            move |_| {
                                let mut selected = selected.clone();
                                selected.set(Some(id))
                            }
                        },
                        div { class: "text-sm font-medium", "{s.title}" }
                        div { class: "text-xs text-gray-500", "{s.id}" }
                    }
                }
            }
        },
    }
}

#[component]
fn ChatPane(session_id: Uuid, toast: Signal<Option<(String, ToastType)>>) -> Element {
    let mut messages = use_resource(move || async move { api::list_messages(session_id).await });
    let mut input = use_signal(String::new);
    let mut sending = use_signal(|| false);
    let mut error = use_signal(|| Option::<String>::None);

    let on_send = {
        let messages = messages.clone();
        let input = input.clone();
        let sending = sending.clone();
        let error = error.clone();
        let toast = toast.clone();
        move |_| {
            let content = input.read().trim().to_string();
            if content.is_empty() {
                return;
            }
            let mut messages = messages.clone();
            let mut input = input.clone();
            let mut sending = sending.clone();
            let mut error = error.clone();
            let toast = toast.clone();
            spawn(async move {
                let mut sending = sending.clone();
                let mut error = error.clone();
                let mut input = input.clone();
                let mut messages = messages.clone();
                sending.set(true);
                error.set(None);
                match api::send_message(session_id, SendMessageRequest { content }).await {
                    Ok(_) => {
                        input.set(String::new());
                        messages.restart();
                    }
                    Err(e) => error.set(Some(e)),
                }
                sending.set(false);
            });
        }
    };

    rsx! {
        div { class: "bg-white border rounded-xl flex flex-col min-h-[60vh]",
            div { class: "px-4 py-3 border-b flex items-center justify-between",
                div {
                    div { class: "font-semibold", "Chat" }
                    div { class: "text-xs text-gray-500", "Per-session context" }
                }
                button { class: "text-sm text-gray-700 hover:text-gray-900", onclick: move |_| { let mut messages = messages.clone(); messages.restart(); }, "Refresh" }
            }
            div { class: "flex-1 p-4 space-y-3 overflow-auto",
                {render_messages(&messages)}
            }
            div { class: "border-t p-3",
                if let Some(e) = error.read().as_ref() {
                    div { class: "text-xs text-red-600 mb-2", "{e}" }
                }
                div { class: "flex gap-2",
                    textarea {
                        class: "flex-1 border rounded-md px-3 py-2 text-sm min-h-[44px]",
                        value: "{input}",
                        placeholder: "Send a message...",
                        oninput: move |evt| input.set(evt.value()),
                    }
                    button {
                        class: "bg-gray-900 text-white rounded-md px-4 py-2 text-sm hover:bg-gray-800 disabled:opacity-50",
                        disabled: *sending.read(),
                        onclick: on_send,
                        "Send"
                    }
                }
            }
        }
    }
}

fn render_messages(messages: &Resource<Result<Vec<shared::ChatMessage>, String>>) -> Element {
    match messages.read().as_ref() {
        None => rsx! { div { class: "text-sm text-gray-500", "Loading..." } },
        Some(Err(e)) => rsx! { div { class: "text-sm text-red-600", "{e}" } },
        Some(Ok(list)) if list.is_empty() => rsx! { div { class: "text-sm text-gray-500", "No messages yet." } },
        Some(Ok(list)) => rsx! {
            for m in list.iter() {
                div {
                    key: "{m.id}",
                    class: match m.role {
                        shared::ChatRole::User => "flex justify-end",
                        _ => "flex justify-start",
                    },
                    div {
                        class: match m.role {
                            shared::ChatRole::User => "max-w-[85%] bg-gray-900 text-white rounded-xl px-3 py-2 text-sm whitespace-pre-wrap",
                            shared::ChatRole::Assistant => "max-w-[85%] bg-gray-100 text-gray-900 rounded-xl px-3 py-2 text-sm whitespace-pre-wrap",
                            shared::ChatRole::System => "max-w-[85%] bg-yellow-50 text-yellow-900 rounded-xl px-3 py-2 text-sm whitespace-pre-wrap",
                        },
                        "{m.content}"
                    }
                }
            }
        },
    }
}

#[component]
fn FilesPane(project_id: Uuid, toast: Signal<Option<(String, ToastType)>>) -> Element {
    let mut cwd = use_signal(String::new);
    let mut listing = use_resource(move || {
        let cwd = cwd.clone();
        async move { api::list_files(project_id, &cwd.read()).await }
    });

    let mut opened = use_signal(|| Option::<String>::None);
    let mut file_content = use_signal(String::new);
    let mut error = use_signal(|| Option::<String>::None);
    let mut saving = use_signal(|| false);

    let on_open = use_callback({
        let opened = opened.clone();
        let file_content = file_content.clone();
        let error = error.clone();
        move |path: String| {
            spawn(async move {
                let mut error = error.clone();
                let mut opened = opened.clone();
                let mut file_content = file_content.clone();
                error.set(None);
                match api::read_file(project_id, &path).await {
                    Ok(res) => {
                        opened.set(Some(res.path));
                        file_content.set(res.content);
                    }
                    Err(e) => error.set(Some(e)),
                }
            });
        }
    });

    let on_enter_dir = use_callback({
        let cwd = cwd.clone();
        let listing = listing.clone();
        let opened = opened.clone();
        let file_content = file_content.clone();
        move |path: String| {
            let mut opened = opened.clone();
            let mut file_content = file_content.clone();
            let mut cwd = cwd.clone();
            let mut listing = listing.clone();
            opened.set(None);
            file_content.set(String::new());
            cwd.set(path);
            listing.restart();
        }
    });

    let on_save = {
        let opened = opened.clone();
        let file_content = file_content.clone();
        let mut saving = saving.clone();
        let mut error = error.clone();
        let mut toast = toast.clone();
        move |_| {
            let Some(path) = opened.read().clone() else { return; };
            let content = file_content.read().clone();
            let mut saving = saving.clone();
            let mut error = error.clone();
            let mut toast = toast.clone();
            spawn(async move {
                saving.set(true);
                error.set(None);
                let res = api::write_file(project_id, WriteFileRequest { path, content }).await;
                saving.set(false);
                if let Err(e) = res {
                    error.set(Some(e));
                } else {
                    toast.set(Some(("File saved successfully".to_string(), ToastType::Success)));
                }
            });
        }
    };

    rsx! {
        div { class: "grid grid-cols-1 lg:grid-cols-3 gap-4",
            div { class: "bg-white border rounded-xl",
                div { class: "px-4 py-3 border-b flex items-center justify-between",
                    div {
                        div { class: "font-semibold", "Files" }
                        div { class: "text-xs text-gray-500", "Browse and edit" }
                    }
                        button {
                            class: "text-sm text-gray-700 hover:text-gray-900",
                            onclick: move |_| {
                                let mut listing = listing.clone();
                                listing.restart();
                            },
                            "Refresh"
                        }
                }
                div { class: "p-4",
                    div { class: "text-xs text-gray-500", "Path" }
                    input {
                        class: "mt-1 w-full border rounded-md px-3 py-2 text-sm",
                        value: "{cwd}",
                        placeholder: "(root)",
                        oninput: move |evt| cwd.set(evt.value()),
                    }
                    button {
                        class: "mt-2 w-full border rounded-md px-3 py-2 text-sm hover:bg-gray-50",
                        onclick: move |_| {
                            let mut listing = listing.clone();
                            listing.restart();
                        },
                        "Open"
                    }
                }
                div { class: "border-t",
                    {render_files(&listing, &on_open, &on_enter_dir)}
                }
            }

            div { class: "lg:col-span-2",
                div { class: "bg-white border rounded-xl",
                    div { class: "px-4 py-3 border-b flex items-center justify-between",
                        div { class: "font-semibold",
                            if let Some(p) = opened.read().as_ref() { "{p}" } else { "Editor" }
                        }
                        button {
                            class: "bg-gray-900 text-white rounded-md px-3 py-2 text-sm hover:bg-gray-800 disabled:opacity-50",
                            disabled: *saving.read(),
                            onclick: on_save,
                            "Save"
                        }
                    }
                    if let Some(e) = error.read().as_ref() {
                        div { class: "px-4 py-2 text-xs text-red-600", "{e}" }
                    }
                    textarea {
                        class: "w-full min-h-[60vh] p-4 font-mono text-sm outline-none",
                        value: "{file_content}",
                        oninput: move |evt| file_content.set(evt.value()),
                    }
                }
            }
        }
    }
}

fn render_files(
    listing: &Resource<Result<shared::ListFilesResponse, String>>,
    on_open: &EventHandler<String>,
    on_enter_dir: &EventHandler<String>,
) -> Element {
    match listing.read().as_ref() {
        None => rsx! { div { class: "p-4 text-sm text-gray-500", "Loading..." } },
        Some(Err(e)) => rsx! { div { class: "p-4 text-sm text-red-600", "{e}" } },
        Some(Ok(res)) if res.entries.is_empty() => {
            rsx! { div { class: "p-4 text-sm text-gray-500", "Empty." } }
        }
        Some(Ok(res)) => rsx! {
            div { class: "divide-y",
                for entry in res.entries.iter() {
                    if entry.is_dir {
                        button {
                            key: "{entry.path}",
                            class: "w-full text-left px-4 py-2 text-sm hover:bg-gray-50 text-gray-700",
                            onclick: {
                                let path = entry.path.clone();
                                let on_enter_dir = on_enter_dir.clone();
                                move |_| on_enter_dir.call(path.clone())
                            },
                            "📁 {entry.name}"
                        }
                    } else {
                        button {
                            key: "{entry.path}",
                            class: "w-full text-left px-4 py-2 text-sm hover:bg-gray-50",
                            onclick: {
                                let path = entry.path.clone();
                                let on_open = on_open.clone();
                                move |_| on_open.call(path.clone())
                            },
                            "{entry.name}"
                        }
                    }
                }
            }
        },
    }
}

#[component]
fn GitPane(project_id: Uuid, toast: Signal<Option<(String, ToastType)>>) -> Element {
    let mut status = use_resource(move || async move { api::git_status(project_id).await });
    let mut branches = use_resource(move || async move { api::git_branches(project_id).await });

    let mut stage_pathspec = use_signal(String::new);
    let mut commit_message = use_signal(|| "Update".to_string());
    let mut checkout_branch = use_signal(String::new);
    let mut error = use_signal(|| Option::<String>::None);

    let on_stage = {
        let stage_pathspec = stage_pathspec.clone();
        let error = error.clone();
        let status = status.clone();
        let toast = toast.clone();
        move |_| {
            let ps = stage_pathspec.read().trim().to_string();
            if ps.is_empty() {
                return;
            }
            let mut error = error.clone();
            let mut status = status.clone();
            let toast = toast.clone();
            spawn(async move {
                let mut error = error.clone();
                let mut status = status.clone();
                let mut toast = toast.clone();
                error.set(None);
                let res = api::git_stage(project_id, GitStageRequest { pathspec: ps }).await;
                if let Err(e) = res {
                    error.set(Some(e));
                } else {
                    status.restart();
                    toast.set(Some(("Files staged successfully".to_string(), ToastType::Success)));
                }
            });
        }
    };

    let on_commit = {
        let commit_message = commit_message.clone();
        let error = error.clone();
        let status = status.clone();
        let branches = branches.clone();
        let toast = toast.clone();
        move |_| {
            let msg = commit_message.read().trim().to_string();
            if msg.is_empty() {
                return;
            }
            let mut error = error.clone();
            let mut status = status.clone();
            let mut branches = branches.clone();
            let toast = toast.clone();
            spawn(async move {
                let mut error = error.clone();
                let mut status = status.clone();
                let mut branches = branches.clone();
                let mut toast = toast.clone();
                error.set(None);
                let res = api::git_commit(project_id, GitCommitRequest { message: msg }).await;
                if let Err(e) = res {
                    error.set(Some(e));
                } else {
                    status.restart();
                    branches.restart();
                    toast.set(Some(("Commit successful".to_string(), ToastType::Success)));
                }
            });
        }
    };

    let on_checkout = {
        let checkout_branch = checkout_branch.clone();
        let error = error.clone();
        let branches = branches.clone();
        let status = status.clone();
        let toast = toast.clone();
        move |_| {
            let b = checkout_branch.read().trim().to_string();
            if b.is_empty() {
                return;
            }
            let mut error = error.clone();
            let mut branches = branches.clone();
            let mut status = status.clone();
            let toast = toast.clone();
            spawn(async move {
                let mut error = error.clone();
                let mut branches = branches.clone();
                let mut status = status.clone();
                let mut toast = toast.clone();
                error.set(None);
                let res = api::git_checkout(project_id, GitCheckoutRequest { branch: b }).await;
                if let Err(e) = res {
                    error.set(Some(e));
                } else {
                    branches.restart();
                    status.restart();
                    toast.set(Some(("Branch checkout successful".to_string(), ToastType::Success)));
                }
            });
        }
    };

    rsx! {
        div { class: "grid grid-cols-1 lg:grid-cols-2 gap-4",
            div { class: "bg-white border rounded-xl",
                div { class: "px-4 py-3 border-b flex items-center justify-between",
                    div { class: "font-semibold", "Git status" }
                    button { class: "text-sm text-gray-700 hover:text-gray-900", onclick: move |_| status.restart(), "Refresh" }
                }
                div { class: "p-4",
                    {render_status(&status)}
                }
            }
            div { class: "bg-white border rounded-xl",
                div { class: "px-4 py-3 border-b",
                    div { class: "font-semibold", "Actions" }
                }
                div { class: "p-4 space-y-3",
                    if let Some(e) = error.read().as_ref() {
                        div { class: "text-xs text-red-600", "{e}" }
                    }
                    div {
                        div { class: "text-xs text-gray-500", "Branches" }
                        {render_branches(&branches)}
                    }
                    div { class: "flex gap-2",
                        input {
                            class: "flex-1 border rounded-md px-3 py-2 text-sm",
                            value: "{checkout_branch}",
                            placeholder: "branch name",
                            oninput: move |evt| checkout_branch.set(evt.value()),
                        }
                        button { class: "border rounded-md px-3 py-2 text-sm hover:bg-gray-50", onclick: on_checkout, "Checkout" }
                    }
                    div { class: "flex gap-2",
                        input {
                            class: "flex-1 border rounded-md px-3 py-2 text-sm",
                            value: "{stage_pathspec}",
                            placeholder: "pathspec (e.g. src/main.rs or .)",
                            oninput: move |evt| stage_pathspec.set(evt.value()),
                        }
                        button { class: "border rounded-md px-3 py-2 text-sm hover:bg-gray-50", onclick: on_stage, "Stage" }
                    }
                    div { class: "flex gap-2",
                        input {
                            class: "flex-1 border rounded-md px-3 py-2 text-sm",
                            value: "{commit_message}",
                            placeholder: "commit message",
                            oninput: move |evt| commit_message.set(evt.value()),
                        }
                        button { class: "bg-gray-900 text-white rounded-md px-3 py-2 text-sm hover:bg-gray-800", onclick: on_commit, "Commit" }
                    }
                }
            }
        }
    }
}

fn render_status(status: &Resource<Result<shared::GitStatusResponse, String>>) -> Element {
    match status.read().as_ref() {
        None => rsx! { div { class: "text-sm text-gray-500", "Loading..." } },
        Some(Err(e)) => rsx! { div { class: "text-sm text-red-600", "{e}" } },
        Some(Ok(res)) => {
            let text = if res.porcelain.trim().is_empty() {
                "Working tree clean".to_string()
            } else {
                res.porcelain.clone()
            };
            rsx! { pre { class: "text-xs bg-gray-50 border rounded-md p-3 overflow-auto", "{text}" } }
        }
    }
}

fn render_branches(branches: &Resource<Result<shared::GitBranchesResponse, String>>) -> Element {
    match branches.read().as_ref() {
        None => rsx! { div { class: "text-sm text-gray-500", "Loading..." } },
        Some(Err(e)) => rsx! { div { class: "text-sm text-red-600", "{e}" } },
        Some(Ok(res)) => rsx! {
            div { class: "text-sm text-gray-700",
                if let Some(current) = res.current.as_ref() {
                    div { class: "text-xs text-gray-500", "Current: {current}" }
                }
                ul { class: "mt-2 list-disc list-inside space-y-1",
                    for b in res.branches.iter() {
                        li { key: "{b}", "{b}" }
                    }
                }
            }
        },
    }
}

#[component]
fn TerminalPane(project_id: Uuid, toast: Signal<Option<(String, ToastType)>>) -> Element {
    let mut command = use_signal(String::new);
    let mut output = use_signal(|| "".to_string());
    let mut error = use_signal(|| Option::<String>::None);
    let mut running = use_signal(|| false);

    let on_run = {
        let command = command.clone();
        let output = output.clone();
        let error = error.clone();
        let running = running.clone();
        let toast = toast.clone();
        move |_| {
            let cmd = command.read().trim().to_string();
            if cmd.is_empty() {
                return;
            }
            let mut output = output.clone();
            let mut error = error.clone();
            let mut running = running.clone();
            let toast = toast.clone();
            spawn(async move {
                let mut running = running.clone();
                let mut error = error.clone();
                let mut output = output.clone();
                running.set(true);
                error.set(None);
                match api::exec_command(ExecCommandRequest {
                    project_id: Some(project_id),
                    command: cmd,
                })
                .await
                {
                    Ok(res) => {
                        output.set(format!(
                            "exit={}\n\nstdout:\n{}\n\nstderr:\n{}",
                            res.exit_code, res.stdout, res.stderr
                        ));
                    }
                    Err(e) => error.set(Some(e)),
                }
                running.set(false);
            });
        }
    };

    rsx! {
        div { class: "bg-white border rounded-xl",
            div { class: "px-4 py-3 border-b",
                div { class: "font-semibold", "Shell" }
                div { class: "text-xs text-gray-500", "Command execution (stub for interactive terminal)." }
            }
            div { class: "p-4",
                if let Some(e) = error.read().as_ref() {
                    div { class: "text-xs text-red-600 mb-2", "{e}" }
                }
                div { class: "flex gap-2",
                    input {
                        class: "flex-1 border rounded-md px-3 py-2 text-sm font-mono",
                        placeholder: "e.g. ls -la",
                        value: "{command}",
                        oninput: move |evt| command.set(evt.value()),
                    }
                    button {
                        class: "bg-gray-900 text-white rounded-md px-4 py-2 text-sm hover:bg-gray-800 disabled:opacity-50",
                        disabled: *running.read(),
                        onclick: on_run,
                        "Run"
                    }
                }
                pre { class: "mt-4 text-xs bg-gray-50 border rounded-md p-3 overflow-auto min-h-[40vh]", "{output}" }
            }
        }
    }
}

