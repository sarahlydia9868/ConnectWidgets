# ConnectWidgets Architecture

## Core Design Principles

1. **100% Platform-Agnostic UI Library (`crates/connect-widgets`)**: Core components rely exclusively on portable `dioxus` signals, hooks, RSX, `MountedData::get_client_rect`, and pointer events — enabling identical compilation across Desktop (`desktop`), Mobile (`mobile` for Android & iOS), and Web (`web` WASM).
2. **Zero-Node Embedded Stylesheet**: `ConnectThemeProvider` injects `tokens.css`, `surfaces.css`, `keyframes.css`, `layout.css`, and `controls.css` via compile-time `include_str!`. Host applications require zero Node.js, npm, or external CSS bundlers.
3. **Tactile Frosted Glass & Smart Stacking**:
   - Dual-mode (`Dark` | `Light`) `--cw-*` custom properties and dynamically synthesized accent shades (`compute_accent_palette`).
   - Cards elevate automatically via `:has([aria-expanded="true"])` and `:has(.cw-flyout-open)` while flyouts measure trigger coordinates to flip upward near viewport edges.
   - `FloatingWindow` and `ResizableWindow` mount a full-viewport pointer-capture shield during active drag or 8-direction resize gestures so fast cursor or touch movements never drop tracking.
4. **Strict Modularity & Compiler Hygiene**: Workspace lints enforce `warnings = "deny"` and `unsafe_code = "forbid"`, and `tests/theme_and_hygiene.rs` verifies every repository source and doc file stays within 560 lines.

## Directory Layout

```text
crates/
├── connect-widgets/
│   ├── assets/
│   │   ├── tokens.css            # Dark/light frosted glass variables & ambient canvas
│   │   ├── surfaces.css          # Panels, windows, flyouts, cards, buttons, inputs
│   │   ├── keyframes.css         # Pop, flyout, slide, fade, shimmer & expander motion
│   │   ├── layout.css            # Responsive portrait, desktop & ultrawide grids
│   │   ├── controls.css          # Control geometry, tables, modals & 8-way resize handles
│   │   └── timeline.css          # Multi-track StudioTimeline lanes, segments & playheads
│   ├── src/
│   │   ├── icons.rs              # Pure RSX vector icon set
│   │   ├── theme/                # Palette synthesis & ConnectThemeProvider
│   │   ├── input/                # Buttons, selection, ComboBox, Slider, RangeSlider, TagInput, PinInput
│   │   ├── text/                 # TextBox, PasswordBox, AutoSuggestBox, NumberBox, CodeBlock
│   │   ├── datetime/             # Pure-Rust calendar engine & date/time pickers
│   │   ├── navigation/           # NavigationView, SegmentedControl, PivotTabs, TabView, Stepper, CommandBar
│   │   ├── layout/               # GlassPanel, GlassCard, Divider, Expander, SplitView, ResizableSplitPane
│   │   ├── collections/          # DataTable, PropertyList, TreeView, ListView, TagChip
│   │   ├── overlays/             # ResizableWindow, FloatingWindow, CommandPalette, ContextMenuArea, Flyouts
│   │   ├── timeline/             # StudioTimeline, TimelineTrack, TimelineSegment & timecode math
│   │   └── feedback/             # StatCard, Sparkline, Timeline, InfoBar, Progress, ToastProvider, Avatar
│   └── tests/                    # Unit, VirtualDom SSR, and file line-cap test suites
└── connect-widgets-gallery/
    └── src/
        ├── main.rs               # Desktop window launcher & cross-platform entry
        ├── app.rs                # NavigationView explorer shell, search & theme switcher
        ├── sample_card.rs        # SampleGrid (ultrawide 2-col) & ControlSampleCard
        └── pages/                # 10 interactive category showcase modules
```
