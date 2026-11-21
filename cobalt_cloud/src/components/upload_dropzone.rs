use dioxus::html::{FileData, HasFileData};
use dioxus::prelude::*;
use uuid::Uuid;

#[component]
pub fn UploadDropzone() -> Element {
    let mut is_dragging = use_signal(|| false);
    let files_state = crate::hooks::use_files::use_files_state();
    let auth = crate::hooks::use_auth::use_auth_state();

    let process_files = move |files: Vec<FileData>| {
        for file in files {
            let mut files_state = files_state;
            let token = auth.peek().token.clone();

            let original_name = file.name();
            let file_name = std::path::Path::new(&original_name)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or(original_name);

            let upload_id = Uuid::new_v4().to_string();

            files_state.add_pending(crate::hooks::use_files::PendingUpload {
                id: upload_id.clone(),
                filename: file_name.clone(),
                progress: 10,
                status: "Preparing upload...".to_string(),
            });

            spawn(async move {
                if let Ok(bytes) = file.read_bytes().await {
                    files_state.update_pending(
                        &upload_id,
                        50,
                        format!("Sending ({} KB)", bytes.len() / 1024),
                    );

                    match crate::services::api::upload_file_bytes(file_name.clone(), bytes.to_vec(), token).await {
                        Ok(_) => {
                            files_state.update_pending(&upload_id, 100, "Completed".to_string());
                            files_state.refresh();
                            files_state.remove_pending(&upload_id);
                        }
                        Err(e) => {
                            files_state.update_pending(&upload_id, 0, format!("Failed: {}", e));
                        }
                    }
                } else {
                    files_state.update_pending(&upload_id, 0, "Could not read file data".to_string());
                }
            });
        }
    };

    let ondragenter = move |evt: DragEvent| {
        evt.prevent_default();
        is_dragging.set(true);
    };
    let ondragleave = move |evt: DragEvent| {
        evt.prevent_default();
        is_dragging.set(false);
    };
    let ondragover = move |evt: DragEvent| {
        evt.prevent_default();
    };

    let ondrop = move |evt: DragEvent| {
        evt.prevent_default();
        is_dragging.set(false);
        process_files(evt.files());
    };

    let onchange = move |evt: FormEvent| {
        evt.prevent_default();
        process_files(evt.files());
    };

    rsx! {
        label {
            class: "block w-full border border-dashed rounded-xl p-8 text-center transition-all cursor-pointer select-none",
            class: if is_dragging() {
                "border-indigo-500 bg-indigo-500/10 ring-2 ring-indigo-500/20"
            } else {
                "border-zinc-800 bg-[#141417]/50 hover:border-zinc-700 hover:bg-[#18181b]"
            },

            ondragenter: ondragenter,
            ondragleave: ondragleave,
            ondragover: ondragover,
            ondrop: ondrop,

            input {
                r#type: "file",
                multiple: true,
                accept: "*/*",
                style: "display: none;",
                onchange: onchange,
            }

            div { class: "pointer-events-none flex flex-col items-center justify-center",
                div { class: "w-10 h-10 rounded-lg bg-zinc-800/80 border border-zinc-700/60 text-zinc-400 flex items-center justify-center mb-3",
                    svg {
                        class: "w-5 h-5",
                        fill: "none",
                        view_box: "0 0 24 24",
                        stroke: "currentColor",
                        stroke_width: "1.75",
                        path {
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            d: "M7 16a4 4 0 01-.88-7.903A5 5 0 1115.9 6L16 6a5 5 0 011 9.9M15 13l-3-3m0 0l-3 3m3-3v12"
                        }
                    }
                }
                p { class: "text-xs font-medium text-zinc-200 mb-1",
                    if is_dragging() { "Drop files to upload" } else { "Drop files here or click to browse" }
                }
                p { class: "text-[11px] text-zinc-500", "Supports any file up to 1 GB" }
            }
        }
    }
}
