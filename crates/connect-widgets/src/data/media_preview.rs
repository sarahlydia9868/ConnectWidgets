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
) -> Element {
    let Some(item) = source else {
        return rsx! {
            EmptyState {
                icon: IconName::Folder,
                title: "No file selected".to_string(),
                description: "Choose an item from the tree or list to preview.".to_string(),
            }
        };
    };

    match item.kind {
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
    }
}
