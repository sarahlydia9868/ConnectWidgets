use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use connect_widgets::{detect_media_kind, MediaKind, MediaSource};
use dioxus::html::FileEngine;

use super::media_samples::ExplorerEntry;

static NEXT_IMPORT_ID: AtomicUsize = AtomicUsize::new(1);

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn to_base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64[((triple >> 18) & 0x3F) as usize] as char);
        out.push(B64[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            B64[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            B64[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn format_bytes(len: u64) -> String {
    if len < 1024 {
        format!("{len} B")
    } else if len < 1024 * 1024 {
        format!("{:.1} KB", len as f64 / 1024.0)
    } else {
        format!("{:.2} MB", len as f64 / (1024.0 * 1024.0))
    }
}

fn web_mime_for_name(name: &str, kind: &MediaKind) -> &'static str {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match (kind, ext.as_str()) {
        (MediaKind::Image, "svg") => "image/svg+xml",
        (MediaKind::Image, "png") => "image/png",
        (MediaKind::Image, "webp") => "image/webp",
        (MediaKind::Image, "gif") => "image/gif",
        (MediaKind::Image, _) => "image/jpeg",
        (MediaKind::Video, "webm") => "video/webm",
        (MediaKind::Video, _) => "video/mp4",
        (MediaKind::Audio, "mp3") => "audio/mpeg",
        (MediaKind::Audio, "ogg") => "audio/ogg",
        (MediaKind::Audio, _) => "audio/wav",
        _ => "application/octet-stream",
    }
}

pub async fn import_files_from_engine(engine: Arc<dyn FileEngine>) -> Vec<ExplorerEntry> {
    let mut imported = Vec::new();
    for raw in engine.files() {
        let n = NEXT_IMPORT_ID.fetch_add(1, Ordering::Relaxed);
        let id = format!("imp-{n}");
        let p = Path::new(&raw);
        let name = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(raw.as_str())
            .to_string();
        let kind = detect_media_kind(&name);
        let badge = kind.badge_label();

        if p.exists() {
            let sz = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
            let meta = format!("{} · {badge}", format_bytes(sz));
            match &kind {
                MediaKind::Text { .. } => {
                    let bytes = std::fs::read(p).unwrap_or_default();
                    let capped = if bytes.len() > 512 * 1024 {
                        &bytes[..512 * 1024]
                    } else {
                        &bytes[..]
                    };
                    let txt = String::from_utf8_lossy(capped).into_owned();
                    imported.push(ExplorerEntry {
                        folder_id: "imported",
                        source: MediaSource::new(&id, name, kind, txt)
                            .with_subtitle("Imported Local File")
                            .with_meta(meta),
                        disk_path: Some(p.to_path_buf()),
                    });
                }
                _ => {
                    imported.push(ExplorerEntry {
                        folder_id: "imported",
                        source: MediaSource::new(&id, name, kind, format!("/cwmedia/{id}"))
                            .with_subtitle("Imported Local File")
                            .with_meta(meta),
                        disk_path: Some(p.to_path_buf()),
                    });
                }
            }
        } else if let MediaKind::Text { .. } = &kind {
            if let Some(txt) = engine.read_file_to_string(&raw).await {
                let meta = format!("{} · {badge}", format_bytes(txt.len() as u64));
                imported.push(ExplorerEntry {
                    folder_id: "imported",
                    source: MediaSource::new(&id, name, kind, txt)
                        .with_subtitle("Imported Browser File")
                        .with_meta(meta),
                    disk_path: None,
                });
            }
        } else if let Some(bytes) = engine.read_file(&raw).await {
            let mime = web_mime_for_name(&name, &kind);
            let meta = format!("{} · {badge}", format_bytes(bytes.len() as u64));
            let data_uri = format!("data:{mime};base64,{}", to_base64(&bytes));
            imported.push(ExplorerEntry {
                folder_id: "imported",
                source: MediaSource::new(&id, name, kind, data_uri)
                    .with_subtitle("Imported Browser File")
                    .with_meta(meta),
                disk_path: None,
            });
        }
    }
    imported
}
