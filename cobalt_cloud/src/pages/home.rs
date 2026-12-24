use dioxus::prelude::*;
use crate::hooks::use_files;
use crate::components::{Navbar, UploadDropzone};

fn format_bytes(bytes: i64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

fn format_date(raw: &str) -> String {
    if let Some((date, rest)) = raw.split_once('T') {
        let time = rest.split('+').next().unwrap_or(rest).split('Z').next().unwrap_or(rest);
        let time_short = if time.len() >= 5 { &time[..5] } else { time };
        format!("{} • {}", date, time_short)
    } else {
        raw.to_string()
    }
}

#[component]
pub fn HomePage() -> Element {
    let mut auth = crate::hooks::use_auth::use_auth_state();
    let initialized = crate::hooks::use_auth::use_auth_initialized();
    let nav = use_navigator();
    let files = use_files::use_files();
    let mut files_state = crate::hooks::use_files::use_files_state();
    let mut search_query = use_signal(String::new);
    let mut action_error = use_signal(|| None::<String>);
    let mut busy_file_id = use_signal(|| None::<String>);

    // Route guard: redirect to LoginPage if unauthenticated once localStorage init finishes
    use_effect(move || {
        if initialized() && auth.read().token.is_none() {
            nav.push(crate::Route::LoginPage {});
        }
    });

    // Keep user PathBuf synced with backend /api/auth/me when logged in
    let storage_path = auth.read().storage_path.clone();

    let filtered_files = use_memo(move || {
        let query = search_query().to_lowercase();
        files.read()
            .iter()
            .filter(|f| f.filename.to_lowercase().contains(&query))
            .cloned()
            .collect::<Vec<_>>()
    });

    let total_size: i64 = files.read().iter().map(|f| f.size_bytes).sum();
    let file_count = files.read().len();

    rsx! {
        div { class: "min-h-screen bg-[#09090b] text-zinc-100 flex flex-col font-sans",
            Navbar {}

            main { class: "flex-1 max-w-6xl w-full mx-auto px-4 sm:px-6 py-8",
                // Top header / stats bar
                div { class: "flex flex-col sm:flex-row sm:items-center justify-between gap-4 mb-8 pb-6 border-b border-zinc-800/80",
                    div {
                        h1 { class: "text-xl font-semibold tracking-tight text-zinc-100", "Storage Vault" }
                        p { class: "text-xs text-zinc-400 mt-1", "Manage and store your private files securely" }
                        if let Some(path) = storage_path {
                            p { class: "text-[11px] font-mono text-zinc-500 mt-1.5 break-all",
                                "Path: {path}"
                            }
                        }
                    }

                    div { class: "flex items-center gap-3 flex-wrap",
                        button {
                            class: "px-3 py-1.5 rounded-xl bg-[#121215] hover:bg-zinc-800 border border-zinc-800/80 text-xs text-zinc-300 transition-colors",
                            onclick: move |_| {
                                if let Some(token) = auth.read().token.clone() {
                                    spawn(async move {
                                        match crate::services::api::me(token).await {
                                            Ok(me) => {
                                                let mut current = auth.read().clone();
                                                current.username = Some(me.username);
                                                current.storage_path = Some(me.storage_path);
                                                auth.set(current);
                                                action_error.set(None);
                                            }
                                            Err(e) => action_error.set(Some(e.to_string())),
                                        }
                                    });
                                }
                            },
                            "Sync Path"
                        }
                        div { class: "px-3.5 py-1.5 rounded-xl bg-[#121215] border border-zinc-800/80 text-xs",
                            span { class: "text-zinc-500 mr-2", "Files:" }
                            span { class: "font-semibold text-zinc-200", "{file_count}" }
                        }
                        div { class: "px-3.5 py-1.5 rounded-xl bg-[#121215] border border-zinc-800/80 text-xs",
                            span { class: "text-zinc-500 mr-2", "Used:" }
                            span { class: "font-semibold text-zinc-200", "{format_bytes(total_size)}" }
                        }
                    }
                }

                if let Some(err) = action_error() {
                    div { class: "mb-6 p-3.5 bg-red-950/40 border border-red-800/40 rounded-xl text-red-300 text-xs flex items-center justify-between gap-2",
                        span { "{err}" }
                        button {
                            class: "text-red-400 hover:text-red-200 text-xs",
                            onclick: move |_| action_error.set(None),
                            "Dismiss"
                        }
                    }
                }

                div { class: "grid grid-cols-1 lg:grid-cols-12 gap-8 items-start",
                    // Left Column: Upload Section
                    div { class: "lg:col-span-4 space-y-4",
                        div { class: "bg-[#121215] border border-zinc-800/80 rounded-2xl p-5 shadow-sm",
                            div { class: "flex items-center gap-2 mb-4",
                                svg {
                                    class: "w-4 h-4 text-indigo-400",
                                    fill: "none",
                                    view_box: "0 0 24 24",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" }
                                }
                                h2 { class: "text-xs font-semibold uppercase tracking-wider text-zinc-400", "Upload Files" }
                            }
                            UploadDropzone {}
                        }

                        // Pending Uploads Queue
                        if !files_state.pending_uploads.read().is_empty() {
                            div { class: "bg-[#121215] border border-zinc-800/80 rounded-2xl p-4 space-y-3",
                                h3 { class: "text-xs font-semibold text-zinc-400 uppercase tracking-wider mb-2", "Active Transfers" }
                                for upload in files_state.pending_uploads.read().iter() {
                                    div {
                                        key: "{upload.id}",
                                        class: "bg-[#18181b] border border-zinc-800 rounded-xl p-3 text-xs",
                                        div { class: "flex items-center justify-between mb-1.5",
                                            span { class: "font-medium text-zinc-200 truncate pr-2", "{upload.filename}" }
                                            span { class: "text-[11px] font-mono text-indigo-400", "{upload.progress}%" }
                                        }
                                        div { class: "h-1.5 bg-zinc-800 rounded-full overflow-hidden",
                                            div {
                                                class: "h-full bg-indigo-500 rounded-full transition-all duration-300",
                                                style: "width: {upload.progress}%"
                                            }
                                        }
                                        p { class: "text-[10px] text-zinc-500 mt-1", "{upload.status}" }
                                    }
                                }
                            }
                        }
                    }

                    // Right Column: File Browser
                    div { class: "lg:col-span-8 space-y-4",
                        // Search & Filter Toolbar
                        div { class: "bg-[#121215] border border-zinc-800/80 rounded-2xl p-4 flex flex-col sm:flex-row items-center justify-between gap-3",
                            div { class: "relative w-full sm:w-72",
                                svg {
                                    class: "w-4 h-4 text-zinc-500 absolute left-3.5 top-1/2 -translate-y-1/2 pointer-events-none",
                                    fill: "none",
                                    view_box: "0 0 24 24",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" }
                                }
                                input {
                                    class: "w-full bg-[#18181b] border border-zinc-800 rounded-xl pl-9 pr-3 py-2 text-xs text-zinc-100 placeholder-zinc-500 focus:outline-none focus:border-indigo-500 focus:ring-1 focus:ring-indigo-500/30 transition-colors",
                                    placeholder: "Filter files by name...",
                                    value: "{search_query}",
                                    oninput: move |e| search_query.set(e.value())
                                }
                            }

                            div { class: "flex items-center gap-3 w-full sm:w-auto justify-between sm:justify-end",
                                span { class: "text-xs text-zinc-400",
                                    "{filtered_files.read().len()} of {file_count} item(s)"
                                }
                                button {
                                    class: "inline-flex items-center gap-1.5 px-3 py-1.5 bg-[#18181b] hover:bg-zinc-800 border border-zinc-800 rounded-xl text-xs font-medium text-zinc-300 hover:text-zinc-100 transition-colors",
                                    onclick: move |_| {
                                        files_state.refresh();
                                    },
                                    svg {
                                        class: "w-3.5 h-3.5 text-zinc-400",
                                        fill: "none",
                                        view_box: "0 0 24 24",
                                        stroke: "currentColor",
                                        stroke_width: "2",
                                        path { stroke_linecap: "round", stroke_linejoin: "round", d: "M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" }
                                    }
                                    "Refresh"
                                }
                            }
                        }

                        // Files Table / List
                        if filtered_files.read().is_empty() {
                            div { class: "bg-[#121215] border border-zinc-800/80 rounded-2xl p-12 text-center",
                                div { class: "w-12 h-12 rounded-xl bg-zinc-800/60 border border-zinc-700/50 text-zinc-500 flex items-center justify-center mx-auto mb-3",
                                    svg {
                                        class: "w-6 h-6",
                                        fill: "none",
                                        view_box: "0 0 24 24",
                                        stroke: "currentColor",
                                        stroke_width: "1.5",
                                        path { stroke_linecap: "round", stroke_linejoin: "round", d: "M9 13h6m-3-3v6m5 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" }
                                    }
                                }
                                h3 { class: "text-sm font-medium text-zinc-300", "No files found" }
                                p { class: "text-xs text-zinc-500 mt-1 max-w-sm mx-auto",
                                    if search_query().is_empty() {
                                        "Your vault is currently empty. Upload files using the dropzone on the left."
                                    } else {
                                        "No files match your current search query. Try clearing the filter."
                                    }
                                }
                            }
                        } else {
                            div { class: "bg-[#121215] border border-zinc-800/80 rounded-2xl divide-y divide-zinc-800/60 overflow-hidden shadow-sm",
                                for file in filtered_files.read().iter() {
                                    div {
                                        key: "{file.id}",
                                        class: "flex items-center justify-between px-4 py-3.5 hover:bg-[#18181b]/60 transition-colors group",
                                        
                                        // Left: Icon + Filename + Date
                                        div { class: "flex items-center gap-3.5 min-w-0 mr-4",
                                            div { class: "w-8 h-8 rounded-lg bg-zinc-800/80 border border-zinc-700/60 text-zinc-400 flex items-center justify-center shrink-0",
                                                svg {
                                                    class: "w-4 h-4",
                                                    fill: "none",
                                                    view_box: "0 0 24 24",
                                                    stroke: "currentColor",
                                                    stroke_width: "1.75",
                                                    path { stroke_linecap: "round", stroke_linejoin: "round", d: "M7 21h10a2 2 0 002-2V9.414a1 1 0 00-.293-.707l-5.414-5.414A1 1 0 0012.586 3H7a2 2 0 00-2 2v14a2 2 0 002 2z" }
                                                }
                                            }
                                            div { class: "min-w-0",
                                                p { class: "text-xs font-medium text-zinc-100 truncate group-hover:text-indigo-400 transition-colors", "{file.filename}" }
                                                p { class: "text-[11px] text-zinc-500 mt-0.5", "{format_date(&file.uploaded_at)}" }
                                            }
                                        }

                                        // Right: Size & Actions
                                        div { class: "flex items-center gap-2.5 shrink-0",
                                            span { class: "text-xs font-mono text-zinc-400 bg-zinc-900 px-2.5 py-1 rounded-md border border-zinc-800",
                                                "{format_bytes(file.size_bytes)}"
                                            }
                                            button {
                                                r#type: "button",
                                                disabled: busy_file_id().as_deref() == Some(file.id.as_str()),
                                                class: "px-2.5 py-1 rounded-md bg-[#18181b] hover:bg-indigo-600/20 border border-zinc-800 hover:border-indigo-500/40 text-xs text-zinc-300 hover:text-indigo-300 transition-colors disabled:opacity-50",
                                                onclick: {
                                                    let file_id = file.id.clone();
                                                    let filename = file.filename.clone();
                                                    move |_| {
                                                        let file_id = file_id.clone();
                                                        let filename = filename.clone();
                                                        let token = auth.read().token.clone();
                                                        busy_file_id.set(Some(file_id.clone()));
                                                        action_error.set(None);
                                                        spawn(async move {
                                                            match crate::services::api::download_file(file_id, token).await {
                                                                Ok(bytes) => {
                                                                    let bytes_json = serde_json::to_string(&bytes).unwrap_or_else(|_| "[]".to_string());
                                                                    let name_json = serde_json::to_string(&filename).unwrap_or_else(|_| "\"download\"".to_string());
                                                                    let js = format!(
                                                                        "const blob = new Blob([new Uint8Array({})]); const url = URL.createObjectURL(blob); const a = document.createElement('a'); a.href = url; a.download = {}; document.body.appendChild(a); a.click(); a.remove(); URL.revokeObjectURL(url);",
                                                                        bytes_json, name_json
                                                                    );
                                                                    let _ = document::eval(&js).await;
                                                                }
                                                                Err(e) => action_error.set(Some(e.to_string())),
                                                            }
                                                            busy_file_id.set(None);
                                                        });
                                                    }
                                                },
                                                "Download"
                                            }
                                            button {
                                                r#type: "button",
                                                disabled: busy_file_id().as_deref() == Some(file.id.as_str()),
                                                class: "px-2.5 py-1 rounded-md bg-[#18181b] hover:bg-red-950/50 border border-zinc-800 hover:border-red-700/50 text-xs text-zinc-400 hover:text-red-300 transition-colors disabled:opacity-50",
                                                onclick: {
                                                    let file_id = file.id.clone();
                                                    move |_| {
                                                        let file_id = file_id.clone();
                                                        let token = auth.read().token.clone();
                                                        busy_file_id.set(Some(file_id.clone()));
                                                        action_error.set(None);
                                                        spawn(async move {
                                                            match crate::services::api::delete_file(file_id, token).await {
                                                                Ok(_) => files_state.refresh(),
                                                                Err(e) => action_error.set(Some(e.to_string())),
                                                            }
                                                            busy_file_id.set(None);
                                                        });
                                                    }
                                                },
                                                "Delete"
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
    }
}
