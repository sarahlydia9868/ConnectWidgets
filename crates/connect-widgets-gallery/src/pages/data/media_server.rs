use dioxus::prelude::Signal;

use super::media_samples::ExplorerEntry;

#[cfg(any(feature = "desktop", feature = "mobile"))]
const MAX_STREAM_CHUNK: u64 = 2 * 1024 * 1024;

#[cfg(any(feature = "desktop", feature = "mobile"))]
#[derive(Clone)]
enum MediaBacking {
    Disk(std::path::PathBuf),
    Memory {
        ext: String,
        bytes: std::sync::Arc<Vec<u8>>,
    },
}

#[cfg(any(feature = "desktop", feature = "mobile"))]
fn mime_for_ext(ext: &str) -> &'static str {
    match ext.to_ascii_lowercase().as_str() {
        "mp4" | "m4v" => "video/mp4",
        "mkv" => "video/x-matroska",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "ogv" => "video/ogg",
        "wav" => "audio/wav",
        "mp3" => "audio/mpeg",
        "flac" => "audio/flac",
        "m4a" | "aac" => "audio/mp4",
        "ogg" => "audio/ogg",
        "png" => "image/png",
        "svg" => "image/svg+xml",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "jpg" | "jpeg" => "image/jpeg",
        _ => "application/octet-stream",
    }
}

#[cfg(feature = "desktop")]
use dioxus::desktop::{use_asset_handler, wry};
#[cfg(all(feature = "mobile", not(feature = "desktop")))]
use dioxus::mobile::{use_asset_handler, wry};

#[cfg(any(feature = "desktop", feature = "mobile"))]
pub fn use_sample_media_server(entries: Signal<Vec<ExplorerEntry>>) {
    use dioxus::prelude::{use_hook, Readable};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::io::{Read, Seek, SeekFrom};
    use std::rc::Rc;

    if cfg!(test) {
        return;
    }

    let shared_map: Rc<RefCell<HashMap<String, MediaBacking>>> =
        use_hook(|| Rc::new(RefCell::new(HashMap::new())));

    {
        let mut map = shared_map.borrow_mut();
        for e in entries.read().iter() {
            if let Some(p) = &e.disk_path {
                map.insert(e.source.id.clone(), MediaBacking::Disk(p.clone()));
            } else if let Some(blob) = &e.mem_blob {
                let ext = e
                    .source
                    .name
                    .rsplit_once('.')
                    .map(|(_, s)| s.to_string())
                    .unwrap_or_default();
                map.insert(
                    e.source.id.clone(),
                    MediaBacking::Memory {
                        ext,
                        bytes: blob.clone(),
                    },
                );
            }
        }
    }

    let map_for_handler = shared_map.clone();
    use_asset_handler("cwmedia", move |request, responder| {
        use wry::http::{Response, StatusCode};

        let key = request
            .uri()
            .path()
            .trim_start_matches('/')
            .strip_prefix("cwmedia/")
            .unwrap_or_default();

        let Some(backing) = map_for_handler.borrow().get(key).cloned() else {
            if let Ok(resp) = Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Vec::new())
            {
                responder.respond(resp);
            }
            return;
        };

        let range_hdr = request
            .headers()
            .get("range")
            .or_else(|| request.headers().get("Range"))
            .and_then(|v| v.to_str().ok());

        match backing {
            MediaBacking::Memory { ext, bytes } => {
                let total_len = bytes.len() as u64;
                let mime = mime_for_ext(&ext);
                if let Some(r_str) = range_hdr.and_then(|s| s.strip_prefix("bytes=")) {
                    if total_len > 0 {
                        let (s_part, e_part) = r_str.split_once('-').unwrap_or((r_str, ""));
                        let start = s_part.parse::<u64>().unwrap_or(0).min(total_len - 1);
                        let max_end = start.saturating_add(MAX_STREAM_CHUNK - 1).min(total_len - 1);
                        let end = match e_part.trim().parse::<u64>() {
                            Ok(req_end) => req_end.min(max_end).max(start),
                            Err(_) => max_end,
                        };
                        let slice = bytes[start as usize..=end as usize].to_vec();
                        if let Ok(resp) = Response::builder()
                            .status(StatusCode::PARTIAL_CONTENT)
                            .header("Content-Type", mime)
                            .header("Accept-Ranges", "bytes")
                            .header("Content-Length", slice.len().to_string())
                            .header(
                                "Content-Range",
                                format!("bytes {start}-{end}/{total_len}"),
                            )
                            .body(slice)
                        {
                            responder.respond(resp);
                            return;
                        }
                    }
                }
                let non_range_cap = if mime.starts_with("image/") {
                    32 * 1024 * 1024
                } else {
                    MAX_STREAM_CHUNK
                };
                let take_n = total_len.min(non_range_cap) as usize;
                let head = bytes[..take_n].to_vec();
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
            }
            MediaBacking::Disk(file_path) => {
                let Ok(mut file) = std::fs::File::open(&file_path) else {
                    if let Ok(resp) = Response::builder()
                        .status(StatusCode::NOT_FOUND)
                        .body(Vec::new())
                    {
                        responder.respond(resp);
                    }
                    return;
                };
                let total_len = file.metadata().map(|m| m.len()).unwrap_or(0);
                let ext = file_path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or_default();
                let mime = mime_for_ext(ext);

                if let Some(r_str) = range_hdr.and_then(|s| s.strip_prefix("bytes=")) {
                    if total_len > 0 {
                        let (s_part, e_part) = r_str.split_once('-').unwrap_or((r_str, ""));
                        let start = s_part.parse::<u64>().unwrap_or(0).min(total_len - 1);
                        let max_end = start.saturating_add(MAX_STREAM_CHUNK - 1).min(total_len - 1);
                        let end = match e_part.trim().parse::<u64>() {
                            Ok(req_end) => req_end.min(max_end).max(start),
                            Err(_) => max_end,
                        };
                        let chunk_len = (end - start + 1) as usize;
                        let mut buf = vec![0_u8; chunk_len];
                        if file.seek(SeekFrom::Start(start)).is_ok()
                            && file.read_exact(&mut buf).is_ok()
                        {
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
            }
        }
    });
}

#[cfg(not(any(feature = "desktop", feature = "mobile")))]
pub fn use_sample_media_server(_entries: Signal<Vec<ExplorerEntry>>) {}
