use dioxus::html::HasFileData;
use dioxus::prelude::*;

use super::hex_tools::detect_magic_signature;
use super::hex_viewer::HexViewer;
use super::media_av::{AudioPlayer, VideoPlayer};
use super::media_image_text::{ImageViewer, TextDataViewer};
use crate::feedback::EmptyState;
use crate::icons::{Icon, IconName};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum MediaKind {
    Image,
    Video,
    Audio,
    Text { format: String },
    Binary,
}

impl MediaKind {
    pub fn icon(&self) -> IconName {
        match self {
            Self::Image => IconName::Palette,
            Self::Video => IconName::Film,
            Self::Audio => IconName::Volume,
            Self::Text { .. } => IconName::FileCode,
            Self::Binary => IconName::Terminal,
        }
    }

    pub fn badge_label(&self) -> String {
        match self {
            Self::Image => "IMG".to_string(),
            Self::Video => "VIDEO".to_string(),
            Self::Audio => "AUDIO".to_string(),
            Self::Text { format } => format.to_ascii_uppercase(),
            Self::Binary => "BIN".to_string(),
        }
    }
}

pub fn detect_media_kind(filename: &str) -> MediaKind {
    let ext = filename
        .rsplit_once('.')
        .map(|(_, e)| e.trim().to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "bmp" | "ico" => MediaKind::Image,
        "mp4" | "webm" | "mov" | "mkv" | "ogv" => MediaKind::Video,
        "wav" | "mp3" | "ogg" | "flac" | "m4a" | "aac" => MediaKind::Audio,
        "txt" | "md" | "rs" | "toml" | "json" | "csv" | "tsv" | "log" | "yaml" | "yml" | "xml"
        | "css" | "html" | "js" | "ts" => MediaKind::Text { format: ext },
        _ => MediaKind::Binary,
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MediaSource {
    pub id: String,
    pub name: String,
    pub kind: MediaKind,
    pub src: String,
    pub subtitle: Option<String>,
    pub meta: Option<String>,
    pub raw_bytes: Option<Vec<u8>>,
    pub base_offset: u64,
    pub total_bytes: Option<u64>,
    pub magic_signature: Option<String>,
}

impl MediaSource {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        kind: MediaKind,
        src: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
            src: src.into(),
            subtitle: None,
            meta: None,
            raw_bytes: None,
            base_offset: 0,
            total_bytes: None,
            magic_signature: None,
        }
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn with_meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    pub fn with_hex_window(mut self, bytes: Vec<u8>, base_offset: u64, total_bytes: u64) -> Self {
        if base_offset == 0 && self.magic_signature.is_none() {
            self.magic_signature = detect_magic_signature(&bytes).map(str::to_string);
        }
        self.raw_bytes = Some(bytes);
        self.base_offset = base_offset;
        self.total_bytes = Some(total_bytes);
        self
    }
}

#[component]
pub fn MediaPreviewer(
    source: Option<MediaSource>,
    #[props(default = 320.0)] height_px: f64,
    #[props(default)] position_label: Option<String>,
    #[props(default = false)] has_prev: bool,
    #[props(default = false)] has_next: bool,
    #[props(default)] on_prev: Option<EventHandler<()>>,
    #[props(default)] on_next: Option<EventHandler<()>>,
    #[props(default)] on_seek_offset: Option<EventHandler<u64>>,
    #[props(default)] on_search_pattern: Option<EventHandler<(Vec<u8>, u64)>>,
    #[props(default)] header_actions: Option<Element>,
    #[props(default)] on_drop_files: Option<EventHandler<std::sync::Arc<dyn dioxus::html::FileEngine>>>,
) -> Element {
    let mut drag_over = use_signal(|| false);
    let mut hex_mode = use_signal(|| false);
    let mut prev_id = use_signal(String::new);

    let cur_id = source.as_ref().map(|s| s.id.clone()).unwrap_or_default();
    if *prev_id.peek() != cur_id {
        prev_id.set(cur_id);
        hex_mode.set(false);
    }

    let can_drop = on_drop_files.is_some();
    let is_over = can_drop && drag_over();
    let is_binary = source
        .as_ref()
        .map(|s| s.kind == MediaKind::Binary)
        .unwrap_or(false);
    let can_toggle_hex = source
        .as_ref()
        .map(|s| {
            !is_binary && (s.raw_bytes.is_some() || matches!(s.kind, MediaKind::Text { .. }))
        })
        .unwrap_or(false);
    let show_hex = is_binary || (can_toggle_hex && hex_mode());
    let show_nav =
        on_prev.is_some() || on_next.is_some() || header_actions.is_some() || can_toggle_hex;

    let inner = match source {
        None => rsx! {
            EmptyState {
                icon: IconName::Folder,
                title: "No file selected".to_string(),
                description: "Choose an item from the tree or drop a file here to preview.".to_string(),
            }
        },
        Some(item) if show_hex => {
            let total = item
                .total_bytes
                .unwrap_or_else(|| item.raw_bytes.as_ref().map(|b| b.len() as u64).unwrap_or(item.src.len() as u64));
            let bytes = item
                .raw_bytes
                .unwrap_or_else(|| item.src.into_bytes());
            rsx! {
                HexViewer {
                    bytes,
                    base_offset: item.base_offset,
                    total_size: total,
                    title: Some(item.name),
                    magic_signature: item.magic_signature,
                    max_height_px: height_px,
                    on_seek_offset,
                    on_search_pattern,
                }
            }
        }
        Some(item) => match item.kind {
            MediaKind::Image => rsx! {
                ImageViewer {
                    src: item.src,
                    title: Some(item.name),
                    meta: item.meta,
                    height_px,
                }
            },
            MediaKind::Video => rsx! {
                VideoPlayer {
                    src: item.src,
                    title: Some(item.name),
                    meta: item.meta,
                    max_height_px: height_px,
                }
            },
            MediaKind::Audio => rsx! {
                AudioPlayer {
                    src: item.src,
                    title: item.name,
                    subtitle: item.subtitle,
                    meta: item.meta,
                }
            },
            MediaKind::Text { format } => rsx! {
                TextDataViewer {
                    content: item.src,
                    title: Some(item.name),
                    format,
                    max_height_px: height_px,
                    base_offset: item.base_offset,
                    total_bytes: item.total_bytes,
                    on_seek_offset,
                }
            },
            MediaKind::Binary => unreachable!(),
        },
    };

    rsx! {
        div {
            tabindex: if show_nav { "0" } else { "" },
            class: "cw-stack-xs cw-w-full",
            style: "position:relative;outline:none;",
            onkeydown: move |evt| {
                if evt.modifiers().alt() {
                    match evt.key() {
                        Key::ArrowLeft if has_prev => {
                            if let Some(cb) = &on_prev {
                                evt.prevent_default();
                                cb.call(());
                            }
                        }
                        Key::ArrowRight if has_next => {
                            if let Some(cb) = &on_next {
                                evt.prevent_default();
                                cb.call(());
                            }
                        }
                        _ => {}
                    }
                }
            },
            ondragover: move |evt| {
                if can_drop {
                    evt.prevent_default();
                    drag_over.set(true);
                }
            },
            ondragleave: move |_| {
                if can_drop {
                    drag_over.set(false);
                }
            },
            ondrop: move |evt| {
                if can_drop {
                    evt.prevent_default();
                    drag_over.set(false);
                    if let (Some(engine), Some(cb)) = (evt.files(), &on_drop_files) {
                        cb.call(engine);
                    }
                }
            },
            if show_nav {
                div {
                    class: "cw-row-between",
                    style: "padding:2px 4px;",
                    div {
                        class: "cw-row",
                        style: "gap:6px;",
                        if on_prev.is_some() || on_next.is_some() {
                            button {
                                r#type: "button",
                                disabled: !has_prev,
                                title: "Previous item (Alt+←)",
                                aria_label: "Previous item",
                                class: "cw-icon-btn cw-icon-btn-sm cw-btn-standard",
                                onclick: move |_| {
                                    if let Some(cb) = &on_prev {
                                        cb.call(());
                                    }
                                },
                                Icon { name: IconName::ChevronLeft, size: 14 }
                            }
                            if let Some(pos) = position_label {
                                span {
                                    class: "cw-mono cw-text-xs cw-tabular cw-text-muted",
                                    style: "min-width:44px;text-align:center;font-weight:700;",
                                    "{pos}"
                                }
                            }
                            button {
                                r#type: "button",
                                disabled: !has_next,
                                title: "Next item (Alt+→)",
                                aria_label: "Next item",
                                class: "cw-icon-btn cw-icon-btn-sm cw-btn-standard",
                                onclick: move |_| {
                                    if let Some(cb) = &on_next {
                                        cb.call(());
                                    }
                                },
                                Icon { name: IconName::ChevronRight, size: 14 }
                            }
                        }
                    }
                    div {
                        class: "cw-row",
                        style: "gap:6px;",
                        if can_toggle_hex {
                            button {
                                r#type: "button",
                                class: if hex_mode() { "cw-btn-accent cw-mono cw-text-xs" } else { "cw-btn-standard cw-mono cw-text-xs" },
                                style: "height:28px;padding:0 10px;border-radius:8px;font-weight:700;cursor:pointer;",
                                onclick: move |_| hex_mode.set(!hex_mode()),
                                "Hex (HxD)"
                            }
                        }
                        if let Some(act) = header_actions {
                            {act}
                        }
                    }
                }
            }
            {inner}
            if is_over {
                div {
                    aria_hidden: "true",
                    style: "position:absolute;inset:0;z-index:30;border-radius:18px;\
                            border:2px dashed var(--cw-accent-primary);\
                            background:rgba(var(--cw-accent-rgb),0.18);\
                            backdrop-filter:blur(4px);display:flex;align-items:center;\
                            justify-content:center;pointer-events:none;",
                    span {
                        class: "cw-flyout cw-text-sm cw-text-fg",
                        style: "padding:8px 16px;border-radius:999px;font-weight:700;",
                        "Drop file to preview"
                    }
                }
            }
        }
    }
}
