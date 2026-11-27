use std::fs;
use std::path::{Path, PathBuf};

use connect_widgets::{
    compute_accent_palette, embedded_stylesheet, is_light_hex, normalize_hex,
    ConnectThemeProvider, Icon, IconName, ThemeMode, ACCENT_PRESETS, DEFAULT_ACCENT_HEX,
};
use dioxus::prelude::*;

fn collect_source_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if matches!(name, ".git" | "target" | "debug" | "Cargo.lock") {
                continue;
            }
        }
        if path.is_dir() {
            collect_source_files(&path, out);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if matches!(ext, "rs" | "css" | "toml" | "md") {
                out.push(path);
            }
        }
    }
}

#[test]
fn normalizes_hex_and_synthesizes_palette() {
    assert_eq!(normalize_hex("3B82F6"), "#3b82f6");
    assert_eq!(normalize_hex(" #10B981 "), "#10b981");
    assert_eq!(normalize_hex("invalid"), DEFAULT_ACCENT_HEX);

    assert!(is_light_hex("#ffffff"));
    assert!(!is_light_hex("#090a10"));
    assert_eq!(ACCENT_PRESETS.len(), 15);

    let pal = compute_accent_palette("#0ea5e9");
    assert_eq!(pal.primary, "#0ea5e9");
    assert_eq!(pal.rgb, "14, 165, 233");
    assert!(pal.to_inline_css_vars().contains("--cw-accent-primary:#0ea5e9;"));
}

#[component]
fn ProbeApp() -> Element {
    rsx! {
        ConnectThemeProvider {
            default_mode: ThemeMode::Light,
            default_accent_hex: "#6366f1".to_string(),
            reduced_motion: true,
            div {
                class: "cw-panel",
                Icon { name: IconName::Sparkles, size: 18 }
                span { "Theme Ready" }
            }
        }
    }
}

#[test]
fn renders_theme_provider_and_embedded_css() {
    let mut vdom = VirtualDom::new(ProbeApp);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("data-cw-mode=\"light\""));
    assert!(html.contains("data-cw-reduced-motion=\"true\""));
    assert!(html.contains("--cw-accent-primary:#6366f1;"));
    assert!(html.contains("Theme Ready"));
    assert!(html.contains(".cw-panel"));

    let css = embedded_stylesheet();
    assert!(css.contains(".cw-btn:focus-visible"));
    assert!(css.contains("[data-cw-reduced-motion=\"true\"]"));
}

#[test]
fn enforces_modular_file_line_cap() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("workspace root");

    let mut files = Vec::new();
    collect_source_files(workspace_root, &mut files);
    assert!(!files.is_empty());

    for file in files {
        let content = fs::read_to_string(&file).expect("utf8 source file");
        let count = content.lines().count();
        assert!(
            count <= 560,
            "File {} has {} lines, exceeding 560-line modular cap",
            file.display(),
            count
        );
    }
}
