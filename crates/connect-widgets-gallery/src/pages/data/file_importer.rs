use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use connect_widgets::{
    detect_media_kind, BadgeSeverity, BreadcrumbEntry, IconName, ListItem, MediaKind, MediaSource,
    PropertyEntry, TreeNode,
};
use dioxus::html::FileEngine;

use super::media_samples::ExplorerEntry;

static NEXT_IMPORT_ID: AtomicUsize = AtomicUsize::new(1);

pub const HEX_WINDOW_BYTES: usize = 1024;
pub const TEXT_WINDOW_BYTES: usize = 64 * 1024;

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

pub fn format_bytes(len: u64) -> String {
    if len < 1024 {
        format!("{len} B")
    } else if len < 1024 * 1024 {
        format!("{:.1} KB", len as f64 / 1024.0)
    } else if len < 1024 * 1024 * 1024 {
        format!("{:.2} MB", len as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", len as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

pub fn read_slice_at(path: &Path, offset: u64, max_bytes: usize) -> Option<(Vec<u8>, u64)> {
    let mut file = std::fs::File::open(path).ok()?;
    let total = file.metadata().ok()?.len();
    let safe_off = if total > 0 {
        offset.min(total.saturating_sub(1))
    } else {
        0
    };
    if safe_off > 0 {
        file.seek(SeekFrom::Start(safe_off)).ok()?;
    }
    let mut buf = Vec::with_capacity(max_bytes.min(total as usize));
    (&mut file)
        .take(max_bytes as u64)
        .read_to_end(&mut buf)
        .ok()?;
    Some((buf, total))
}

fn looks_binary(sample: &[u8]) -> bool {
    if sample.is_empty() {
        return false;
    }
    let check = &sample[..sample.len().min(1024)];
    if check.contains(&0) {
        return true;
    }
    std::str::from_utf8(check).is_err()
        && check.iter().filter(|&&b| b < 0x09 || (b > 0x0D && b < 0x20)).count() * 8 > check.len()
}

/// Zero-copy path opener: never copies files, reads at most a 4 KB / 64 KB window!
pub fn open_path_zero_copy(path: &Path, folder_id: &'static str, subtitle: &str) -> Option<ExplorerEntry> {
    if !path.is_file() {
        return None;
    }
    let n = NEXT_IMPORT_ID.fetch_add(1, Ordering::Relaxed);
    let id = format!("path-{n}");
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("file.bin")
        .to_string();
    let mut kind = detect_media_kind(&name);
    let (head_hex, total) = read_slice_at(path, 0, HEX_WINDOW_BYTES)?;

    // Auto-fallback to HxD Binary HexViewer if text file contains binary bytes!
    if matches!(kind, MediaKind::Text { .. }) && looks_binary(&head_hex) {
        kind = MediaKind::Binary;
    }

    let badge = kind.badge_label();
    let meta = format!("{} · {badge}", format_bytes(total));

    let source = match &kind {
        MediaKind::Text { .. } => {
            let (txt_bytes, _) = read_slice_at(path, 0, TEXT_WINDOW_BYTES)?;
            let txt = String::from_utf8_lossy(&txt_bytes).into_owned();
            MediaSource::new(&id, name, kind, txt)
                .with_subtitle(subtitle)
                .with_meta(meta)
                .with_hex_window(head_hex, 0, total)
        }
        MediaKind::Binary => MediaSource::new(&id, name, kind, String::new())
            .with_subtitle(subtitle)
            .with_meta(meta)
            .with_hex_window(head_hex, 0, total),
        _ => MediaSource::new(&id, name, kind, format!("/cwmedia/{id}"))
            .with_subtitle(subtitle)
            .with_meta(meta)
            .with_hex_window(head_hex, 0, total),
    };

    Some(ExplorerEntry {
        folder_id,
        source,
        disk_path: Some(path.to_path_buf()),
        mem_blob: None,
    })
}

/// Seeks a disk- or memory-backed ExplorerEntry to a new 64-bit byte offset in < 1ms.
pub fn seek_entry_window(entry: &mut ExplorerEntry, new_offset: u64) {
    if let Some(ref blob) = entry.mem_blob {
        let total = blob.len() as u64;
        let s = (new_offset as usize).min(blob.len().saturating_sub(1));
        if matches!(entry.source.kind, MediaKind::Text { .. }) && !blob.is_empty() {
            let e = (s + TEXT_WINDOW_BYTES).min(blob.len());
            entry.source.src = String::from_utf8_lossy(&blob[s..e]).into_owned();
        }
        let he = (s + HEX_WINDOW_BYTES).min(blob.len());
        entry.source.raw_bytes = Some(blob[s..he].to_vec());
        entry.source.base_offset = new_offset;
        entry.source.total_bytes = Some(total);
        return;
    }
    let Some(ref path) = entry.disk_path else {
        return;
    };
    if let MediaKind::Text { .. } = &entry.source.kind {
        if let Some((txt_bytes, total)) = read_slice_at(path, new_offset, TEXT_WINDOW_BYTES) {
            entry.source.src = String::from_utf8_lossy(&txt_bytes).into_owned();
            entry.source.base_offset = new_offset;
            entry.source.total_bytes = Some(total);
        }
    }
    if let Some((hex_bytes, total)) = read_slice_at(path, new_offset, HEX_WINDOW_BYTES) {
        entry.source.raw_bytes = Some(hex_bytes);
        entry.source.base_offset = new_offset;
        entry.source.total_bytes = Some(total);
    }
}

/// Scans a disk- or memory-backed file in 256 KB streaming chunks to find `needle`.
pub fn search_entry_pattern_on_disk(
    entry: &mut ExplorerEntry,
    needle: &[u8],
    start_offset: u64,
) -> Option<u64> {
    if needle.is_empty() || needle.len() > 4096 {
        return None;
    }
    if let Some(blob) = entry.mem_blob.clone() {
        let hit = connect_widgets::find_pattern_in_slice(&blob, needle, start_offset as usize)?;
        seek_entry_window(entry, ((hit as u64) / 16) * 16);
        return Some(hit as u64);
    }
    let path = entry.disk_path.clone()?;
    let mut file = std::fs::File::open(&path).ok()?;
    let total = file.metadata().ok()?.len();
    if total < needle.len() as u64 {
        return None;
    }

    const CHUNK: usize = 256 * 1024;
    const MAX_SCAN: u64 = 128 * 1024 * 1024;

    for pass_start in [start_offset.min(total), 0] {
        let pass_limit = if pass_start == 0 && start_offset > 0 {
            (start_offset + needle.len() as u64 - 1).min(total).min(MAX_SCAN)
        } else {
            total.min(pass_start.saturating_add(MAX_SCAN))
        };
        if pass_start >= pass_limit {
            continue;
        }
        if file.seek(SeekFrom::Start(pass_start)).is_err() {
            continue;
        }
        let mut cursor = pass_start;
        let mut carry: Vec<u8> = Vec::new();
        let mut buf = vec![0_u8; CHUNK];
        while cursor < pass_limit {
            let to_read = ((pass_limit - cursor) as usize).min(CHUNK);
            let Ok(n) = file.read(&mut buf[..to_read]) else {
                break;
            };
            if n == 0 {
                break;
            }
            let carry_len = carry.len();
            let mut combined = Vec::with_capacity(carry_len + n);
            combined.extend_from_slice(&carry);
            combined.extend_from_slice(&buf[..n]);
            if let Some(pos) = combined.windows(needle.len()).position(|w| w == needle) {
                let hit_off = cursor - (carry_len as u64) + (pos as u64);
                let aligned = (hit_off / 16) * 16;
                seek_entry_window(entry, aligned);
                return Some(hit_off);
            }
            let keep = needle.len().saturating_sub(1).min(combined.len());
            carry.clear();
            carry.extend_from_slice(&combined[combined.len() - keep..]);
            cursor += n as u64;
        }
        if pass_start == 0 {
            break;
        }
    }
    None
}

/// Lazily scans only immediate subdirectories (up to 64) and immediate files (up to 160, zero-copy).
pub fn scan_directory_shallow(dir: &Path) -> (Vec<(String, PathBuf)>, Vec<ExplorerEntry>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return (Vec::new(), Vec::new());
    };
    let mut subdirs: Vec<(String, PathBuf)> = Vec::new();
    let mut file_paths: Vec<PathBuf> = Vec::new();
    for item in rd.flatten() {
        let p = item.path();
        if p.is_dir() {
            if subdirs.len() < 64 {
                let name = p
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("folder")
                    .to_string();
                subdirs.push((name, p));
            }
        } else if p.is_file() && file_paths.len() < 160 {
            file_paths.push(p);
        }
    }
    subdirs.sort_by(|a, b| a.0.to_ascii_lowercase().cmp(&b.0.to_ascii_lowercase()));
    file_paths.sort();
    let dir_lbl = dir.display().to_string();
    let files = file_paths
        .into_iter()
        .filter_map(|p| open_path_zero_copy(&p, "direct", &dir_lbl))
        .collect();
    (subdirs, files)
}

pub fn build_path_breadcrumbs(dir: &Path) -> Vec<BreadcrumbEntry> {
    let mut chain: Vec<&Path> = dir.ancestors().filter(|a| !a.as_os_str().is_empty()).collect();
    chain.reverse();
    chain
        .into_iter()
        .map(|anc| {
            let full = anc.display().to_string();
            let label = anc
                .file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| full.clone());
            BreadcrumbEntry::new(full, label, true)
        })
        .collect()
}

pub fn build_explorer_tree(
    entries: &[ExplorerEntry],
    cur_dir: Option<&Path>,
    subdirs: &[(String, PathBuf)],
) -> Vec<TreeNode> {
    let groups = [
        ("direct", "Direct Path", IconName::Folder),
        ("images", "Images", IconName::Palette),
        ("videos", "Videos", IconName::Film),
        ("audio", "Audio", IconName::Volume),
        ("docs", "Data & Docs", IconName::FileCode),
        ("binary", "Binary & HxD", IconName::Terminal),
    ];

    let mut folder_nodes = Vec::new();
    for (fid, label, icon) in groups {
        let mut children: Vec<TreeNode> = Vec::new();
        if fid == "direct" {
            if let Some(d) = cur_dir {
                if let Some(parent) = d.parent().filter(|p| !p.as_os_str().is_empty() && *p != d) {
                    children.push(
                        TreeNode::new(format!("dir:{}", parent.display()), ".. (Up)")
                            .with_icon(IconName::ChevronUp),
                    );
                }
            }
            for (sname, spath) in subdirs {
                children.push(
                    TreeNode::new(format!("dir:{}", spath.display()), sname)
                        .with_icon(IconName::Folder)
                        .with_meta("DIR"),
                );
            }
        }
        for e in entries.iter().filter(|e| e.folder_id == fid) {
            let mut n =
                TreeNode::new(&e.source.id, &e.source.name).with_icon(e.source.kind.icon());
            if let Some(m) = &e.source.meta {
                let size_only = m.split(" · ").next().unwrap_or(m);
                n = n.with_meta(size_only);
            }
            children.push(n);
        }
        if !children.is_empty() {
            let count = children.len().to_string();
            folder_nodes.push(
                TreeNode::new(format!("folder:{fid}"), label)
                    .with_icon(icon)
                    .with_badge(count)
                    .with_children(children),
            );
        }
    }

    vec![TreeNode::new("folder:all", "Workspace Media")
        .with_icon(IconName::FolderTree)
        .with_badge(entries.len().to_string())
        .with_children(folder_nodes)]
}

pub fn build_entry_properties(
    pid: &str,
    snapshot: &[ExplorerEntry],
    badge_for: fn(&MediaKind) -> BadgeSeverity,
) -> Option<(String, Vec<PropertyEntry>)> {
    if let Some(dpath) = pid.strip_prefix("dir:") {
        return Some((
            "Directory Properties".to_string(),
            vec![
                PropertyEntry::new("path", "Directory Path", dpath).mono().copyable(),
                PropertyEntry::new("mode", "Traversal", "Lazy On-Demand / Zero-Copy"),
            ],
        ));
    }
    if let Some(fid) = pid.strip_prefix("folder:") {
        let count = snapshot
            .iter()
            .filter(|e| fid == "all" || e.folder_id == fid)
            .count();
        return Some((
            "Folder Properties".to_string(),
            vec![
                PropertyEntry::new("id", "Folder ID", fid).mono().copyable(),
                PropertyEntry::new("items", "Items Count", format!("{count} items")),
                PropertyEntry::new("mode", "Access", "Direct Path / Zero-Copy"),
            ],
        ));
    }
    let ent = snapshot.iter().find(|e| e.source.id == pid)?;
    let exact_bytes = ent
        .disk_path
        .as_ref()
        .and_then(|p| std::fs::metadata(p).ok().map(|m| (m.len(), m.permissions().readonly())));
    let mut list = vec![
        PropertyEntry::new("name", "Name", &ent.source.name).mono().copyable(),
        PropertyEntry::new("folder", "Category", ent.folder_id),
        PropertyEntry::new("type", "Format", ent.source.kind.badge_label())
            .with_badge(badge_for(&ent.source.kind)),
        PropertyEntry::new(
            "meta",
            "Summary",
            ent.source.meta.clone().unwrap_or_else(|| "—".to_string()),
        ),
    ];
    if let Some((bytes, ro)) = exact_bytes {
        list.push(PropertyEntry::new("bytes", "Exact Size", format!("{bytes} bytes")).mono());
        list.push(PropertyEntry::new(
            "perm",
            "Permissions",
            if ro { "Read-only" } else { "Read / Write" },
        ));
    }
    list.push(
        PropertyEntry::new(
            "path",
            "Path",
            ent.disk_path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "In-memory Sample".to_string()),
        )
        .mono()
        .copyable(),
    );
    Some(("File Properties".to_string(), list))
}

