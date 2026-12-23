use dioxus::prelude::*;

#[component]
pub fn Navbar() -> Element {
    let mut auth = crate::hooks::use_auth::use_auth_state();
    let nav = use_navigator();

    rsx! {
        header { class: "sticky top-0 z-50 bg-[#09090b]/80 backdrop-blur-md border-b border-zinc-800/80 px-6 py-3.5",
            div { class: "max-w-6xl mx-auto flex items-center justify-between",
                // Brand / Logo
                div { class: "flex items-center gap-3",
                    div { class: "w-8 h-8 rounded-lg bg-indigo-500/10 border border-indigo-500/20 text-indigo-400 flex items-center justify-center shadow-sm",
                        svg {
                            class: "w-4 h-4",
                            fill: "none",
                            view_box: "0 0 24 24",
                            stroke: "currentColor",
                            stroke_width: "2",
                            path {
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                d: "M19 11H5m14 0a2 2 0 012 2v6a2 2 0 01-2 2H5a2 2 0 01-2-2v-6a2 2 0 012-2m14 0V9a2 2 0 00-2-2M5 11V9a2 2 0 012-2m0 0V5a2 2 0 012-2h6a2 2 0 012 2v2M7 7h10"
                            }
                        }
                    }
                    div { class: "flex items-baseline gap-1.5",
                        span { class: "font-semibold text-sm tracking-tight text-zinc-100", "Cobalt" }
                        span { class: "text-[11px] font-medium text-zinc-400 uppercase tracking-widest", "Storage" }
                    }
                }

                // User menu
                div { class: "flex items-center gap-3",
                    Link {
                        to: crate::Route::ContactPage {},
                        class: "text-xs font-medium text-zinc-400 hover:text-zinc-200 px-2.5 py-1.5 rounded-lg transition-colors",
                        "Support"
                    }
                    if let Some(user) = auth.read().username.clone() {
                        div { class: "flex items-center gap-3",
                            div { class: "flex items-center gap-2 px-3 py-1.5 rounded-lg bg-[#18181b] border border-zinc-800",
                                div { class: "w-2 h-2 rounded-full bg-emerald-400" }
                                span { class: "text-xs font-medium text-zinc-300", "{user}" }
                            }
                            button {
                                class: "text-xs font-medium text-zinc-400 hover:text-zinc-100 px-3 py-1.5 rounded-lg hover:bg-zinc-800/60 transition-colors border border-transparent hover:border-zinc-800",
                                onclick: move |_| {
                                    auth.set(crate::hooks::use_auth::AuthState::default());
                                    nav.push(crate::Route::LoginPage {});
                                },
                                "Sign Out"
                            }
                        }
                    } else {
                        Link {
                            to: crate::Route::LoginPage {},
                            class: "text-xs font-medium text-white bg-indigo-600 hover:bg-indigo-500 px-3 py-1.5 rounded-lg transition-colors",
                            "Sign In"
                        }
                    }
                }
            }
        }
    }
}
