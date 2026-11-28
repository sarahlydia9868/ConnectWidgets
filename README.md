# ConnectWidgets

Cross-platform Dioxus (`0.6`) UI and studio component library featuring adaptive dark/light surfaces, Windows and Android OS accent synchronization, contrast-guarded palette synthesis, embedded zero-Node CSS, 8-way resizable windows with peek mode and edge snap, data grids, and 2D studio controls.

Targets **Windows, macOS, Linux, Android, iOS, and Web (WASM)** from a single `#![forbid(unsafe_code)]` Rust codebase.

## Workspace Layout

- `crates/connect-widgets`: Reusable Dioxus UI component library crate (zero external JS/CSS build tools required).
- `crates/connect-widgets-gallery`: Interactive Component Explorer organized into 9 domain categories, responsive from mobile portrait screens to ultrawide monitors.
- `.agents/skills/connect-widgets/`: Workspace AI skill (`SKILL.md` + `references/*.md`) with setup patterns and per-domain component prop guides.
- `AGENTS.md`: Repository engineering rules, modularity limits, and verification commands.

## Quick Start

Add `connect-widgets` to your Dioxus application's `Cargo.toml`:

```toml
[dependencies]
dioxus = "0.6"
connect-widgets = { path = "../ConnectWidgets-Rust/crates/connect-widgets", features = ["desktop"] }
```

Wrap your root view in `ConnectThemeProvider` (mounts the embedded stylesheet, `--cw-*` theme variables, and optional OS dark/light and system accent watchers):

```rust
use connect_widgets::*;
use dioxus::prelude::*;

#[component]
pub fn App() -> Element {
    rsx! {
        ConnectThemeProvider {
            default_auto_mode: true,
            default_auto_accent: true,
            ToastProvider {
                NavigationView {
                    brand_title: "Studio Console".to_string(),
                    groups: vec![NavGroup::new(
                        "main",
                        vec![NavItem::new("overview", "Overview").with_icon(IconName::Home)],
                    )],
                    active_item_id: "overview".to_string(),
                    on_select_item: move |_| {},
                    Panel {
                        SectionHeader { title: "Overview".to_string() }
                        MorphingButton {
                            idle_label: "Build Release".to_string(),
                        }
                    }
                }
            }
        }
    }
}
```

## Component Domains (`crates/connect-widgets/src/`)

