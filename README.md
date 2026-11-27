# ConnectWidgets

Cross-platform Dioxus (`0.6`) UI component library crafted with tactile dark & light frosted glass surfaces, dynamic accent shade synthesis, self-contained zero-Node CSS, draggable & 8-way resizable windows, and fluid animations.

Targets **Windows, macOS, Linux, Android, iOS, and Web (WASM)** from a single platform-agnostic Rust codebase.

## Workspace Crates

- `crates/connect-widgets`: Reusable third-party Dioxus UI component library crate (zero external build tools required).
- `crates/connect-widgets-gallery`: Interactive WinUI-style Component Explorer covering 65+ controls across 10 categories, responsive from mobile portrait screens to ultrawide monitors.

## Quick Start

Add `connect-widgets` to your Dioxus application's `Cargo.toml`:

```toml
[dependencies]
dioxus = "0.6"
connect-widgets = { path = "../ConnectWidgets-Rust/crates/connect-widgets", features = ["desktop"] }
```

Wrap your root view in `ConnectThemeProvider` (which automatically mounts the embedded frosted-glass stylesheet and `--cw-*` theme variables):

```rust
use connect_widgets::*;
use dioxus::prelude::*;

#[component]
pub fn App() -> Element {
    rsx! {
        ConnectThemeProvider {
            default_mode: ThemeMode::Dark,
            default_accent_hex: "#c97b63".to_string(),
            ToastProvider {
                NavigationView {
                    brand_title: "Console".to_string(),
                    groups: vec![NavGroup::new(
                        "main",
                        vec![NavItem::new("overview", "Overview").with_icon(IconName::Home)],
                    )],
                    active_item_id: "overview".to_string(),
                    on_select_item: move |_| {},
                    Button { variant: ButtonVariant::Accent, "Create Resource" }
                }
            }
        }
    }
}
```

## Component Catalog

- **Windows & Shells**: `ResizableWindow` (8-direction resize, maximize/restore, shade, live size badge), `FloatingWindow` (draggable + collapsible), `DrawerShell`.
- **Basic Input**: `Button`, `IconButton`, `ToggleButton`, `SplitButton`, `DropDownButton`, `HyperlinkButton`, `ToggleSwitch`, `ToggleSwitchRow`, `Checkbox` (tri-state), `RadioGroup`, `ComboBox`, `Select`, `Slider`, `RangeSlider`, `RatingControl`, `ColorSwatchPicker`.
- **Text & Fields**: `TextBox`, `PasswordBox`, `SearchBox`, `AutoSuggestBox`, `TagInput`, `PinInput`, `NumberBox`, `TextArea`, `Kbd`, `CodeBlock`.
- **Date & Time**: `CalendarView`, `DatePicker`, `TimePicker`, `FloatingDateTimePicker`, pure-Rust calendar utilities.
- **Navigation**: `NavigationView` (collapsible desktop rail + mobile portrait drawer), `SegmentedControl`, `PivotTabs`, `TabView`, `Stepper`, `BreadcrumbBar`, `CommandBar`, `Pagination`.
- **Layout & Surfaces**: `GlassPanel`, `GlassCard`, `SectionHeader`, `Divider`, `Expander`, `Accordion`, `SplitView`, `ResizableSplitPane`.
- **Collections & Data**: `DataTable` (sortable columns + row selection), `PropertyList`, `TreeView`, `ListView`, `TagChip`.
- **Dialogs & Flyouts**: `ContentDialog`, `ModalDialog`, `CommandPalette`, `ContextMenuArea`, `Popover`, `MenuFlyout`, `Tooltip`, `TeachingTip`.
- **Status, Info & Media**: `StudioTimeline` (multi-track editor with layer tabs, scrubbing playhead, hover ghost timecode, and segment trimming), `StatCard`, `Sparkline`, `Timeline`, `InfoBar`, `InfoBadge`, `ProgressBar`, `ProgressRing`, `ToastProvider`, `use_toast`, `Avatar`, `AvatarGroup`, `Skeleton`, `EmptyState`, `FileDropzone`.
- **Theming & Icons**: `ConnectThemeProvider`, `use_connect_theme`, `compute_accent_palette`, `ACCENT_PRESETS`, `Icon`, `IconName`.

## Running & Cross-Platform Targets

```bash
# Launch interactive Desktop Component Gallery (Windows / macOS / Linux)
cargo run -p connect-widgets-gallery

# Typecheck & run all unit + VirtualDom render + hygiene tests
cargo check --workspace --all-targets
cargo test --workspace

# Build for Android / iOS / Web (requires rustup mobile/wasm targets + dx CLI)
dx serve -p connect-widgets-gallery --platform android --no-default-features --features mobile
dx serve -p connect-widgets-gallery --platform web --no-default-features --features web
```

## License

MIT
