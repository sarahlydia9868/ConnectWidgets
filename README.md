# ConnectWidgets

Cross-platform Dioxus (`0.6`) UI & creative-studio component library crafted with translucent **Liquid Glass** surfaces, Windows & Android OS accent color synchronization, dynamic contrast-guarded shade synthesis, self-contained zero-Node CSS, 8-way resizable windows with Ghost Peek-Through & Edge Aero-Snap, and 2D free-transform studio tooling.

Targets **Windows, macOS, Linux, Android, iOS, and Web (WASM)** from a single `#![forbid(unsafe_code)]` Rust codebase.

## Workspace Crates

- `crates/connect-widgets`: Reusable third-party Dioxus UI component library crate (zero external JS/CSS build tools required).
- `crates/connect-widgets-gallery`: Interactive Component Explorer covering **140+ controls** across **11 categories**, responsive from mobile portrait screens to ultrawide monitors.

## Quick Start

Add `connect-widgets` to your Dioxus application's `Cargo.toml`:

```toml
[dependencies]
dioxus = "0.6"
connect-widgets = { path = "../ConnectWidgets-Rust/crates/connect-widgets", features = ["desktop"] }
```

Wrap your root view in `ConnectThemeProvider` (which automatically mounts the embedded stylesheet, `--cw-*` theme variables, and optional OS dark/light + system accent watchers):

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
                    MorphingButton {
                        idle_label: "Build Release".to_string(),
                    }
                }
            }
        }
    }
}
```

## Component Catalog (11 Categories · 140+ Controls)

- **Windows & Shells**: `ResizableWindow` (8-direction resize, Ghost Eye see-through toggle, Edge Aero-Snap zones, maximize/restore, size badge), `FloatingWindow` (draggable + Ghost glass + collapsible), `PipMiniPlayer` (4-corner magnetic snap), `MinimizedWindowShelf`, `DrawerShell`.
- **Basic Input**: `Button`, `MorphingButton` (`Idle` / `Loading` / `Success` / `Error`), `IconButton`, `ToggleButton`, `SplitButton`, `DropDownButton`, `HyperlinkButton`, `HotkeyRecorder`, `ToggleSwitch`, `ToggleSwitchRow`, `Checkbox` (tri-state), `RadioGroup`, `ComboBox`, `Select`, `Slider`, `RangeSlider`, `RotaryKnob`, `XyVectorPad`, `LevelsHistogram`, `ColorHarmonyStrip`, `RatingControl`, `ColorSwatchPicker`, `ColorSwatchPopover`, `HsvColorPicker`, `GradientBarEditor`, `AngleDial`.
- **Text & Fields**: `TextBox`, `PasswordBox`, `SearchBox`, `AutoSuggestBox`, `SyntaxCodeEditor` (Rust/WGSL tokenizer + clickable minimap), `CommandTerminal` (interactive REPL + history), `EnvVarEditor` (secret masking), `DiffViewer` (LCS Unified & Split), `MarkdownPreview`, `TagInput`, `PinInput`, `NumberBox`, `TextArea`, `Kbd`, `CodeBlock`.
- **Date & Time**: `CalendarView`, `DateRangePicker`, `ActivityHeatmap`, `PomodoroTimerCard`, `CronScheduleBuilder` (5-field composer), `TimezoneWorldClockStrip`, `DatePicker`, `TimePicker`, `FloatingDateTimePicker`, pure-Rust calendar utilities.
- **Navigation**: `NavigationView` (collapsible desktop rail + mobile drawer + page transition stage), `AppMenuBar` (nested submenus + checkmarks), `AnnouncementBar`, `StudioStatusBar`, `SegmentedControl`, `PivotTabs`, `TabView`, `Stepper`, `BreadcrumbBar`, `CommandBar`, `Pagination`.
- **Layout & Surfaces**: `GlassPanel`, `GlassCard` (pointer-tracked radial spotlight), `ResponsiveViewportFrame` (Mobile/Tablet/Desktop breakpoint simulator), `AspectRatioBox`, `Carousel`, `BentoGrid`, `BentoTile`, `DockableWorkspace` (5-zone split compass + floating detach), `SectionHeader`, `Divider`, `Expander`, `Accordion`, `SplitView`, `ResizableSplitPane`.
- **Collections & Data**: `DataTable` (sortable + selectable), `PropertyGridEditor` (collapsible grouped typed inspector), `FilterPillBar`, `MasterDetailView`, `JsonTreeInspector`, `TransferList`, `KanbanBoard` (cross-column drag & drop), `LogConsoleViewer` & `VirtualScrollList` (10,000+ rows at 60 FPS), `PropertyList`, `TreeView`, `ListView`, `TagChip`.
- **Dialogs & Flyouts**: `ContentDialog`, `ModalDialog`, `CommandPalette`, `UndoHistoryPanel` (time-travel branch stack), `MacroActionStrip`, `ShortcutSheetModal`, `TourSpotlightCard`, `RadialPieMenu` & `RadialPieMenuArea`, `ContextMenuArea`, `Popover`, `MenuFlyout`, `Tooltip`, `TeachingTip`.
- **Status, Info & Media**: `StudioTimeline` (multi-track editor, FPS snap, work area, keyframes), `TransportControlBar` (SMPTE `HH:MM:SS:FF`), `TimelineMarkerBar`, `SubtitleCueEditor` (WebVTT), `ParametricEqGraph`, `SpectrumBars`, `AudioWaveformScrubber`, `RadarSpiderChart`, `SparkBarList`, `StorageMeter`, `BeforeAfterSlider`, `GaugeMeter`, `LineAreaChart`, `BarChart`, `DonutChart`, `ToastProvider` (keyed 3D stacked translucent deck), `NotificationCenterPopover`, `StatCard`, `Sparkline`, `Timeline`, `InfoBar`, `InfoBadge`, `ProgressBar`, `ProgressRing`, `Avatar`, `AvatarGroup`, `Skeleton`, `EmptyState`, `FileDropzone`.
- **Canvas, Motion & Inspectors**: `InteractiveCanvas` (8-way resize, 4-corner rotation, 4-edge X/Y skew, stationary pivot relocation, smart guides), `ContextualFloatingBar`, `SpringPhysicsPlayground` (analytical harmonic oscillator), `ParticleEmitterCard`, `SafeFrameOverlay` & `SafeFrameViewportCard` (Action/Title Safe, Rule of Thirds, 2.35:1 Matte), `KeyframeCurveEditor`, `IkChainPreview` (2D two-bone IK solver), `TileGridEditor`, `NineSliceEditor`, `LayerStackPanel`, `NodeGraphEditor`, `CanvasMinimap`, `CanvasRuler`, `MotionPathOverlay`, `OnionSkinRangeBar`, `TransformInspector`, `ScrubNumberInput`, `CubicBezierEditor`, `HierarchyTree`, `ToolDock`, `AssetTileGrid`, `GridSlicePreview`.
- **Theming & Tokens**: `ConnectThemeProvider`, `GlassCustomizerPanel`, `GlassCustomizerPopover`, `ThemePreference` (`Dark` / `Light` / `Auto`), `detect_system_accent_hex` (Windows WinRT `UISettings` & Android Material You), `compute_accent_palette` (WCAG `--cw-on-accent` contrast guard).

## Running & Cross-Platform Targets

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
