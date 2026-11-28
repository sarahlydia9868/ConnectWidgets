use std::path::{Path, PathBuf};

use connect_widgets::{MediaKind, MediaSource};
use dioxus::prelude::Signal;

#[derive(Clone, Debug)]
pub struct ExplorerEntry {
    pub folder_id: &'static str,
    pub source: MediaSource,
    pub disk_path: Option<PathBuf>,
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn encode_base64(bytes: &[u8]) -> String {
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

fn synth_chime_wav_data_uri() -> String {
    let sample_rate: u32 = 22_050;
    let duration_sec = 2.4_f64;
    let num_samples = (sample_rate as f64 * duration_sec) as u32;
    let data_bytes = num_samples * 2;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);

    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());

    let notes = [523.25_f64, 659.25, 783.99, 1046.50];
    for i in 0..num_samples {
        let t = i as f64 / sample_rate as f64;
        let step = ((t / 0.55) as usize).min(notes.len() - 1);
        let local_t = t - (step as f64 * 0.55);
        let env = (-local_t * 3.4).exp() * (local_t / 0.015).min(1.0);
        let f = notes[step];
        let wave = (std::f64::consts::TAU * f * t).sin() * 0.65
            + (std::f64::consts::TAU * f * 2.0 * t).sin() * 0.22;
        let sample = (wave * env * 18_000.0).clamp(-32_767.0, 32_767.0) as i16;
        wav.extend_from_slice(&sample.to_le_bytes());
    }

    format!("data:audio/wav;base64,{}", encode_base64(&wav))
}

fn format_file_len(len: u64) -> String {
    if len < 1024 {
        format!("{len} B")
    } else if len < 1024 * 1024 {
        format!("{:.0} KB", len as f64 / 1024.0)
    } else {
        format!("{:.1} MB", len as f64 / (1024.0 * 1024.0))
    }
}

fn find_files_with_ext(root: &Path, exts: &[&str], limit: usize, out: &mut Vec<PathBuf>) {
    if out.len() >= limit || !root.exists() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= limit {
            break;
        }
        let p = entry.path();
        if p.is_dir() {
            find_files_with_ext(&p, exts, limit, out);
        } else if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
            let low = ext.to_ascii_lowercase();
            if exts.iter().any(|want| *want == low) {
                out.push(p);
            }
        }
    }
}

