# Theming, Appearance & CSS Tokens (`connect_widgets::theme`)

## Theme Provider & Context Hook

Wrap your application root in `ConnectThemeProvider`:

```rust
ConnectThemeProvider {
    default_mode: ThemeMode::Dark,
    default_auto_mode: true,                   // Sync with OS dark/light preference
    default_auto_accent: true,                 // Sync Windows WinRT / Android / CSS AccentColor
    default_accent_hex: "#38bdf8".to_string(),
    storage_key: Some("my-app".to_string()),   // Optional: persists config to disk / localStorage
    AppContent {}
}
```

## Persistence Utilities (`theme::persistence`)

- `PersistedThemeConfig`: Stores `mode_preference`, `auto_accent`, `accent_hex`, `reduced_motion`, `surface: SurfaceSettings`, and `backdrop: BackdropSettings` (`load_theme_config(key)`, `save_theme_config(key, &cfg)`).
- `PersistedWindowState`: Stores desktop window `width`, `height`, `x`, `y`, and `maximized` (`load_window_state(key)`, `save_window_state(key, &state)`).

Access and mutate theme state from any descendant with `use_connect_theme()`:

```rust
let mut theme = use_connect_theme();

// Switch color scheme
theme.set_mode_preference(ThemePreference::Dark);

// Apply custom hex accent (disables auto OS accent)
theme.set_custom_accent("#6366f1");

// Re-enable OS system accent synchronization
theme.set_auto_accent(true);

// Update animated background layers & parameters
theme.backdrop.write().ambient_enabled = true;
theme.backdrop.write().style = BackdropStyle::Snow;
```

## Surface & Animated Background Controls

`SurfaceSettings` controls surface blur, panel/window opacity, layout density, and directional page/tab transitions:
- `opacity_pct: f64` (`25.0..=92.0`, default `54.0`)
- `blur_px: f64` (`6.0..=44.0`, default `26.0`)
- `radius_scale: f64` (`0.5..=1.5`, default `1.0`)
- `density: UiDensity` (`Comfortable` | `Compact`)
- `transition: ViewTransition` — `Glide` (default), `Float`, `Drift`, `Cascade`, `Fade`

`BackdropSettings` controls the animated stage rendered behind `NavigationView` or any `AnimatedBackdrop`:
- `ambient_enabled: bool` (default `true` — toggles the drifting radial ambient layer independently of particles)
- `style: BackdropStyle` — `None`, `Particles` (default), `Stars`, `Snow`, `Fireflies`, `Bokeh`, `Bubbles`, `Petals`, `Aurora`, `Constellation`, `Meteors`, `Rain`, `Embers`, `Prism`
- `mouse_effect: MouseEffect` — `Spotlight` (default), `Trail`, `Ripples`, `Sparkles`, `Snow`, `Petals`, `Bubbles`, `Embers`, `Orbit`, `Swarm`, `Vortex`, `Bloom`, `Halo`, `Field`
- `intensity_pct: f64` (`10.0..=100.0`, default `78.0`)
- `speed_pct: f64` (`20.0..=200.0`, default `100.0`)
- `mouse_reactive: bool` (default `true`)
- `pause_on_blur: bool` (default `true` — pauses animated backdrop when the window loses focus)

One-click theme profiles (`theme::theme_presets`):
- `ThemeProfile` (`THEME_PROFILES`: `Calm`, `Aurora`, `Winter`, `Sakura`, `Ember`, `Minimal`) and `apply_theme_profile(&mut theme, &profile)` apply coordinated accent, surface blur/opacity/radius, and backdrop presets in one step.

Built-in user-facing appearance controls:
- `AppearancePanel {}` — One-click `Theme Presets`, surface opacity, blur, corner radius, density, and view transition controls.
- `BackdropPanel {}` — Animated background preset picker, mouse hover presets, intensity/speed sliders, and `Ambient` / `Mouse` / `Eco` toggles.
- `AppearancePopover {}` — Anchored top-bar popover with opacity, blur, and quick background preset pills.

## Palette & Contrast Utilities

- `detect_system_accent_hex() -> Option<String>` — Queries Windows `UISettings::GetColorValue(UIColorType::Accent)` on `desktop` when available.
- `normalize_hex_color(input: &str) -> Option<String>` — Validates `#RGB` / `#RRGGBB` into `#rrggbb`.
- `compute_accent_palette(hex: &str) -> AccentPalette` — Synthesizes hover/pressed shades, `rgb_triplet`, and WCAG-contrasted `on_accent_hex` (`--cw-on-accent`).

## Key CSS Variables & Layout Utilities

- **Colors**: `--cw-accent`, `--cw-accent-hover`, `--cw-on-accent`, `--cw-text-primary`, `--cw-text-muted`, `--cw-border`
- **Surfaces**: `--cw-surface-blur`, `--cw-bg-panel`, `--cw-bg-card`, `--cw-bg-window`, `--cw-bg-flyout`, `--cw-bg-flyout-solid`
- **Layout Classes**:
  - Stacks: `cw-stack-xs`, `cw-stack-sm`, `cw-stack-md`, `cw-stack-lg`
  - Rows: `cw-row`, `cw-row-wrap`, `cw-row-between`
  - Grids: `cw-grid-2`, `cw-grid-3`, `cw-w-full`
  - Typography: `cw-mono`, `cw-text-xs`, `cw-text-muted`, `cw-label-caps`
