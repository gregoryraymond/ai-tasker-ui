use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastType {
    Success,
    Warning,
    Error,
}

#[component]
pub fn ToastContainer() -> Element {
    rsx! { div {} }
}

#[component]
pub fn LoadingSkeleton() -> Element {
    rsx! { div { class: "h-4 bg-gray-100 rounded animate-pulse" } }
}

#[component]
pub fn CardLoadingSkeleton() -> Element {
    rsx! {
        div { class: "border rounded-lg p-4 animate-pulse",
            div { class: "h-4 bg-gray-200 rounded w-2/3" }
            div { class: "mt-2 h-3 bg-gray-100 rounded w-full" }
        }
    }
}

#[component]
pub fn EmptyState(
    icon: &'static str,
    title: String,
    description: String,
    action_label: Option<String>,
    on_action: Option<EventHandler<()>>,
) -> Element {
    rsx! {
        div { class: "border rounded-xl p-8 text-center",
            div { class: "text-4xl", "{icon}" }
            div { class: "mt-3 font-semibold", "{title}" }
            div { class: "mt-1 text-sm text-gray-600", "{description}" }
            if let (Some(label), Some(handler)) = (action_label, on_action) {
                button {
                    class: "mt-5 bg-gray-900 text-white rounded-md px-4 py-2 text-sm hover:bg-gray-800",
                    onclick: move |_| handler.call(()),
                    "{label}"
                }
            }
        }
    }
}

#[component]
pub fn ConfirmationDialog(
    title: String,
    message: String,
    confirm_label: String,
    cancel_label: String,
    on_confirm: EventHandler<()>,
    on_cancel: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "fixed inset-0 bg-black/40 flex items-center justify-center p-4 z-50",
            div { class: "bg-white rounded-xl border shadow-xl max-w-md w-full",
                div { class: "px-4 py-3 border-b",
                    div { class: "font-semibold", "{title}" }
                }
                div { class: "px-4 py-3 text-sm text-gray-700 whitespace-pre-wrap", "{message}" }
                div { class: "px-4 py-3 border-t flex justify-end gap-2",
                    button { class: "border rounded-md px-3 py-2 text-sm hover:bg-gray-50", onclick: move |_| on_cancel.call(()), "{cancel_label}" }
                    button { class: "bg-red-600 text-white rounded-md px-3 py-2 text-sm hover:bg-red-700", onclick: move |_| on_confirm.call(()), "{confirm_label}" }
                }
            }
        }
    }
}
