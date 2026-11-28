use std::path::{Path, PathBuf};

use dioxus::prelude::Signal;

use super::media_samples::ExplorerEntry;

#[cfg(feature = "desktop")]
const MAX_STREAM_CHUNK: u64 = 2 * 1024 * 1024;

#[cfg(feature = "desktop")]
fn mime_for_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("mp4" | "m4v") => "video/mp4",
        Some("mkv") => "video/x-matroska",
        Some("webm") => "video/webm",
        Some("mov") => "video/quicktime",
        Some("ogv") => "video/ogg",
        Some("wav") => "audio/wav",
        Some("mp3") => "audio/mpeg",
        Some("flac") => "audio/flac",
        Some("m4a" | "aac") => "audio/mp4",
        Some("ogg") => "audio/ogg",
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("bmp") => "image/bmp",
        Some("ico") => "image/x-icon",
        Some("jpg" | "jpeg") => "image/jpeg",
        _ => "application/octet-stream",
    }
}

#[cfg(feature = "desktop")]
pub fn use_sample_media_server(entries: Signal<Vec<ExplorerEntry>>) {
    use dioxus::prelude::{use_hook, Readable};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::io::{Read, Seek, SeekFrom};
    use std::rc::Rc;

    if cfg!(test) {
        return;
    }

    let shared_map: Rc<RefCell<HashMap<String, PathBuf>>> =
        use_hook(|| Rc::new(RefCell::new(HashMap::new())));

    {
        let mut map = shared_map.borrow_mut();
        for e in entries.read().iter() {
            if let Some(p) = &e.disk_path {
                map.insert(e.source.id.clone(), p.clone());
            }
        }
    }

    let map_for_handler = shared_map.clone();
    dioxus::desktop::use_asset_handler("cwmedia", move |request, responder| {
        use dioxus::desktop::wry::http::{Response, StatusCode};

        let key = request
            .uri()
            .path()
            .trim_start_matches('/')
            .strip_prefix("cwmedia/")
            .unwrap_or_default();

        let file_path = map_for_handler.borrow().get(key).cloned();
        let Some(ref file_path) = file_path else {
            if let Ok(resp) = Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Vec::new())
            {
                responder.respond(resp);
            }
            return;
        };

        let Ok(mut file) = std::fs::File::open(file_path) else {
            if let Ok(resp) = Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Vec::new())
            {
                responder.respond(resp);
            }
            return;
        };

        let total_len = file.metadata().map(|m| m.len()).unwrap_or(0);
        let mime = mime_for_path(file_path);
        let range_hdr = request
            .headers()
            .get("range")
            .or_else(|| request.headers().get("Range"))
            .and_then(|v| v.to_str().ok());

        if let Some(r_str) = range_hdr.and_then(|s| s.strip_prefix("bytes=")) {
            if total_len > 0 {
                let (s_part, e_part) = r_str.split_once('-').unwrap_or((r_str, ""));
                let start = s_part.parse::<u64>().unwrap_or(0).min(total_len - 1);
                let max_chunk_end = start.saturating_add(MAX_STREAM_CHUNK - 1).min(total_len - 1);
                let end = match e_part.trim().parse::<u64>() {
                    Ok(req_end) => req_end.min(max_chunk_end).max(start),
                    Err(_) => max_chunk_end,
                };
                let chunk_len = (end - start + 1) as usize;
                let mut buf = vec![0_u8; chunk_len];
                if file.seek(SeekFrom::Start(start)).is_ok() && file.read_exact(&mut buf).is_ok() {
                    if let Ok(resp) = Response::builder()
                        .status(StatusCode::PARTIAL_CONTENT)
                        .header("Content-Type", mime)
                        .header("Accept-Ranges", "bytes")
                        .header("Content-Length", chunk_len.to_string())
                        .header(
                            "Content-Range",
                            format!("bytes {start}-{end}/{total_len}"),
                        )
                        .body(buf)
                    {
                        responder.respond(resp);
                        return;
                    }
                }
            }
        }

        // Cap non-Range reads for video/audio/binary to 2 MB so 2 GB+ files never allocate in RAM,
        // while allowing complete 200 OK delivery for images up to 32 MB.
        let non_range_cap = if mime.starts_with("image/") {
            32 * 1024 * 1024
        } else {
            MAX_STREAM_CHUNK
        };
        let safe_read = total_len.min(non_range_cap) as usize;
        let mut head = Vec::with_capacity(safe_read);
        let _ = (&mut file).take(safe_read as u64).read_to_end(&mut head);
        let status = if total_len > non_range_cap {
            StatusCode::PARTIAL_CONTENT
        } else {
            StatusCode::OK
        };
        let mut builder = Response::builder()
            .status(status)
            .header("Content-Type", mime)
            .header("Accept-Ranges", "bytes")
            .header("Content-Length", head.len().to_string());
        if total_len > non_range_cap && !head.is_empty() {
            builder = builder.header(
                "Content-Range",
                format!("bytes 0-{}/{total_len}", head.len() - 1),
            );
        }
        if let Ok(resp) = builder.body(head) {
            responder.respond(resp);
        }
    });
}

#[cfg(not(feature = "desktop"))]
pub fn use_sample_media_server(_entries: Signal<Vec<ExplorerEntry>>) {}
