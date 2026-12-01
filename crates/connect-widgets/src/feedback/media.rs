use dioxus::html::HasFileData;
use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PresenceStatus {
    Online,
    Busy,
    Away,
    Offline,
}

fn initials_for(name: &str) -> String {
    let mut out = String::new();
    for part in name.split_whitespace().take(2) {
        if let Some(ch) = part.chars().next() {
            out.push(ch.to_ascii_uppercase());
        }
    }
    if out.is_empty() {
        out.push('U');
    }
    out
}

#[component]
pub fn Avatar(
    name: String,
    #[props(default = 36)] size_px: u32,
    #[props(default)] status: Option<PresenceStatus>,
) -> Element {
    let init = initials_for(&name);
    let font_px = (size_px / 3).max(11);

    rsx! {
        div {
            title: "{name}",
            style: "position:relative;width:{size_px}px;height:{size_px}px;flex-shrink:0;display:inline-flex;",
            div {
                style: "width:100%;height:100%;border-radius:999px;display:flex;align-items:center;justify-content:center;\
                        font-size:{font_px}px;font-weight:800;color:#ffffff;\
                        background:linear-gradient(135deg,var(--cw-accent-hover-top),var(--cw-accent-dark));\
                        border:1px solid rgba(255,255,255,0.24);",
                "{init}"
            }
            if let Some(st) = status {
                {
                    let dot_color = match st {
                        PresenceStatus::Online => "#34d399",
                        PresenceStatus::Busy => "#fb7185",
                        PresenceStatus::Away => "#fbbf24",
                        PresenceStatus::Offline => "#94a3b8",
                    };
                    rsx! {
                        span {
                            style: "position:absolute;right:0;bottom:0;width:10px;height:10px;border-radius:999px;\
                                    background:{dot_color};border:2px solid var(--cw-bg-app);",
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AvatarGroup(
    names: Vec<String>,
    #[props(default = 3)] max: usize,
) -> Element {
    let visible: Vec<String> = names.iter().take(max).cloned().collect();
    let extra = names.len().saturating_sub(max);

    rsx! {
        div {
            style: "display:inline-flex;align-items:center;",
            for (idx, nm) in visible.iter().enumerate() {
                {
                    let margin = if idx == 0 { "0px" } else { "-10px" };
                    rsx! {
                        div {
                            key: "{nm}-{idx}",
                            style: "margin-left:{margin};",
                            Avatar { name: nm.clone(), size_px: 34 }
                        }
                    }
                }
            }
            if extra > 0 {
                div {
                    class: "cw-card cw-tabular cw-text-xs cw-text-fg",
                    style: "margin-left:-10px;width:34px;height:34px;border-radius:999px;display:flex;\
                            align-items:center;justify-content:center;font-weight:700;",
                    "+{extra}"
                }
            }
        }
    }
}

#[component]
pub fn Skeleton(
    #[props(default = false)] circle: bool,
    #[props(default)] style: String,
) -> Element {
    let radius = if circle { "9999px" } else { "10px" };
    rsx! {
        div {
            aria_hidden: "true",
            class: "cw-anim-shimmer",
            style: "border-radius:{radius};{style}",
        }
    }
}

#[component]
pub fn EmptyState(
    #[props(default)] icon: Option<IconName>,
    title: String,
    description: String,
    #[props(default)] action: Option<Element>,
) -> Element {
    rsx! {
        div {
            class: "cw-card cw-stack-sm cw-w-full",
            style: "border-radius:18px;padding:24px;align-items:center;text-align:center;",
            if let Some(ic) = icon {
                div {
                    style: "width:40px;height:40px;border-radius:14px;background:var(--cw-bg-subtle);\
                            border:1px solid var(--cw-border);display:flex;align-items:center;justify-content:center;",
                    Icon { name: ic, size: 18, class: "cw-text-accent".to_string() }
                }
            }
            div { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
            p { class: "cw-text-xs cw-text-muted", "{description}" }
            if let Some(act) = action {
                {act}
            }
        }
    }
}

#[component]
pub fn FileDropzone(
    #[props(default = "*/*".to_string())] accept: String,
    #[props(default = "Drop file here or".to_string())] prompt_prefix: String,
    #[props(default = "browse".to_string())] browse_label: String,
    #[props(default = "Supports common project assets".to_string())] hint: String,
    #[props(default = false)] multiple: bool,
    #[props(default = false)] directory: bool,
    #[props(default = false)] compact: bool,
    #[props(default)] on_file_selected: EventHandler<String>,
    #[props(default)] on_files_engine: Option<EventHandler<std::sync::Arc<dyn dioxus::html::FileEngine>>>,
) -> Element {
    let mut drag_over = use_signal(|| false);
    let picker_busy = use_signal(|| false);
    let use_native_picker = cfg!(all(feature = "desktop", not(target_arch = "wasm32")));
    let accept_for_click = accept.clone();
    let is_over = drag_over();
    let border_css = if is_over {
        "border:1.5px dashed var(--cw-accent-primary);background:rgba(var(--cw-accent-rgb),0.12);"
    } else {
        "border:1.5px dashed var(--cw-border-strong);background:var(--cw-bg-input);"
    };
    let layout_css = if compact {
        format!(
            "position:relative;{border_css}border-radius:14px;padding:10px 16px;\
             cursor:pointer;display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:10px;transition:all 0.15s ease;"
        )
    } else {
        format!(
            "position:relative;{border_css}border-radius:18px;padding:24px;\
             text-align:center;cursor:pointer;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:6px;transition:all 0.15s ease;"
        )
    };

    rsx! {
        label {
            "data-dragover": "{is_over}",
            class: "cw-w-full",
            style: "{layout_css}",
            ondragover: move |evt| {
                evt.prevent_default();
                drag_over.set(true);
            },
            ondragleave: move |_| drag_over.set(false),
            ondrop: move |evt| {
                evt.prevent_default();
                drag_over.set(false);
                if let Some(engine) = evt.files() {
                    if let Some(first) = engine.files().into_iter().next() {
                        on_file_selected.call(first);
                    }
                    if let Some(cb_eng) = &on_files_engine {
                        cb_eng.call(engine);
                    }
                }
            },
            onclick: move |evt| {
                handle_dropzone_click(
                    &evt,
                    picker_busy,
                    &accept_for_click,
                    multiple,
                    directory,
                    on_file_selected,
                    on_files_engine,
                );
            },
            if !use_native_picker {
                input {
                    r#type: "file",
                    accept: "{accept}",
                    multiple,
                    directory,
                    style: "position:absolute;inset:0;opacity:0;cursor:pointer;width:100%;height:100%;",
                    onchange: move |evt| {
                        if let Some(engine) = evt.files() {
                            if let Some(first) = engine.files().into_iter().next() {
                                on_file_selected.call(first);
                            }
                            if let Some(cb_eng) = &on_files_engine {
                                cb_eng.call(engine);
                            }
                        }
                    },
                }
            }
            div {
                class: if compact { "cw-row" } else { "cw-stack-xs" },
                style: if compact { "gap:8px;pointer-events:none;" } else { "align-items:center;pointer-events:none;" },
                Icon { name: IconName::Upload, size: if compact { 16 } else { 20 }, class: "cw-text-accent cw-shrink-0".to_string() }
                div {
                    class: "cw-text-sm cw-text-fg",
                    style: "font-weight:700;",
                    "{prompt_prefix} "
                    span {
                        class: "cw-text-accent",
                        style: "text-decoration:underline;",
                        "{browse_label}"
                    }
                }
            }
            div {
                class: "cw-text-xs cw-text-subtle",
                style: "pointer-events:none;",
                "{hint}"
            }
        }
    }
}

#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
fn handle_dropzone_click(
    evt: &MouseEvent,
    mut picker_busy: Signal<bool>,
    accept: &str,
    multiple: bool,
    directory: bool,
    on_file_selected: EventHandler<String>,
    on_files_engine: Option<EventHandler<std::sync::Arc<dyn dioxus::html::FileEngine>>>,
) {
    evt.prevent_default();
    if *picker_busy.peek() {
        return;
    }
    picker_busy.set(true);
    let accept_spec = accept.to_string();
    spawn(async move {
        let paths =
            super::file_picker::pick_dropzone_paths_async(&accept_spec, multiple, directory).await;
        picker_busy.set(false);
        if let Some(first) = paths.first() {
            on_file_selected.call(first.to_string_lossy().into_owned());
        }
        if !paths.is_empty() {
            if let Some(eng_handler) = &on_files_engine {
                let eng = std::sync::Arc::new(super::file_picker::NativePathsFileEngine::new(paths));
                eng_handler.call(eng);
            }
        }
    });
}

#[cfg(not(all(feature = "desktop", not(target_arch = "wasm32"))))]
fn handle_dropzone_click(
    _evt: &MouseEvent,
    _picker_busy: Signal<bool>,
    _accept: &str,
    _multiple: bool,
    _directory: bool,
    _on_file_selected: EventHandler<String>,
    _on_files_engine: Option<EventHandler<std::sync::Arc<dyn dioxus::html::FileEngine>>>,
) {
}