pub fn discover_explorer_entries() -> Vec<ExplorerEntry> {
    let mut entries = Vec::new();
    let mut seq = 1_usize;

    // 1. Images (System Wallpapers + App Icon + Vector Diagram)
    let mut sys_imgs = Vec::new();
    find_files_with_ext(
        Path::new(r"C:\Windows\Web\Wallpaper"),
        &["jpg", "jpeg", "png"],
        2,
        &mut sys_imgs,
    );
    for p in sys_imgs {
        let id = format!("disk-{seq}");
        seq += 1;
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("wallpaper.jpg")
            .to_string();
        let sz = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        entries.push(ExplorerEntry {
            folder_id: "images",
            source: MediaSource::new(&id, name, MediaKind::Image, format!("/cwmedia/{id}"))
                .with_subtitle("System Wallpaper")
                .with_meta(format!("{} · IMG", format_file_len(sz))),
            disk_path: Some(p),
        });
    }

    entries.push(ExplorerEntry {
        folder_id: "images",
        source: MediaSource::new(
            "img-icon",
            "app_icon.png",
            MediaKind::Image,
            crate::icon_data::app_icon_data_uri(),
        )
        .with_subtitle("Embedded Brand Icon")
        .with_meta("3 KB · PNG"),
        disk_path: None,
    });

    let svg_diagram = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='640' height='360' viewBox='0 0 640 360'%3E%3Cdefs%3E%3ClinearGradient id='g' x1='0' y1='0' x2='1' y2='1'%3E%3Cstop offset='0%25' stop-color='%230f172a'/%3E%3Cstop offset='100%25' stop-color='%231e293b'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='640' height='360' rx='24' fill='url(%23g)'/%3E%3Ccircle cx='170' cy='180' r='88' fill='none' stroke='%2338bdf8' stroke-width='6'/%3E%3Ccircle cx='320' cy='180' r='88' fill='none' stroke='%23c97b63' stroke-width='6'/%3E%3Ccircle cx='470' cy='180' r='88' fill='none' stroke='%2334d399' stroke-width='6'/%3E%3Ctext x='320' y='318' fill='%23f8fafc' font-family='sans-serif' font-size='18' font-weight='bold' text-anchor='middle'%3EConnectWidgets Render Pipeline%3C/text%3E%3C/svg%3E";
    entries.push(ExplorerEntry {
        folder_id: "images",
        source: MediaSource::new("img-svg", "pipeline_diagram.svg", MediaKind::Image, svg_diagram)
            .with_subtitle("Vector Architecture Graphic")
            .with_meta("1 KB · SVG"),
        disk_path: None,
    });

    // 2. Videos (Auto-discovered local MP4/WebM)
    let mut sys_vids = Vec::new();
    let known_oobe = PathBuf::from(
        r"C:\Windows\SystemApps\Microsoft.Windows.CloudExperienceHost_cw5n1h2txyewy\media\oobe-intro.mp4",
    );
    if known_oobe.exists() {
        sys_vids.push(known_oobe);
    } else {
        find_files_with_ext(
            Path::new(r"C:\Windows\SystemApps"),
            &["mp4", "webm"],
            1,
            &mut sys_vids,
        );
    }
    find_files_with_ext(
        Path::new(r"C:\Users\Public\Videos"),
        &["mp4", "webm"],
        1,
        &mut sys_vids,
    );

    for p in sys_vids {
        let id = format!("disk-{seq}");
        seq += 1;
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("sample.mp4")
            .to_string();
        let sz = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        entries.push(ExplorerEntry {
            folder_id: "videos",
            source: MediaSource::new(&id, name, MediaKind::Video, format!("/cwmedia/{id}"))
                .with_subtitle("Local System Video Clip")
                .with_meta(format!("{} · MP4", format_file_len(sz))),
            disk_path: Some(p),
        });
    }

    // 3. Audio (System WAV chimes + Synthesized Arpeggio WAV)
    let mut sys_wavs = Vec::new();
    find_files_with_ext(Path::new(r"C:\Windows\Media"), &["wav", "mp3"], 2, &mut sys_wavs);
    for p in sys_wavs {
        let id = format!("disk-{seq}");
        seq += 1;
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("chime.wav")
            .to_string();
        let sz = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        entries.push(ExplorerEntry {
            folder_id: "audio",
            source: MediaSource::new(&id, name, MediaKind::Audio, format!("/cwmedia/{id}"))
                .with_subtitle("System Audio Sample")
                .with_meta(format!("{} · WAV", format_file_len(sz))),
            disk_path: Some(p),
        });
    }

    entries.push(ExplorerEntry {
        folder_id: "audio",
        source: MediaSource::new(
            "aud-synth",
            "studio_arpeggio.wav",
            MediaKind::Audio,
            synth_chime_wav_data_uri(),
        )
        .with_subtitle("22.05 kHz PCM Chime")
        .with_meta("104 KB · WAV"),
        disk_path: None,
    });

    // 4. Data & Text (.csv, .txt, .md, .toml)
    let csv_sample = "Component,Domain,FrameTimeMs,MemoryKB,Status\n\
                      NavigationView,navigation,0.42,128,Stable\n\
                      AnimatedBackdrop,layout,1.15,340,Optimized\n\
                      TreeView,data,0.28,64,Enhanced\n\
                      ListView,data,0.31,72,Enhanced\n\
                      VideoPlayer,data,0.54,196,New\n\
                      AudioPlayer,data,0.38,112,New";
    entries.push(ExplorerEntry {
        folder_id: "docs",
        source: MediaSource::new(
            "doc-csv",
            "telemetry_metrics.csv",
            MediaKind::Text {
                format: "csv".to_string(),
            },
            csv_sample,
        )
        .with_subtitle("Tabular Benchmark Dataset")
        .with_meta("342 B · CSV"),
        disk_path: None,
    });

    let json_sample = "{\n  \"engine\": \"ConnectWidgets\",\n  \"version\": \"0.74.0\",\n  \"surface\": { \"opacityPct\": 54, \"blurPx\": 26, \"density\": \"comfortable\" },\n  \"backdrop\": { \"style\": \"aurora\", \"mouseEffect\": \"spotlight\", \"pauseOnBlur\": true },\n  \"targets\": [\"windows\", \"macos\", \"linux\", \"web\", \"android\", \"ios\"]\n}";
    entries.push(ExplorerEntry {
        folder_id: "docs",
        source: MediaSource::new(
            "doc-json",
            "theme_config.json",
            MediaKind::Text {
                format: "json".to_string(),
            },
            json_sample,
        )
        .with_subtitle("Theme Configuration Tree")
        .with_meta("296 B · JSON"),
        disk_path: None,
    });

    let readme_txt = std::fs::read_to_string("README.md")
        .unwrap_or_else(|_| "# ConnectWidgets\nCross-platform Dioxus 0.6 UI library.".to_string());
    entries.push(ExplorerEntry {
        folder_id: "docs",
        source: MediaSource::new(
            "doc-readme",
            "README.md",
            MediaKind::Text {
                format: "md".to_string(),
            },
            readme_txt.clone(),
        )
        .with_subtitle("Workspace Documentation")
        .with_meta(format!("{} · MD", format_file_len(readme_txt.len() as u64))),
        disk_path: None,
    });

    let cargo_txt = std::fs::read_to_string("Cargo.toml")
        .unwrap_or_else(|_| "[workspace]\nmembers = [\"crates/connect-widgets\"]".to_string());
    entries.push(ExplorerEntry {
        folder_id: "docs",
        source: MediaSource::new(
            "doc-toml",
            "Cargo.toml",
            MediaKind::Text {
                format: "toml".to_string(),
            },
            cargo_txt.clone(),
        )
        .with_subtitle("Workspace Manifest")
        .with_meta(format!("{} · TOML", format_file_len(cargo_txt.len() as u64))),
        disk_path: None,
    });

    let notes_txt = "ConnectWidgets Studio Log\n\
                     =========================\n\
                     [OK] Backdrop GPU pacing active (capped DPR 1.5x)\n\
                     [OK] TreeView & ListView explorer controls initialized\n\
                     [OK] MediaPreviewer ready for Image, CSV/TXT, Video, and Audio";
    entries.push(ExplorerEntry {
        folder_id: "docs",
        source: MediaSource::new(
            "doc-txt",
            "session_notes.txt",
            MediaKind::Text {
                format: "txt".to_string(),
            },
            notes_txt,
        )
        .with_subtitle("Plain Text Diagnostic Log")
        .with_meta("238 B · TXT"),
        disk_path: None,
    });

    entries
}

#[cfg(feature = "desktop")]
fn mime_for_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        Some("wav") => "audio/wav",
        Some("mp3") => "audio/mpeg",
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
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
                let end = e_part
                    .parse::<u64>()
                    .unwrap_or(total_len - 1)
                    .min(total_len - 1)
                    .max(start);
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

        let mut all = Vec::new();
        let _ = file.read_to_end(&mut all);
        if let Ok(resp) = Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", mime)
            .header("Accept-Ranges", "bytes")
            .header("Content-Length", all.len().to_string())
            .body(all)
        {
            responder.respond(resp);
        }
    });
}

#[cfg(not(feature = "desktop"))]
pub fn use_sample_media_server(_entries: Signal<Vec<ExplorerEntry>>) {}
