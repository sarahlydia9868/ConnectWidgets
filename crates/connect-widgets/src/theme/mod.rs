pub mod appearance;
pub mod backdrop_model;
pub mod backdrop_panel;
pub mod palette;
pub mod persistence;
pub mod provider;
pub mod system_accent;
pub mod theme_presets;

pub use appearance::{AppearancePanel, AppearancePopover, SurfaceSettings, UiDensity, ViewTransition};
pub use backdrop_model::{BackdropSettings, BackdropStyle, MouseEffect};
pub use backdrop_panel::BackdropPanel;
pub use theme_presets::{apply_theme_profile, ThemeProfile, THEME_PROFILES};
pub use persistence::{
    load_theme_config, load_window_state, save_theme_config, save_window_state,
    PersistedThemeConfig, PersistedWindowState,
};

pub use palette::{
    compute_accent_palette, is_light_hex, normalize_hex, normalize_hex_with_fallback,
    AccentPalette, AccentPreset, ThemeMode, ThemePreference, ACCENT_PRESETS, DEFAULT_ACCENT_HEX,
};
pub use provider::{
    embedded_stylesheet, use_connect_theme, ConnectThemeContext, ConnectThemeProvider,
};
pub use system_accent::{
    detect_system_accent_hex, detect_system_theme_mode, parse_android_hex_token,
    parse_android_overlay_accent_hex, parse_css_color_to_hex,
};