- **`theme`**: `ConnectThemeProvider` (with optional `storage_key` auto-persistence), `PersistedThemeConfig`, `PersistedWindowState`, `SurfaceSettings` (`UiDensity` & `ViewTransition`), `BackdropSettings` (`ambient_enabled`, `pause_on_blur`, `BackdropStyle`: `None`, `Particles`, `Stars`, `Snow`, `Fireflies`, `Bokeh`, `Bubbles`, `Petals`, `Aurora`, `Constellation`, `Meteors`, `Rain`, `Embers`, `Prism`, and `MouseEffect`: `Spotlight`, `Trail`, `Ripples`, `Sparkles`, `Snow`, `Petals`, `Bubbles`, `Embers`, `Orbit`, `Swarm`, `Vortex`, `Bloom`, `Halo`, `Field`), `AppearancePanel`, `BackdropPanel`, `AppearancePopover`, `ThemePreference` (`Dark` / `Light` / `Auto`), `detect_system_accent_hex`, `compute_accent_palette` (WCAG `--cw-on-accent` contrast guard).
- **`inputs`**: `Form`, `FormField`, `ValidationRule`, `Button`, `MorphingButton`, `IconButton`, `ToggleButton`, `SplitButton`, `DropDownButton`, `HyperlinkButton`, `ToggleSwitch`, `ToggleSwitchRow`, `Checkbox`, `RadioGroup`, `ComboBox`, `Select`, `Slider`, `RangeSlider`, `RatingControl`, `TextBox`, `PasswordBox`, `SearchBox`, `AutoSuggestBox`, `NumberBox`, `TextArea`, `TagInput`, `TagChip`, `PinInput`, `ColorSwatchPicker`, `ColorSwatchPopover`, `HsvColorPicker`, `GradientBarEditor`, `LevelsHistogram`, `ColorHarmonyStrip`, `RotaryKnob`, `AngleDial`, `XyVectorPad`, `HotkeyRecorder`, `Kbd`.
- **`datetime`**: `DatePicker`, `TimePicker`, `FloatingDateTimePicker`, `CalendarView`, `DateRangePicker`, `ActivityHeatmap`, pure-Rust calendar utilities.
- **`windows`**: `ResizableWindow` (8-direction resize, peek mode toggle, edge snap zones, shade collapse, maximize/restore), `FloatingWindow`, `PipMiniPlayer` (4-corner magnetic snap), `MinimizedWindowShelf`, `DrawerShell`.
- **`overlays`**: `ContentDialog` & `ModalDialog` (with automatic focus trap, return focus, and `use_presence` exit transitions), `CommandPalette`, `ContextMenuArea` (keyboard arrow nav), `RadialPieMenu` & `RadialPieMenuArea`, `AnchoredFlyout`, `Popover`, `MenuFlyout` (keyboard arrow nav), `Tooltip`, `TeachingTip`, `ShortcutSheetModal`, `TourSpotlightCard`.
- **`navigation`**: `NavigationView` (collapsible rail + mobile drawer + frameless drag hooks), `FloatingDock` & `ToggleDock` (`DockEdge`, `DockDivider`), `AppMenuBar` (arrow key nav + submenus), `StudioStatusBar`, `AnnouncementBar`, `SegmentedControl`, `PivotTabs`, `TabView`, `Stepper`, `BreadcrumbBar`, `CommandBar`, `Pagination`.
- **`layout`**: `AnimatedBackdrop`, `Panel`, `Card`, `SectionHeader`, `Divider`, `Expander`, `Accordion`, `SplitView`, `ResizableSplitPane`, `DockableWorkspace`, `BentoGrid` & `BentoTile`, `Carousel`, `AspectRatioBox`, `ResponsiveViewportFrame`.
- **`data`** *(Cargo feature `data`, enabled by `full`)*: `TreeView` (searchable, indent guides, meta/badges, touch & right-click item context menu), `ListView` (`List` / `Compact` / `Grid` modes, search, `Name`/`Size`/`Type` sort, `Ctrl`/`Shift` multi-select, item context menu), `MediaPreviewer` (with prev/next, `Hex (HxD)` toggle, 64-bit window seek & drag-and-drop), `HexViewer` (HxD 3-column offset/hex/ASCII inspector for 1 GB–2 GB+ & binary files), `LargeJsonOutlineView` (O(N) windowed outline scanner for 100 MB+ JSON), `ImageViewer` (zoom, pan, rotate, stage backdrops), `TextDataViewer` (line filter, CSV table, JSON tree/outline & Markdown toggles, window seek, copy), `VideoPlayer` (MP4/MKV/WebM), `AudioPlayer`, `DataTable` (sortable, selectable, resizable columns, sticky left/right columns, pagination & virtualized rows), `PropertyList`, `PropertyGridEditor`, `FilterPillBar`, `MasterDetailView`, `JsonTreeInspector`, `TransferList`, `KanbanBoard`, `LogConsoleViewer` & `VirtualScrollList` (10,000+ rows at 60 FPS), `LineAreaChart`, `BarChart`, `DonutChart`, `GaugeMeter`, `RadarSpiderChart`, `SparkBarList`, `StorageMeter`, `StatCard`, `Sparkline`, `Timeline`.
- **`feedback`**: `ToastProvider`, `NotificationCenterPopover`, `InfoBar`, `InfoBadge`, `ProgressBar`, `ProgressRing`, `Avatar`, `AvatarGroup`, `Skeleton`, `EmptyState`, `FileDropzone`, `BeforeAfterSlider`.
- **`code`** *(Cargo feature `code`, enabled by `full`)*: `SyntaxCodeEditor` (Rust/WGSL tokenizer + minimap), `CodeBlock`, `DiffViewer` (LCS Unified & Split), `MarkdownPreview`, `CommandTerminal`, `EnvVarEditor`.
- **`studio`** *(Cargo feature `studio`, enabled by `full`)*: `InteractiveCanvas` (8-way resize, corner rotation, edge skew, stationary pivot, smart guides), `ContextualFloatingBar`, `TransformInspector`, `ScrubNumberInput`, `CubicBezierEditor`, `NodeGraphEditor`, `KeyframeCurveEditor`, `OnionSkinRangeBar`, `IkChainPreview`, `SpringPhysicsPlayground`, `ParticleEmitterCard`, `SafeFrameOverlay` & `SafeFrameViewportCard`, `TileGridEditor`, `NineSliceEditor`, `ToolDock`, `HierarchyTree`, `LayerStackPanel`, `AssetTileGrid`, `GridSlicePreview`, `UndoHistoryPanel`, `MacroActionStrip`, `StudioTimeline`, `AudioWaveformScrubber`, `TransportControlBar`, `ParametricEqGraph`, `SpectrumBars`, `TimelineMarkerBar`, `SubtitleCueEditor`.

## Verification & Cross-Platform Targets

```bash
# Launch interactive Desktop Component Gallery (Windows / macOS / Linux)
cargo run -p connect-widgets-gallery

# Typecheck & run all unit, VirtualDom SSR, DOM mutation, and hygiene tests
cargo check --workspace --all-targets
cargo test --workspace

# Check Web (WASM) & Mobile feature sets
cargo check -p connect-widgets --no-default-features --features web
cargo check -p connect-widgets --no-default-features --features mobile
```

## License

MIT
