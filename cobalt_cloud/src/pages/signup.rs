use dioxus::prelude::*;
use crate::services::api;

#[component]
pub fn SignupPage() -> Element {
    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut confirm_password = use_signal(String::new);
    let mut show_password = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut success = use_signal(|| false);
    let mut provisioned_path = use_signal(|| None::<String>);
    let mut is_loading = use_signal(|| false);

    let mut handle_submit = move || {
        let u = username().trim().to_string();
        let p = password().trim().to_string();
        let cp = confirm_password().trim().to_string();
        
        if u.is_empty() || p.is_empty() {
            error.set(Some("Username and password are required.".into()));
            return;
        }
        if u.len() < 3 {
            error.set(Some("Username must be at least 3 characters long.".into()));
            return;
        }
        if p.len() < 6 {
            error.set(Some("Password must be at least 6 characters long.".into()));
            return;
        }
        if p != cp {
            error.set(Some("Passwords do not match.".into()));
            return;
        }

        is_loading.set(true);
        error.set(None);

        spawn(async move {
            match api::signup(u, p).await {
                Ok(resp) => {
                    provisioned_path.set(resp.storage_path);
                    success.set(true);
                    error.set(None);
                    is_loading.set(false);
                }
                Err(e) => {
                    error.set(Some(e.to_string()));
                    is_loading.set(false);
                }
            }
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
                                d: "M18 9v3m0 0v3m0-3h3m-3 0h-3m-2-5a4 4 0 11-8 0 4 4 0 018 0zM3 20a6 6 0 0112 0v1H3v-1z"
                            }
                        }
                    }
                    h1 { class: "text-2xl font-semibold tracking-tight text-zinc-100", "Create an Account" }
                    p { class: "text-xs text-zinc-400 mt-1", "Set up your personal Cobalt cloud storage space" }
                }

                // Card
                div { class: "bg-[#121215] border border-zinc-800/80 rounded-2xl p-6 sm:p-8 shadow-xl",
                    if let Some(err) = error() {
                        div { class: "mb-5 p-3.5 bg-red-950/40 border border-red-800/40 rounded-xl text-red-300 text-xs flex items-start gap-2.5 leading-relaxed",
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
                            span { class: "break-words", "{err}" }
                        }
                    }

                    if success() {
                        div { class: "text-center py-4 space-y-4",
                            div { class: "w-12 h-12 bg-emerald-500/10 border border-emerald-500/20 text-emerald-400 rounded-xl flex items-center justify-center mx-auto",
                                svg {
                                    class: "w-6 h-6",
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
                            h2 { class: "text-lg font-semibold text-zinc-100", "Account Created" }
                            p { class: "text-xs text-zinc-400 leading-relaxed",
                                "Your account is active. You can now sign in to your storage workspace."
                            }
                            if let Some(path) = provisioned_path() {
                                div { class: "p-2.5 rounded-xl bg-[#18181b] border border-zinc-800 text-[11px] font-mono text-zinc-300 break-all",
                                    "Vault Path: {path}"
                                }
                            }
                            Link {
                                to: crate::Route::LoginPage {},
                                class: "block w-full py-2.5 px-4 bg-indigo-600 hover:bg-indigo-500 text-white font-medium text-sm rounded-xl transition-all shadow-sm",
                                "Continue to Sign In"
                            }
                        }
                    } else {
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
                                    placeholder: "Choose a username",
                                    value: "{username}",
                                    oninput: move |e| username.set(e.value()),
                                }
                            }

                            div {
                                div { class: "flex items-center justify-between mb-1.5",
                                    label { class: "text-xs font-medium text-zinc-400", "Password" }
                                    span { class: "text-[11px] text-zinc-500", "Min. 6 characters" }
                                }
                                div { class: "relative",
                                    input {
                                        class: "w-full bg-[#18181b] border border-zinc-800 rounded-xl px-3.5 py-2.5 pr-10 text-sm text-zinc-100 placeholder-zinc-500 focus:outline-none focus:border-indigo-500 focus:ring-1 focus:ring-indigo-500/30 transition-colors",
                                        r#type: if show_password() { "text" } else { "password" },
                                        placeholder: "••••••••",
                                        value: "{password}",
                                        oninput: move |e| password.set(e.value()),
                                    }
                                    button {
                                        r#type: "button",
                                        class: "absolute right-3 top-1/2 -translate-y-1/2 text-zinc-500 hover:text-zinc-300 transition-colors p-1",
                                        onclick: move |_| show_password.set(!show_password()),
                                        if show_password() {
                                            svg {
                                                class: "w-4 h-4",
                                                fill: "none",
                                                view_box: "0 0 24 24",
                                                stroke: "currentColor",
                                                stroke_width: "1.75",
                                                path {
                                                    stroke_linecap: "round",
                                                    stroke_linejoin: "round",
                                                    d: "M13.875 18.825A10.05 10.05 0 0112 19c-4.478 0-8.268-2.943-9.543-7a9.97 9.97 0 011.563-3.029m5.858.908a3 3 0 114.243 4.243M9.878 9.878l4.242 4.242M9.88 9.88l-3.29-3.29m7.532 7.532l3.29 3.29M3 3l18 18"
                                                }
                                            }
                                        } else {
                                            svg {
                                                class: "w-4 h-4",
                                                fill: "none",
                                                view_box: "0 0 24 24",
                                                stroke: "currentColor",
                                                stroke_width: "1.75",
                                                path {
                                                    stroke_linecap: "round",
                                                    stroke_linejoin: "round",
                                                    d: "M15 12a3 3 0 11-6 0 3 3 0 016 0z"
                                                }
                                                path {
                                                    stroke_linecap: "round",
                                                    stroke_linejoin: "round",
                                                    d: "M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            div {
                                label { class: "block text-xs font-medium text-zinc-400 mb-1.5", "Confirm Password" }
                                input {
                                    class: "w-full bg-[#18181b] border border-zinc-800 rounded-xl px-3.5 py-2.5 text-sm text-zinc-100 placeholder-zinc-500 focus:outline-none focus:border-indigo-500 focus:ring-1 focus:ring-indigo-500/30 transition-colors",
                                    r#type: if show_password() { "text" } else { "password" },
                                    placeholder: "••••••••",
                                    value: "{confirm_password}",
                                    oninput: move |e| confirm_password.set(e.value()),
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
                                    "Creating Account..."
                                } else {
                                    "Create Account"
                                }
                            }
                        }
                    }
                }

                // Footer
                div { class: "mt-6 text-center text-xs text-zinc-400",
                    "Already have an account? "
                    Link {
                        to: crate::Route::LoginPage {},
                        class: "text-indigo-400 hover:text-indigo-300 font-medium transition-colors ml-1",
                        "Sign in"
                    }
                }
            }
        }
    }
}
