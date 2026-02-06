use dioxus::prelude::*;
use dioxus_router::{Link, Outlet, use_route};

use crate::routes::Route;

#[component]
pub fn Layout() -> Element {
    rsx! {
        div { class: "min-h-screen bg-gray-50 text-gray-900",
            div { class: "flex min-h-screen",
                aside { class: "w-64 border-r bg-white hidden md:flex md:flex-col",
                    div { class: "px-4 py-4 border-b",
                        Link { to: Route::Dashboard {}, class: "text-lg font-semibold", "AI Tasker UI" }
                        div { class: "text-xs text-gray-500", "task-driven remote runner" }
                    }
                    nav { class: "p-2 flex-1",
                        NavLink { to: Route::Dashboard {}, label: "Projects" }
                        div { class: "mt-4 text-xs uppercase text-gray-400 px-2", "Settings" }
                        NavLink { to: Route::ToolsSettings {}, label: "Tools" }
                        NavLink { to: Route::McpSettings {}, label: "MCP Servers" }
                    }
                }
                main { class: "flex-1",
                    div { class: "md:hidden border-b bg-white px-4 py-3 flex items-center justify-between",
                        Link { to: Route::Dashboard {}, class: "font-semibold", "AI Tasker UI" }
                        div { class: "flex gap-3 text-sm",
                            Link { to: Route::ToolsSettings {}, class: "text-gray-700", "Tools" }
                            Link { to: Route::McpSettings {}, class: "text-gray-700", "MCP" }
                        }
                    }
                    div { class: "p-4 md:p-6",
                        Outlet::<Route> {}
                    }
                }
            }
        }
    }
}

#[component]
fn NavLink(to: Route, label: &'static str) -> Element {
    let current = use_route::<Route>();
    let is_active = current == to;

    let class = if is_active {
        "block px-3 py-2 rounded-md bg-gray-100 text-gray-900 text-sm"
    } else {
        "block px-3 py-2 rounded-md hover:bg-gray-50 text-gray-700 text-sm"
    };

    rsx! {
        Link { to, class, "{label}" }
    }
}
