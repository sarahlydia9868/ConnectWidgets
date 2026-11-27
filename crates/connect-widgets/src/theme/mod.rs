pub mod glass_customizer;
pub mod palette;
pub mod provider;
pub mod system_accent;

pub use glass_customizer::{
    GlassCustomizerPanel, GlassCustomizerPopover, GlassMaterialSettings, UiDensity,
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
