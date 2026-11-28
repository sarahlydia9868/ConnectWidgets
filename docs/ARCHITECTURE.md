# ConnectWidgets Architecture

## Core Design Principles

1. **100% Safe, Multi-Target Rust (`crates/connect-widgets`)**: Workspace lints enforce `unsafe_code = "forbid"` and `warnings = "deny"`. Components rely on portable `dioxus` (`0.6`) signals, hooks, RSX, `MountedData::get_client_rect`, and `MountedData::get_scroll_offset` across Desktop (`desktop`), Mobile (`mobile` for Android & iOS), and Web (`web` WASM).
2. **Zero-Node Embedded Stylesheet**: `ConnectThemeProvider` embeds 15 modular stylesheets via compile-time `include_str!`. Host applications require zero Node.js, PostCSS, Tailwind, or external bundlers.
3. **Translucent Liquid Glass & OS Harmony**:
   - Dual-mode (`Dark` | `Light` | `Auto`) `--cw-*` custom properties, live blur/alpha/density tuning (`GlassMaterialSettings`), and breathing ambient aurora backdrops.
   - Automatic system accent detection via safe WinRT `UISettings::GetColorValue(UIColorType::Accent)` on Windows and Android Material You overlay / CSS `AccentColor` parsing, paired with `--cw-on-accent` luminance contrast protection.
   - Backdrop blur is isolated onto `::before` pseudo-layers (`z-index: -1`) so containers never trap `position: fixed` flyouts, while `:has([aria-expanded="true"])` elevates active ancestors automatically. Window and panel shells keep `opacity: 1` even while dragging (`data-dragging="true"`) or in Ghost mode so they never form a CSS Backdrop Root that would cancel `::before` `backdrop-filter` blur.
4. **Exact 2D Matrix & Keyed VirtualDom Invariants**:
   - `canvas/transform_math.rs` models `rotate(θ) · skewX(α) · skewY(β)` analytically so relocating the Transform Point compensates `(x, y)` by $(M - I)\Delta o$ with `< 1e-9` px drift.
   - `ToastViewport` keys `ToastItemSlot` directly in `rsx!` (verified by a `WriteMutations` spy unit test) so pushing/removing toasts never resets sibling CSS animations.
5. **Strict 560-Line Modularity Cap**: `tests/theme_and_hygiene.rs` enforces that every `.rs`, `.css`, `.toml`, and `.md` file in the repository stays at or below **560 lines**.

## Directory Layout

```text
crates/
├── connect-widgets/
│   ├── assets/
│   │   ├── tokens.css            # Dark/light Liquid Glass tokens, status colors & aurora
│   │   ├── surfaces.css          # Refractive panels, windows, flyouts, spotlight cards & buttons
│   │   ├── keyframes.css         # Spring pop, flyout, 3D toast slots & reduced-motion guards
│   │   ├── layout.css            # Responsive portrait, desktop & ultrawide grids
│   │   ├── controls.css          # Inputs, switches, tables, 3D toast stack & 8-way resize handles
│   │   ├── timeline.css          # Multi-track StudioTimeline lanes, segments & playheads
│   │   ├── studio.css            # 2D InteractiveCanvas, corner/skew gizmo & ContextualFloatingBar
│   │   ├── studio_panels.css     # ToolDock, HierarchyTree, AssetTileGrid, RotaryKnob, XyPad & Gauge
│   │   ├── color_studio.css      # HsvColorPicker, GradientBarEditor, AngleDial & MorphingButton
│   │   ├── node_graph.css        # Rulers, Marquee, NodeGraphEditor, KeyframeCurveEditor & Shortcuts
│   │   ├── studio_shell.css      # DockableWorkspace, AppMenuBar, Ghost Windows, Snap & RadialPieMenu
│   │   ├── data_media.css        # SVG Charts, AudioWaveform, VirtualLog, Kanban & BeforeAfterSlider
│   │   ├── studio_extra.css      # DiffViewer, Markdown, FilterBar, MasterDetail, EQ, TileGrid & Heatmap
│   │   ├── studio_pro.css        # Carousel, BentoGrid, JsonTree, Levels, PiP, IK, Pomodoro, SafeFrame & Cron
│   │   └── studio_widgets.css    # RadarSpiderChart, SparkBarList, REPL, EnvEditor, Spring, Cues, PropGrid & IDE
│   ├── src/
│   │   ├── icons.rs              # Pure-RSX vector icon library
│   │   ├── theme/                # Palette synthesis, WinRT/Android accent sync & GlassCustomizer
│   │   ├── input/                # Buttons, MorphingButton, ColorStudio, Gradient, RotaryKnob & XyPad
│   │   ├── text/                 # TextBox, PasswordBox, AutoSuggestBox, NumberBox, Kbd & CodeBlock
│   │   ├── datetime/             # Pure-Rust calendar engine & date/time pickers
│   │   ├── navigation/           # NavigationView, AppMenuBar, StudioStatusBar, Tabs & Stepper
│   │   ├── layout/               # GlassPanel, GlassCard, DockableWorkspace, SplitView & SplitPane
│   │   ├── collections/          # DataTable, KanbanBoard, VirtualScrollList, LogConsole & TreeView
│   │   ├── overlays/             # ResizableWindow, WindowShelf, RadialPieMenu, Shortcuts & Palette
│   │   ├── canvas/               # InteractiveCanvas, 2D matrix math, ContextBar, LayerStack & Nodes
│   │   ├── timeline/             # StudioTimeline, KeyframeCurveEditor, AudioWaveform & timecode math
│   │   └── feedback/             # Charts, BeforeAfterSlider, GaugeMeter, Toast Deck & History Center
│   └── tests/                    # Unit, 2D matrix, WriteMutations, SSR & 560-line hygiene suites
└── connect-widgets-gallery/
    └── src/
        ├── main.rs               # Desktop window launcher & cross-platform entry
        ├── app.rs                # NavigationView shell, CommandPalette, Glass & Notification popovers
        ├── sample_card.rs        # SampleGrid & ControlSampleCard with live code inspection
        └── pages/                # 11 modular category & studio showcase pages
```
