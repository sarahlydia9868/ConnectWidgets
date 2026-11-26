pub mod palette;
pub mod provider;

pub use palette::{
    compute_accent_palette, is_light_hex, normalize_hex, normalize_hex_with_fallback,
    AccentPalette, AccentPreset, ThemeMode, ACCENT_PRESETS, DEFAULT_ACCENT_HEX,
};
pub use provider::{
    embedded_stylesheet, use_connect_theme, ConnectThemeContext, ConnectThemeProvider,
};
