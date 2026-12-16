use std::any::Any;
use std::future::Future;
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
use std::path::Path;
use std::path::PathBuf;
use std::pin::Pin;

use dioxus::html::FileEngine;

/// Parses an HTML `accept` attribute (e.g. `".png,.jpg"`, `"image/*"`, `"*/*"`) into clean
/// lowercase extensions without leading dots. Returns an empty `Vec` for wildcards like `"*/*"`,
/// preventing Win32 `IFileDialog::SetFileTypes` `E_INVALIDARG` errors on empty filter specs.
pub fn parse_accept_extensions(accept: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in accept.split(',') {
        let tok = raw.trim().to_ascii_lowercase();
        if tok.is_empty() || tok == "*/*" || tok == "*" {
            continue;
        }
        if let Some(ext) = tok.strip_prefix("*.") {
            if !ext.is_empty() && ext != "*" && !out.iter().any(|e| e == ext) {
                out.push(ext.to_string());
            }
        } else if let Some(ext) = tok.strip_prefix('.') {
            if !ext.is_empty() && ext != "*" && !out.iter().any(|e| e == ext) {
                out.push(ext.to_string());
            }
        } else {
            let mapped: &[&str] = match tok.as_str() {
                "image/*" => &["png", "jpg", "jpeg", "gif", "webp", "bmp"],
                "audio/*" => &["wav", "mp3", "ogg", "flac", "wem"],
                "video/*" => &["mp4", "webm", "mkv"],
                "application/json" => &["json"],
                _ => &[],
            };
            for &m in mapped {
                if !out.iter().any(|e| e == m) {
                    out.push(m.to_string());
                }
            }
        }
    }
    out
}

/// Safe native `FileEngine` backed by `std::fs` for desktop `AsyncFileDialog` selections.
#[derive(Debug, Clone)]
pub struct NativePathsFileEngine {
    paths: Vec<PathBuf>,
}

impl NativePathsFileEngine {
    pub fn new(paths: Vec<PathBuf>) -> Self {
        Self { paths }
    }
}

impl FileEngine for NativePathsFileEngine {
    fn files(&self) -> Vec<String> {
        self.paths
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    }

    fn file_size<'life0, 'life1, 'async_trait>(
        &'life0 self,
        file: &'life1 str,
    ) -> Pin<Box<dyn Future<Output = Option<u64>> + 'async_trait>>
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async move { std::fs::metadata(file).ok().map(|m| m.len()) })
    }

    fn read_file<'life0, 'life1, 'async_trait>(
        &'life0 self,
        file: &'life1 str,
    ) -> Pin<Box<dyn Future<Output = Option<Vec<u8>>> + 'async_trait>>
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async move { std::fs::read(file).ok() })
    }

    fn read_file_to_string<'life0, 'life1, 'async_trait>(
        &'life0 self,
        file: &'life1 str,
    ) -> Pin<Box<dyn Future<Output = Option<String>> + 'async_trait>>
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async move { std::fs::read_to_string(file).ok() })
    }

    fn get_native_file<'life0, 'life1, 'async_trait>(
        &'life0 self,
        file: &'life1 str,
    ) -> Pin<Box<dyn Future<Output = Option<Box<dyn Any>>> + 'async_trait>>
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async move {
            let opened = std::fs::File::open(file).ok()?;
            Some(Box::new(opened) as Box<dyn Any>)
        })
    }
}

/// Opens a non-blocking native folder picker on a dedicated background STA thread (`rfd::AsyncFileDialog`),
/// avoiding WebView2 / `tao` synchronous nested modal message-loop crashes on Windows.
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
pub async fn pick_folder_async(
    title: Option<&str>,
    start_dir: Option<&Path>,
) -> Option<PathBuf> {
    let mut dlg = rfd::AsyncFileDialog::new();
    if let Some(t) = title {
        dlg = dlg.set_title(t);
    }
    if let Some(dir) = start_dir.filter(|p| p.is_dir()) {
        dlg = dlg.set_directory(dir);
    }
    dlg.pick_folder().await.map(|h| h.path().to_path_buf())
}

/// Opens a non-blocking native file picker on a dedicated background STA thread (`rfd::AsyncFileDialog`),
/// avoiding WebView2 / `tao` synchronous nested modal message-loop crashes on Windows.
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
pub async fn pick_file_async(
    title: Option<&str>,
    filter_name: &str,
    extensions: &[&str],
    start_dir: Option<&Path>,
) -> Option<PathBuf> {
    let mut dlg = rfd::AsyncFileDialog::new();
    if let Some(t) = title {
        dlg = dlg.set_title(t);
    }
    let clean_exts: Vec<&str> = extensions
        .iter()
        .copied()
        .map(str::trim)
        .map(|e| e.trim_start_matches('.'))
        .filter(|e| !e.is_empty() && *e != "*")
        .collect();
    if !clean_exts.is_empty() {
        let lbl = if filter_name.trim().is_empty() {
            "Files"
        } else {
            filter_name
        };
        dlg = dlg.add_filter(lbl, &clean_exts);
    }
    if let Some(dir) = start_dir.filter(|p| p.is_dir()) {
        dlg = dlg.set_directory(dir);
    }
    dlg.pick_file().await.map(|h| h.path().to_path_buf())
}

/// Opens a non-blocking native multi-file or multi-folder picker for `FileDropzone` on desktop.
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
pub async fn pick_dropzone_paths_async(
    accept: &str,
    multiple: bool,
    directory: bool,
) -> Vec<PathBuf> {
    let mut dlg = rfd::AsyncFileDialog::new();
    if directory {
        if multiple {
            dlg.pick_folders()
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|h| h.path().to_path_buf())
                .collect()
        } else {
            dlg.pick_folder()
                .await
                .into_iter()
                .map(|h| h.path().to_path_buf())
                .collect()
        }
    } else {
        let exts = parse_accept_extensions(accept);
        if !exts.is_empty() {
            dlg = dlg.add_filter("Supported Files", &exts);
        }
        if multiple {
            dlg.pick_files()
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|h| h.path().to_path_buf())
                .collect()
        } else {
            dlg.pick_file()
                .await
                .into_iter()
                .map(|h| h.path().to_path_buf())
                .collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_accept_strings_without_empty_wildcard_filters() {
        assert!(parse_accept_extensions("*/*").is_empty());
        assert!(parse_accept_extensions(" * , */* ").is_empty());
        assert_eq!(
            parse_accept_extensions(".obb, *.rsb, .OBB"),
            vec!["obb".to_string(), "rsb".to_string()]
        );
        assert!(parse_accept_extensions("image/*").contains(&"png".to_string()));
    }
}
