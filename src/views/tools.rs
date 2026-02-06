use dioxus::prelude::*;
use shared::{ToolSetting, ToolsSettings as SharedToolsSettings};

use crate::api;
use super::components::*;

#[component]
pub fn ToolsSettings() -> Element {
    let mut data = use_resource(|| async move { api::get_tools().await });
    let mut draft = use_signal(|| Option::<SharedToolsSettings>::None);
    let mut saving = use_signal(|| false);
    let mut error = use_signal(|| Option::<String>::None);
    let toast = use_signal(|| None as Option<(String, ToastType)>);
    let mut search = use_signal(String::new);

    use_effect({
        let data = data.clone();
        let draft = draft.clone();
        move || {
            if let Some(Ok(settings)) = data.read().as_ref() {
                let mut draft = draft.clone();
                draft.set(Some(settings.clone()));
            }
        }
    });

    let on_save = {
        let draft = draft.clone();
        let saving = saving.clone();
        let error = error.clone();
        let toast = toast.clone();
        move |_| {
            let Some(payload) = draft.read().clone() else { return; };
            let mut draft = draft.clone();
            let mut saving = saving.clone();
            let mut error = error.clone();
            let toast = toast.clone();
            spawn(async move {
                let mut saving = saving.clone();
                let mut error = error.clone();
                let mut draft = draft.clone();
                let mut toast = toast.clone();
                saving.set(true);
                error.set(None);
                match api::put_tools(payload).await {
                    Ok(saved) => {
                        draft.set(Some(saved));
                        toast.set(Some(("Tools saved successfully".to_string(), ToastType::Success)));
                    }
                    Err(e) => error.set(Some(e)),
                }
                saving.set(false);
            });
        }
    };

    rsx! {
        ToastContainer {}
        div { class: "max-w-3xl mx-auto",
            h1 { class: "text-2xl font-semibold", "Tools" }
            p { class: "text-sm text-gray-600 mt-1", "Tools are disabled by default. Enable only what you need." }

            if let Some(e) = error.read().as_ref() {
                div { class: "mt-4 text-sm text-red-600", "{e}" }
            }

            div { class: "mt-6 bg-white border rounded-xl",
                div { class: "px-4 py-3 border-b flex items-center justify-between",
                    div { class: "font-semibold", "Permissions" }
                    div { class: "flex gap-2",
                        input {
                            class: "border rounded-md px-3 py-2 text-sm w-48",
                            placeholder: "Search tools...",
                            value: "{search}",
                            oninput: move |evt| search.set(evt.value()),
                        }
                        button {
                            class: "text-sm text-gray-700 hover:text-gray-900",
                            onclick: move |_| {
                                let mut data = data.clone();
                                data.restart();
                            },
                            "Refresh"
                        }
                    }
                }
                div { class: "p-4",
                    {render_tools(&data, &draft, &search)}
                }
                div { class: "px-4 py-3 border-t flex justify-end",
                    button {
                        class: "bg-gray-900 text-white rounded-md px-4 py-2 text-sm hover:bg-gray-800 disabled:opacity-50",
                        disabled: *saving.read(),
                        onclick: on_save,
                        "Save"
                    }
                }
            }
        }
    }
}

fn render_tools(
    data: &Resource<Result<SharedToolsSettings, String>>,
    draft: &Signal<Option<SharedToolsSettings>>,
    search: &Signal<String>,
) -> Element {
    match data.read().as_ref() {
        None => rsx! { div { class: "space-y-2", for _ in 0..3 { LoadingSkeleton {} } } },
        Some(Err(e)) => rsx! { div { class: "text-sm text-red-600", "{e}" } },
        Some(Ok(_)) => {
            let Some(mut settings) = draft.read().clone() else {
                return rsx! { div { class: "text-sm text-gray-500", "Loading..." } };
            };
            settings.items.sort_by(|a, b| a.tool.cmp(&b.tool));

            let query = search.read().to_lowercase();
            let filtered: Vec<_> = settings
                .items
                .iter()
                .filter(|item| query.is_empty() || item.tool.to_lowercase().contains(&query))
                .collect();

            if filtered.is_empty() && !query.is_empty() {
                return rsx! {
                    EmptyState {
                        icon: "🔍",
                        title: "No matching tools".to_string(),
                        description: "Try adjusting your search terms.".to_string(),
                        action_label: None,
                        on_action: None,
                    }
                };
            }

            rsx! {
                div { class: "space-y-2",
                    for item in filtered.iter() {
                        ToolRow {
                            key: "{item.tool}",
                            item: item.clone().clone(),
                            on_change: {
                                let tool = item.tool.clone();
                                let draft = draft.clone();
                                move |enabled: bool| {
                                    let current = { draft.read().clone() };
                                    if let Some(mut s) = current {
                                        if let Some(found) = s.items.iter_mut().find(|i| i.tool == tool) {
                                            found.enabled = enabled;
                                        }
                                        let mut draft = draft.clone();
                                        draft.set(Some(s));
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
fn ToolRow(item: ToolSetting, on_change: EventHandler<bool>) -> Element {
    rsx! {
        label { class: "flex items-center justify-between gap-3 border rounded-lg px-3 py-2",
            div { class: "text-sm",
                div { class: "font-medium", "{item.tool}" }
                div { class: "text-xs text-gray-500", "disabled by default" }
            }
            input {
                r#type: "checkbox",
                checked: item.enabled,
                onchange: move |evt| on_change.call(evt.value() == "true" || evt.checked()),
            }
        }
    }
}