pub fn build_folder_list_items(
    snapshot: &[ExplorerEntry],
    cur_folder: &str,
    cur_dir: Option<&Path>,
    subdirs: &[(String, PathBuf)],
    badge_for: fn(&MediaKind) -> BadgeSeverity,
) -> Vec<ListItem> {
    let mut items: Vec<ListItem> = Vec::new();
    if cur_folder == "direct" {
        if let Some(d) = cur_dir {
            if let Some(parent) = d.parent().filter(|p| !p.as_os_str().is_empty() && *p != d) {
                items.push(
                    ListItem::new(format!("dir:{}", parent.display()), "..")
                        .with_subtitle("Parent folder")
                        .with_icon(IconName::ChevronUp)
                        .with_badge("UP", BadgeSeverity::Neutral),
                );
            }
        }
        for (sname, spath) in subdirs {
            items.push(
                ListItem::new(format!("dir:{}", spath.display()), sname)
                    .with_subtitle(spath.display().to_string())
                    .with_icon(IconName::Folder)
                    .with_badge("DIR", BadgeSeverity::Accent),
            );
        }
    }
    items.extend(
        snapshot
            .iter()
            .filter(|e| cur_folder == "all" || e.folder_id == cur_folder)
            .map(|e| {
                let size_only = e
                    .source
                    .meta
                    .as_deref()
                    .and_then(|m| m.split(" · ").next())
                    .unwrap_or("")
                    .to_string();
                let mut item = ListItem::new(&e.source.id, &e.source.name)
                    .with_icon(e.source.kind.icon())
                    .with_badge(e.source.kind.badge_label(), badge_for(&e.source.kind));
                if let Some(sub) = &e.source.subtitle {
                    item = item.with_subtitle(sub);
                }
                if !size_only.is_empty() {
                    item = item.with_meta(size_only);
                }
                item
            }),
    );
    items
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
        (MediaKind::Video, "mkv") => "video/x-matroska",
        (MediaKind::Video, _) => "video/mp4",
        (MediaKind::Audio, "mp3") => "audio/mpeg",
        (MediaKind::Audio, "ogg") => "audio/ogg",
        (MediaKind::Audio, _) => "audio/wav",
        _ => "application/octet-stream",
    }
}

