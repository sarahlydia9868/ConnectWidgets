#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    pub const fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ThemePreference {
    #[default]
    Dark,
    Light,
    Auto,
}

impl ThemePreference {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::Auto => "auto",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id {
            "light" => Self::Light,
            "auto" => Self::Auto,
            _ => Self::Dark,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AccentPreset {
    pub id: &'static str,
    pub name: &'static str,
    pub hex: &'static str,
}

pub const DEFAULT_ACCENT_HEX: &str = "#c97b63";

pub const ACCENT_PRESETS: [AccentPreset; 15] = [
    AccentPreset { id: "terracotta", name: "Terracotta", hex: "#c97b63" },
    AccentPreset { id: "indigo", name: "Indigo", hex: "#6366f1" },
    AccentPreset { id: "blue", name: "Fluent Blue", hex: "#3b82f6" },
    AccentPreset { id: "sky", name: "Sky", hex: "#0ea5e9" },
    AccentPreset { id: "cyan", name: "Cyan", hex: "#06b6d4" },
    AccentPreset { id: "teal", name: "Teal", hex: "#14b8a6" },
    AccentPreset { id: "emerald", name: "Emerald", hex: "#10b981" },
    AccentPreset { id: "sage", name: "Sage", hex: "#84cc16" },
    AccentPreset { id: "gold", name: "Gold", hex: "#eab308" },
    AccentPreset { id: "amber", name: "Amber", hex: "#e67e22" },
    AccentPreset { id: "coral", name: "Coral", hex: "#f97316" },
    AccentPreset { id: "crimson", name: "Crimson", hex: "#ef4444" },
    AccentPreset { id: "rose", name: "Rose", hex: "#f43f5e" },
    AccentPreset { id: "orchid", name: "Orchid", hex: "#d946ef" },
    AccentPreset { id: "violet", name: "Violet", hex: "#8b5cf6" },
];

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AccentPalette {
    pub primary: String,
    pub on_primary: String,
    pub light: String,
    pub soft: String,
    pub dark: String,
    pub border: String,
    pub hover_top: String,
    pub hover_bottom: String,
    pub rgb: String,
    pub light_rgb: String,
    pub soft_rgb: String,
    pub dark_rgb: String,
    pub border_rgb: String,
    pub hover_top_rgb: String,
    pub hover_bottom_rgb: String,
    pub glow: String,
}

impl AccentPalette {
    pub fn to_inline_css_vars(&self) -> String {
        format!(
            "--cw-accent-primary:{};--cw-on-accent:{};--cw-accent-light:{};--cw-accent-soft:{};--cw-accent-dark:{};\
             --cw-accent-border:{};--cw-accent-hover-top:{};--cw-accent-hover-bottom:{};\
             --cw-accent-rgb:{};--cw-accent-light-rgb:{};--cw-accent-soft-rgb:{};\
             --cw-accent-dark-rgb:{};--cw-accent-border-rgb:{};--cw-accent-hover-top-rgb:{};\
             --cw-accent-hover-bottom-rgb:{};--cw-accent-glow:{};",
            self.primary,
            self.on_primary,
            self.light,
            self.soft,
            self.dark,
            self.border,
            self.hover_top,
            self.hover_bottom,
            self.rgb,
            self.light_rgb,
            self.soft_rgb,
            self.dark_rgb,
            self.border_rgb,
            self.hover_top_rgb,
            self.hover_bottom_rgb,
            self.glow
        )
    }
}

pub fn normalize_hex(input: &str) -> String {
    normalize_hex_with_fallback(input, DEFAULT_ACCENT_HEX)
}

pub fn normalize_hex_with_fallback(input: &str, fallback: &str) -> String {
    let trimmed = input.trim().trim_start_matches('#');
    if trimmed.len() == 6 && trimmed.chars().all(|c| c.is_ascii_hexdigit()) {
        format!("#{}", trimmed.to_ascii_lowercase())
    } else {
        fallback.to_string()
    }
}

pub fn is_light_hex(hex: &str) -> bool {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() != 6 || !clean.chars().all(|c| c.is_ascii_hexdigit()) {
        return false;
    }
    let r = u8::from_str_radix(&clean[0..2], 16).unwrap_or(0) as f32;
    let g = u8::from_str_radix(&clean[2..4], 16).unwrap_or(0) as f32;
    let b = u8::from_str_radix(&clean[4..6], 16).unwrap_or(0) as f32;
    (0.299 * r + 0.587 * g + 0.114 * b) / 255.0 > 0.68
}

fn hex_to_tuple(hex: &str) -> [u8; 3] {
    let normalized = normalize_hex(hex);
    let clean = &normalized[1..];
    [
        u8::from_str_radix(&clean[0..2], 16).unwrap_or(201),
        u8::from_str_radix(&clean[2..4], 16).unwrap_or(123),
        u8::from_str_radix(&clean[4..6], 16).unwrap_or(99),
    ]
}

fn tuple_to_hex(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

fn mix_rgb(base: [u8; 3], target: [u8; 3], ratio: f32) -> [u8; 3] {
    let blend = |b: u8, t: u8| -> u8 {
        let v = f32::from(b) + (f32::from(t) - f32::from(b)) * ratio;
        v.round().clamp(0.0, 255.0) as u8
    };
    [
        blend(base[0], target[0]),
        blend(base[1], target[1]),
        blend(base[2], target[2]),
    ]
}

fn fmt_rgb(t: [u8; 3]) -> String {
    format!("{}, {}, {}", t[0], t[1], t[2])
}

pub fn compute_accent_palette(raw_hex: &str) -> AccentPalette {
    let hex = normalize_hex(raw_hex);
    let base = hex_to_tuple(&hex);
    let white = [255, 255, 255];
    let black = [0, 0, 0];

    let light = mix_rgb(base, white, 0.28);
    let soft = mix_rgb(base, white, 0.52);
    let dark = mix_rgb(base, black, 0.14);
    let border = mix_rgb(base, white, 0.14);
    let hover_top = mix_rgb(base, white, 0.24);
    let hover_bottom = mix_rgb(base, black, 0.08);
    let rgb = fmt_rgb(base);
    let on_primary = if is_light_hex(&hex) {
        "#0f172a".to_string()
    } else {
        "#ffffff".to_string()
    };

    AccentPalette {
        primary: hex,
        on_primary,
        light: tuple_to_hex(light),
        soft: tuple_to_hex(soft),
        dark: tuple_to_hex(dark),
        border: tuple_to_hex(border),
        hover_top: tuple_to_hex(hover_top),
        hover_bottom: tuple_to_hex(hover_bottom),
        glow: format!("rgba({rgb}, 0.38)"),
        rgb,
        light_rgb: fmt_rgb(light),
        soft_rgb: fmt_rgb(soft),
        dark_rgb: fmt_rgb(dark),
        border_rgb: fmt_rgb(border),
        hover_top_rgb: fmt_rgb(hover_top),
        hover_bottom_rgb: fmt_rgb(hover_bottom),
    }
}
