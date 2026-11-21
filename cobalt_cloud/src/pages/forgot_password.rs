use dioxus::prelude::*;
use crate::services::api;

#[component]
pub fn ForgotPassPage() -> Element {
    let mut username = use_signal(String::new);
    let mut status_message = use_signal(|| None::<String>);
    let mut is_error = use_signal(|| false);
    let mut is_loading = use_signal(|| false);

    let mut handle_submit = move || {
        let u = username().trim().to_string();
        if u.is_empty() {
            status_message.set(Some("Please enter your username.".to_string()));
            is_error.set(true);
            return;
        }

        is_loading.set(true);
        is_error.set(false);
        status_message.set(None);

        spawn(async move {
            match api::forgot_password(u).await {
                Ok(msg) => {
                    status_message.set(Some(msg));
                    is_error.set(false);
                }
                Err(e) => {
                    status_message.set(Some(e.to_string()));
                    is_error.set(true);
                }
            }
            is_loading.set(false);
        });
    };

    rsx! {
        div { class: "min-h-screen bg-[#09090b] text-zinc-100 flex items-center justify-center p-4 sm:p-6",
            div { class: "w-full max-w-[400px]",
                // Header
                div { class: "text-center mb-8",
                    div { class: "inline-flex items-center justify-center w-12 h-12 rounded-xl bg-indigo-500/10 border border-indigo-500/20 text-indigo-400 mb-4 shadow-sm",
                        svg {
                            class: "w-6 h-6",
                            fill: "none",
                            view_box: "0 0 24 24",
                            stroke: "currentColor",
                            stroke_width: "1.75",
                            path {
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                d: "M15 7a2 2 0 012 2m4 0a6 6 0 01-7.743 5.743L11 17H9v2H7v2H4a1 1 0 01-1-1v-2.586a1 1 0 01.293-.707l5.964-5.964A6 6 0 1121 9z"
                            }
                        }
                    }
                    h1 { class: "text-2xl font-semibold tracking-tight text-zinc-100", "Reset Password" }
                    p { class: "text-xs text-zinc-400 mt-1", "Enter your username to request a reset link" }
                }

                // Card
                div { class: "bg-[#121215] border border-zinc-800/80 rounded-2xl p-6 sm:p-8 shadow-xl",
                    if let Some(msg) = status_message() {
                        div {
                            class: if is_error() {
                                "mb-5 p-3.5 bg-red-950/40 border border-red-800/40 rounded-xl text-red-300 text-xs flex items-start gap-2.5 leading-relaxed"
                            } else {
                                "mb-5 p-3.5 bg-emerald-950/40 border border-emerald-800/40 rounded-xl text-emerald-300 text-xs flex items-start gap-2.5 leading-relaxed"
                            },
                            if is_error() {
                                svg {
                                    class: "w-4 h-4 shrink-0 text-red-400 mt-0.5",
                                    fill: "none",
                                    view_box: "0 0 24 24",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    path {
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        d: "M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z"
                                    }
                                }
                            } else {
                                svg {
                                    class: "w-4 h-4 shrink-0 text-emerald-400 mt-0.5",
                                    fill: "none",
                                    view_box: "0 0 24 24",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    path {
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        d: "M5 13l4 4L19 7"
                                    }
                                }
                            }
                            span { class: "break-words", "{msg}" }
                        }
                    }

                    form {
                        class: "space-y-4",
                        onsubmit: move |evt: FormEvent| {
                            evt.prevent_default();
                            handle_submit();
                        },

                        div {
                            label { class: "block text-xs font-medium text-zinc-400 mb-1.5", "Username" }
                            input {
                                class: "w-full bg-[#18181b] border border-zinc-800 rounded-xl px-3.5 py-2.5 text-sm text-zinc-100 placeholder-zinc-500 focus:outline-none focus:border-indigo-500 focus:ring-1 focus:ring-indigo-500/30 transition-colors",
                                placeholder: "Enter your username",
                                value: "{username}",
                                oninput: move |e| username.set(e.value()),
                            }
                        }

                        button {
                            r#type: "submit",
                            disabled: is_loading(),
                            class: "w-full mt-2 py-2.5 px-4 bg-indigo-600 hover:bg-indigo-500 active:bg-indigo-700 text-white font-medium text-sm rounded-xl shadow-sm transition-all flex items-center justify-center gap-2 disabled:opacity-50 disabled:cursor-not-allowed",
                            if is_loading() {
                                svg {
                                    class: "animate-spin w-4 h-4 text-white",
                                    fill: "none",
                                    view_box: "0 0 24 24",
                                    circle { class: "opacity-25", cx: "12", cy: "12", r: "10", stroke: "currentColor", stroke_width: "4" }
                                    path { class: "opacity-75", fill: "currentColor", d: "M4 12a8 8 0 018-8v8H4z" }
                                }
                                "Sending..."
                            } else {
                                "Send Reset Instructions"
                            }
                        }
                    }
                }

                // Footer
                div { class: "mt-6 text-center text-xs text-zinc-400",
                    Link {
                        to: crate::Route::LoginPage {},
                        class: "text-zinc-400 hover:text-zinc-200 font-medium transition-colors inline-flex items-center gap-1.5",
                        svg {
                            class: "w-3.5 h-3.5",
                            fill: "none",
                            view_box: "0 0 24 24",
                            stroke: "currentColor",
                            stroke_width: "2",
                            path { stroke_linecap: "round", stroke_linejoin: "round", d: "M10 19l-7-7m0 0l7-7m-7 7h18" }
                        }
                        "Back to Sign In"
                    }
                }
            }
        }
    }
}