pub async fn import_files_from_engine(engine: Arc<dyn FileEngine>) -> Vec<ExplorerEntry> {
    let mut opened = Vec::new();
    for raw in engine.files() {
        let p = Path::new(&raw);
        if p.exists() {
            if let Some(ent) = open_path_zero_copy(p, "direct", &p.display().to_string()) {
                opened.push(ent);
            }
            continue;
        }

        let n = NEXT_IMPORT_ID.fetch_add(1, Ordering::Relaxed);
        let id = format!("web-{n}");
        let name = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(raw.as_str())
            .to_string();
        let Some(bytes) = engine.read_file(&raw).await else {
            continue;
        };
        let total = bytes.len() as u64;
        let head_hex = bytes[..bytes.len().min(HEX_WINDOW_BYTES)].to_vec();
        let mut kind = detect_media_kind(&name);
        if matches!(kind, MediaKind::Text { .. }) && looks_binary(&head_hex) {
            kind = MediaKind::Binary;
        }
        let meta = format!("{} · {}", format_bytes(total), kind.badge_label());
        let shared_blob = Arc::new(bytes);

        let source = match &kind {
            MediaKind::Text { .. } => {
                let txt_end = shared_blob.len().min(TEXT_WINDOW_BYTES);
                let txt = String::from_utf8_lossy(&shared_blob[..txt_end]).into_owned();
                MediaSource::new(&id, name, kind, txt)
                    .with_subtitle("Selected File")
                    .with_meta(meta)
                    .with_hex_window(head_hex, 0, total)
            }
            MediaKind::Binary => MediaSource::new(&id, name, kind, String::new())
                .with_subtitle("Selected Binary")
                .with_meta(meta)
                .with_hex_window(head_hex, 0, total),
            _ if cfg!(any(feature = "desktop", feature = "mobile")) => {
                MediaSource::new(&id, name, kind, format!("/cwmedia/{id}"))
                    .with_subtitle("Selected Media")
                    .with_meta(meta)
                    .with_hex_window(head_hex, 0, total)
            }
            _ => {
                let mime = web_mime_for_name(&name, &kind);
                let cap = shared_blob.len().min(16 * 1024 * 1024);
                let uri = format!("data:{mime};base64,{}", to_base64(&shared_blob[..cap]));
                MediaSource::new(&id, name, kind, uri)
                    .with_subtitle("Selected Media")
                    .with_meta(meta)
                    .with_hex_window(head_hex, 0, total)
            }
        };
        opened.push(ExplorerEntry {
            folder_id: "direct",
            source,
            disk_path: None,
            mem_blob: Some(shared_blob),
        });
    }
    opened
}
