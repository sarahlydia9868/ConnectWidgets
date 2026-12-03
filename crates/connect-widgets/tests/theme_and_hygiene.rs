use std::fs;
use std::path::{Path, PathBuf};

use connect_widgets::{
    compute_accent_palette, detect_system_accent_hex, embedded_stylesheet, is_light_hex,
    normalize_hex, parse_android_hex_token, parse_android_overlay_accent_hex,
    parse_css_color_to_hex, BackdropPanel, BackdropSettings, BackdropStyle, ColorSwatchPicker,
    ConnectThemeProvider, Icon, IconName, MouseEffect, PersistedThemeConfig, PersistedWindowState,
    SurfaceSettings, ThemeMode, ThemePreference, UiDensity, ViewTransition, ACCENT_PRESETS,
    DEFAULT_ACCENT_HEX,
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

    // Android Material You / Monet overlay JSON & ARGB hex parsing
    let monet_json = r#"{"android.theme.customization.color_source":"preset","android.theme.customization.theme_style":"TONAL_SPOT","android.theme.customization.system_palette":"746BC1"}"#;
    assert_eq!(
        parse_android_overlay_accent_hex(monet_json).as_deref(),
        Some("#746bc1")
    );
    let monet_argb = r#"{"android.theme.customization.accent_color":"FF38BDF8","android.theme.customization.system_palette":"746BC1"}"#;
    assert_eq!(
        parse_android_overlay_accent_hex(monet_argb).as_deref(),
        Some("#38bdf8")
    );
    assert_eq!(parse_android_hex_token("0038BDF8"), None);
    assert_eq!(parse_android_overlay_accent_hex("null"), None);

    // Chromium / Android System WebView computed AccentColor parsing
    assert_eq!(
        parse_css_color_to_hex("rgb(0, 120, 212)").as_deref(),
        Some("#0078d4")
    );
    assert_eq!(
        parse_css_color_to_hex("rgba(56, 189, 248, 0.9)").as_deref(),
        Some("#38bdf8")
    );
    assert_eq!(parse_css_color_to_hex("#38f").as_deref(), Some("#3388ff"));
    assert_eq!(parse_css_color_to_hex("rgba(0, 0, 0, 0)"), None);
    assert_eq!(parse_css_color_to_hex("auto"), None);

    if let Some(sys_hex) = detect_system_accent_hex() {
        assert_eq!(sys_hex.len(), 7);
        assert!(sys_hex.starts_with('#'));
    }
}

#[component]
fn AutoAccentProbe() -> Element {
    rsx! {
        ConnectThemeProvider {
            default_mode: ThemeMode::Dark,
            default_auto_accent: true,
            ColorSwatchPicker {
                label: "Accent Color Palette".to_string(),
                value: "#3b82f6".to_string(),
                auto_accent: Some(true),
                system_accent_hex: Some("#0078d4".to_string()),
                on_toggle_auto_accent: Some(EventHandler::new(move |_| {})),
                on_change: move |_| {},
            }
        }
    }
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
            BackdropPanel {}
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
    assert!(html.contains("Animated Background"));
    assert!(html.contains("Background Style"));
    assert!(html.contains("Mouse Hover"));
    assert!(html.contains("Intensity"));
    assert!(html.contains("Speed"));
    assert!(BackdropStyle::ALL.iter().any(|p| p.label() == "Stars"));
    assert!(BackdropStyle::ALL.iter().any(|p| p.label() == "Snow"));
    assert!(!BackdropStyle::ALL.iter().any(|p| p.label() == "Waves"));
    assert!(BackdropStyle::ALL.iter().any(|p| p.label() == "Embers"));
    assert!(BackdropStyle::ALL.iter().any(|p| p.label() == "Prism"));
    assert!(MouseEffect::ALL.iter().any(|fx| fx.label() == "Swarm"));
    assert!(MouseEffect::ALL.iter().any(|fx| fx.label() == "Bloom"));
    assert!(html.contains(".cw-panel"));

    let css = embedded_stylesheet();
    assert!(css.contains(".cw-btn:focus-visible"));
    assert!(css.contains("[data-cw-reduced-motion=\"true\"]"));
    assert!(css.contains("--cw-cursor-grab:"));
    assert!(css.contains("--cw-cursor-grabbing:"));
    assert!(!css.contains("cursor: grab;"));
    assert!(!css.contains("cursor: grabbing;"));
    assert!(css.contains("backdrop-filter: blur(min(var(--cw-surface-blur), 16px))"));
    assert!(css.contains("backdrop-filter: blur(min(var(--cw-surface-blur), 14px))"));

    let mut auto_vdom = VirtualDom::new(AutoAccentProbe);
    auto_vdom.rebuild_in_place();
    let auto_html = dioxus_ssr::render(&auto_vdom);
    assert!(auto_html.contains("data-cw-auto-accent=\"true\""));
    assert!(auto_html.contains("Auto (System)"));
    assert!(auto_html.contains("aria-pressed=\"true\""));

    let cfg = PersistedThemeConfig {
        mode_preference: ThemePreference::Light,
        auto_accent: false,
        accent_hex: "#10b981".to_string(),
        reduced_motion: true,
        surface: SurfaceSettings {
            opacity_pct: 68.0,
            blur_px: 18.0,
            radius_scale: 1.1,
            density: UiDensity::Compact,
            transition: ViewTransition::Float,
        },
        backdrop: BackdropSettings {
            ambient_enabled: false,
            style: BackdropStyle::Aurora,
            mouse_effect: MouseEffect::Trail,
            intensity_pct: 80.0,
            speed_pct: 120.0,
            mouse_reactive: false,
            pause_on_blur: false,
        },
    };
    let roundtrip = PersistedThemeConfig::from_kv_str(&cfg.to_kv_string()).expect("theme config");
    assert_eq!(roundtrip.mode_preference, ThemePreference::Light);
    assert!(!roundtrip.auto_accent);
    assert_eq!(roundtrip.accent_hex, "#10b981");
    assert!(roundtrip.reduced_motion);
    assert_eq!(roundtrip.surface.density, UiDensity::Compact);
    assert_eq!(roundtrip.surface.transition, ViewTransition::Float);
    assert!(!roundtrip.backdrop.ambient_enabled);
    assert_eq!(roundtrip.backdrop.style, BackdropStyle::Aurora);
    assert_eq!(roundtrip.backdrop.mouse_effect, MouseEffect::Trail);
    assert_eq!(roundtrip.backdrop.intensity_pct, 80.0);
    assert!(!roundtrip.backdrop.mouse_reactive);
    assert!(!roundtrip.backdrop.pause_on_blur);

    let win = PersistedWindowState {
        width: 1440.0,
        height: 900.0,
        x: Some(80),
        y: Some(60),
        maximized: true,
    };
    let win_rt = PersistedWindowState::from_kv_str(&win.to_kv_string()).expect("window state");
    assert_eq!(win_rt, win);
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
