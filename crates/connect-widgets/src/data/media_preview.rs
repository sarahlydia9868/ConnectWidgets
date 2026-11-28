use dioxus::html::HasFileData;
use dioxus::prelude::*;

use super::media_av::{AudioPlayer, VideoPlayer};
use super::media_image_text::{ImageViewer, TextDataViewer};
use crate::feedback::EmptyState;
use crate::icons::IconName;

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
            Self::Binary => IconName::Folder,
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
}

#[component]
pub fn MediaPreviewer(
    source: Option<MediaSource>,
    #[props(default = 320.0)] height_px: f64,
    #[props(default)] on_drop_files: Option<EventHandler<std::sync::Arc<dyn dioxus::html::FileEngine>>>,
) -> Element {
    let mut drag_over = use_signal(|| false);
    let can_drop = on_drop_files.is_some();
    let is_over = can_drop && drag_over();

    let inner = match source {
        None => rsx! {
            EmptyState {
                icon: IconName::Folder,
                title: "No file selected".to_string(),
                description: "Choose an item from the tree or drop a file here to preview.".to_string(),
            }
        },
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
                }
            },
            MediaKind::Binary => rsx! {
                EmptyState {
                    icon: IconName::Info,
                    title: item.name,
                    description: item.meta.unwrap_or_else(|| "Binary file preview unavailable.".to_string()),
                }
            },
        },
    };

    rsx! {
        div {
            style: "position:relative;width:100%;",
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
