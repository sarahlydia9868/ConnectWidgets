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

- `PersistedThemeConfig`: Stores `mode_preference`, `auto_accent`, `accent_hex`, `reduced_motion`, and `surface: SurfaceSettings` (`load_theme_config(key)`, `save_theme_config(key, &cfg)`).
- `PersistedWindowState`: Stores desktop window `width`, `height`, `x`, `y`, and `maximized` (`load_window_state(key)`, `save_window_state(key, &state)`).

Access and mutate theme state from any descendant with `use_connect_theme()`:

```rust
let mut theme = use_connect_theme();

// Switch color scheme
theme.preference.set(ThemePreference::Dark);

// Apply custom hex accent (disables auto OS accent)
theme.set_custom_accent("#6366f1".to_string());

// Re-enable OS system accent synchronization
theme.enable_auto_accent();

// Update surface parameters
theme.surface.set(SurfaceSettings::preset_crisp());
```

## SurfaceSettings & Appearance Controls

`SurfaceSettings` controls surface blur, panel/window opacity, and layout density:

- `blur_px: u8` (`0..=48`, default `24`)
- `surface_alpha_pct: u8` (`35..=98`, default `74`)
- `window_alpha_pct: u8` (`45..=98`, default `78`)
- `compact_density: bool`
- Presets: `SurfaceSettings::preset_balanced()`, `preset_airy()`, `preset_crisp()`, `preset_high_contrast()`

Built-in user-facing appearance controls:
- `AppearancePanel {}` — Full settings card with presets, sliders, and density toggle.
- `AppearancePopover { is_open, on_close }` — Anchored top-bar popover for live tuning.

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
