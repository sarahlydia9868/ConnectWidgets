---
name: connect-widgets
description: Guides building cross-platform Dioxus 0.6 applications with the ConnectWidgets Rust UI library. Activate this skill when adding, configuring, styling, or composing ConnectWidgets components across Desktop, Web (WASM), Android, or iOS.
---

# ConnectWidgets Usage Guide

`connect-widgets` is a 100% safe Rust (`#![forbid(unsafe_code)]`) UI and studio component library for Dioxus `0.6` with an embedded zero-Node stylesheet, adaptive dark/light theming, OS accent synchronization, desktop windowing, data grids, and 2D studio controls.

## 1. Cargo Setup & Target Features

Select your platform target and optional domain modules in `Cargo.toml`:

```toml
[dependencies]
dioxus = "0.6"
# Full component suite (default enables "full" = ["data", "code", "studio"])
connect-widgets = { path = "../ConnectWidgets-Rust/crates/connect-widgets", features = ["desktop"] }

# Or lean core build (theme, inputs, datetime, windows, overlays, navigation, layout, feedback only):
# connect-widgets = { path = "../ConnectWidgets-Rust/crates/connect-widgets", default-features = false, features = ["web"] }
```

- **Target features**: `desktop` (`dioxus/desktop` + Windows WinRT accent), `web` (`dioxus/web` WASM + `localStorage`), `mobile` (`dioxus/mobile` Android/iOS).
- **Domain features**: `full` (default: enables `data`, `code`, `studio`), or opt into individual modules (`data`, `code`, `studio`).

## 2. Root Application Scaffold

Always wrap your root component in `ConnectThemeProvider` (mounts embedded `--cw-*` CSS variables and theme context) and `ToastProvider` (enables `use_toast()` notifications):

```rust
use connect_widgets::*;
use dioxus::prelude::*;

#[component]
pub fn App() -> Element {
    let mut active_page = use_signal(|| "overview".to_string());

    rsx! {
        ConnectThemeProvider {
            default_auto_mode: true,
            default_auto_accent: true,
            storage_key: Some("my-app".to_string()), // Auto-persists theme & surface settings
            ToastProvider {
                NavigationView {
                    brand_title: "My App".to_string(),
                    groups: vec![NavGroup::new(
                        "main",
                        vec![
                            NavItem::new("overview", "Overview").with_icon(IconName::Home),
                            NavItem::new("settings", "Settings").with_icon(IconName::Sliders),
                        ],
                    )],
                    active_item_id: active_page(),
                    on_select_item: move |id| active_page.set(id),
                    Panel {
                        SectionHeader { title: "Overview".to_string() }
                        Button {
                            variant: ButtonVariant::Accent,
                            left_icon: Some(IconName::Rocket),
                            "Run Task"
                        }
                    }
                }
            }
        }
    }
}
```

## 3. Core Conventions

- **Imports**: All public components and data types are re-exported at the crate root (`use connect_widgets::*;`) and organized by domain module (`theme`, `inputs`, `datetime`, `windows`, `overlays`, `navigation`, `layout`, `data`, `feedback`, `code`, `studio`, `icons`).
- **Controlled State**: Pass reactive state via Dioxus `Signal<T>` values and update inside `on_change` / `on_select` / `on_toggle` handlers. Optional callbacks take `Option<EventHandler<T>>` (`Some(EventHandler::new(move |val| ...))`).
- **Context Hooks**:
  - `let mut theme = use_connect_theme();` — switch `ThemePreference` (`Dark`, `Light`, `Auto`), set custom accent hex (`theme.set_custom_accent("#38bdf8")`), tune `theme.surface` (`SurfaceSettings`), or switch `theme.backdrop` (`BackdropSettings` / `BackdropStyle`).
  - `let mut toast = use_toast();` — dispatch stacked notifications (`toast.push("Saved", None, StatusSeverity::Success)`).
- **Minimal UI Copy**: Keep titles, button labels, and headers concise. Avoid verbose subtitles, multi-sentence descriptions inside cards, or decorative style-marketing labels.

## 4. Progressive Domain References

Load only the reference file matching the components you need:

- [theming-and-tokens.md](./references/theming-and-tokens.md) — `ConnectThemeProvider`, `use_connect_theme`, `SurfaceSettings`, `BackdropSettings`, `BackdropStyle`, `AppearancePanel`, `BackdropPanel`, `AppearancePopover`, CSS `--cw-*` tokens, and layout utility classes.
- [inputs-and-pickers.md](./references/inputs-and-pickers.md) — Buttons, toggles, checkboxes, selects, sliders, text/tag/PIN fields, date/time pickers, color pickers, knobs, and hotkey recorders.
- [windows-and-overlays.md](./references/windows-and-overlays.md) — `ResizableWindow`, `FloatingWindow`, `MinimizedWindowShelf`, `PipMiniPlayer`, `DrawerShell`, dialogs, `CommandPalette`, context/radial menus, and flyouts.
- [navigation-and-layout.md](./references/navigation-and-layout.md) — `NavigationView`, `FloatingDock`, `ToggleDock`, `AppMenuBar`, `StudioStatusBar`, tabs, steppers, `AnimatedBackdrop`, `Panel`, `Card`, split panes, `DockableWorkspace`, `BentoGrid`, and `Carousel`.
- [data-and-feedback.md](./references/data-and-feedback.md) — `TreeView`, `ListView`, `MediaPreviewer` (`HexViewer`, `LargeJsonOutlineView`, `ImageViewer`, `TextDataViewer`, `VideoPlayer`, `AudioPlayer`), `DataTable`, `PropertyGridEditor`, `FilterPillBar`, `MasterDetailView`, `KanbanBoard`, virtual logs, SVG charts/meters, toasts, and status controls.
- [code-and-studio.md](./references/code-and-studio.md) — `SyntaxCodeEditor`, `DiffViewer`, `MarkdownPreview`, `CommandTerminal`, `InteractiveCanvas`, node/curve editors, IK, physics, `StudioTimeline`, and audio/EQ decks.
