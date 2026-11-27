pub mod canvas;
pub mod collections;
pub mod datetime;
pub mod feedback;
pub mod icons;
pub mod input;
pub mod layout;
pub mod navigation;
pub mod overlays;
pub mod text;
pub mod theme;
pub mod timeline;

pub const CONNECT_WIDGETS_VERSION: &str = env!("CARGO_PKG_VERSION");

pub use canvas::*;
pub use collections::*;
pub use datetime::*;
pub use feedback::*;
pub use icons::{Icon, IconName};
pub use input::*;
pub use layout::*;
pub use navigation::*;
pub use overlays::*;
pub use text::*;
pub use timeline::*;
pub use theme::{
    compute_accent_palette, detect_system_accent_hex, detect_system_theme_mode,
    embedded_stylesheet, is_light_hex, normalize_hex, normalize_hex_with_fallback,
    parse_android_hex_token, parse_android_overlay_accent_hex, parse_css_color_to_hex,
    use_connect_theme, AccentPalette, AccentPreset, ConnectThemeContext, ConnectThemeProvider,
    GlassCustomizerPanel, GlassCustomizerPopover, GlassMaterialSettings, ThemeMode,
    ThemePreference, UiDensity, ACCENT_PRESETS, DEFAULT_ACCENT_HEX,
};
