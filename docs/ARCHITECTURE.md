# ConnectWidgets Architecture

## Core Design Principles

1. **100% Safe, Multi-Target Rust (`crates/connect-widgets`)**: Workspace lints enforce `unsafe_code = "forbid"`, `warnings = "deny"`, and `clippy::all = "deny"`. Components rely on portable `dioxus` (`0.6`) signals, hooks, RSX, `MountedData::get_client_rect`, and `MountedData::get_scroll_offset` across Desktop (`desktop`), Mobile (`mobile` for Android & iOS), and Web (`web` WASM).
2. **Zero-Node Embedded Stylesheet**: `ConnectThemeProvider` embeds 15 modular stylesheets via compile-time `include_str!`. Host applications require zero Node.js, PostCSS, Tailwind, or external bundlers.
3. **Adaptive Surfaces & OS Theme Harmony**:
   - Dual-mode (`Dark` | `Light` | `Auto`) `--cw-*` custom properties, live blur/opacity/density tuning (`SurfaceSettings` via `AppearancePanel` / `AppearancePopover`), and ambient background gradients.
   - Automatic system accent detection via safe WinRT `UISettings::GetColorValue(UIColorType::Accent)` on Windows and Android / CSS `AccentColor` parsing, paired with `--cw-on-accent` luminance contrast protection.
   - Backdrop blur is isolated onto `::before` pseudo-layers (`z-index: -1`) so containers never trap `position: fixed` flyouts, while `:has([aria-expanded="true"])` elevates active ancestors automatically. Window and panel shells keep `opacity: 1` even while dragging (`data-dragging="true"`) or in peek mode (`data-ghost="true"`) so they never form a CSS Backdrop Root that would cancel `::before` `backdrop-filter` blur.
   - SVG elements (such as `.cw-radial-wedge`) bind solid RGBA custom properties (`--cw-bg-flyout-solid`) rather than CSS `linear-gradient(...)` values so fills render accurately in both Light and Dark modes.
4. **Exact 2D Matrix & Keyed VirtualDom Invariants**:
   - `studio/canvas/transform_math.rs` models `rotate(θ) · skewX(α) · skewY(β)` analytically so relocating the Transform Point compensates `(x, y)` by $(M - I)\Delta o$ with `< 1e-9` px drift.
   - `ToastViewport` keys `ToastItemSlot` directly in `rsx!` (verified by a `WriteMutations` spy unit test) so pushing or removing toasts never resets sibling CSS animations.
5. **Modular Cargo Feature Flags**: Core UI domains (`theme`, `icons`, `inputs`, `datetime`, `windows`, `overlays`, `navigation`, `layout`, `feedback`) compile standalone with `--no-default-features`, while `data`, `code`, and `studio` (bundled under default `full`) can be enabled selectively to minimize compile times and WASM size.
6. **Strict 560-Line Modularity Cap**: `tests/theme_and_hygiene.rs` enforces that every `.rs`, `.css`, `.toml`, and `.md` file in the repository stays at or below **560 lines**.

## Directory Layout

```text
.
├── AGENTS.md                         # Repository engineering rules & invariants
├── .agents/skills/connect-widgets/
│   ├── SKILL.md                      # Usage skill quick-start & conventions
│   └── references/                   # Per-domain prop & composition guides
└── crates/
    ├── connect-widgets/
    │   ├── assets/                   # 15 self-contained CSS modules (--cw-* tokens)
    │   ├── src/
    │   │   ├── lib.rs                # Domain module exports + flat root re-exports
    │   │   ├── icons.rs              # Pure-RSX vector icon library
    │   │   ├── theme/                # ConnectThemeProvider, SurfaceSettings & Appearance
    │   │   ├── inputs/               # Buttons, selection, text/tag/PIN fields, color & knobs
    │   │   ├── datetime/             # Pure-Rust calendar engine & date/time pickers
    │   │   ├── windows/              # ResizableWindow, FloatingWindow, PiP, Shelf & Drawer
    │   │   ├── overlays/             # Dialogs, CommandPalette, Context/Radial menus & Flyouts
    │   │   ├── navigation/           # NavigationView, AppMenuBar, StatusBar, Tabs & Stepper
    │   │   ├── layout/               # Panel, Card, SplitPane, DockableWorkspace, Bento & Carousel
    │   │   ├── data/                 # DataTable, PropertyGrid, Trees, JSON, Kanban, Logs & Charts
    │   │   ├── feedback/             # ToastProvider, NotificationCenter, Badges, Progress & Media
    │   │   ├── code/                 # SyntaxCodeEditor, DiffViewer, Markdown, Terminal & EnvEditor
    │   │   └── studio/               # InteractiveCanvas, NodeGraph, IK, Physics, Timeline & Undo
    │   └── tests/                    # Unit, 2D matrix, WriteMutations, SSR & 560-line hygiene suites
    └── connect-widgets-gallery/
        └── src/
            ├── main.rs               # Desktop window launcher & cross-platform entry
            ├── app.rs                # NavigationView shell, CommandPalette & top-bar popovers
            ├── sample_card.rs        # SampleGrid & compact ControlSampleCard
            └── pages/                # Domain showcase modules (home, inputs, windows, overlays,
                                      # navigation, layout, data, feedback, studio, appearance)
```
