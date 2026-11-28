use dioxus::prelude::*;

use super::backdrop_model::{BackdropStyle, MouseEffect};
use super::provider::ConnectThemeContext;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ThemeProfile {
    pub id: &'static str,
    pub label: &'static str,
    pub accent_hex: &'static str,
    pub opacity_pct: f64,
    pub blur_px: f64,
    pub radius_scale: f64,
    pub ambient_enabled: bool,
    pub style: BackdropStyle,
    pub mouse_effect: MouseEffect,
}

pub const THEME_PROFILES: [ThemeProfile; 6] = [
    ThemeProfile {
        id: "calm",
        label: "Calm",
        accent_hex: "#38bdf8",
        opacity_pct: 56.0,
        blur_px: 26.0,
        radius_scale: 1.0,
        ambient_enabled: true,
        style: BackdropStyle::Particles,
        mouse_effect: MouseEffect::Spotlight,
    },
    ThemeProfile {
        id: "aurora",
        label: "Aurora",
        accent_hex: "#10b981",
        opacity_pct: 50.0,
        blur_px: 28.0,
        radius_scale: 1.1,
        ambient_enabled: true,
        style: BackdropStyle::Aurora,
        mouse_effect: MouseEffect::Trail,
    },
    ThemeProfile {
        id: "winter",
        label: "Winter",
        accent_hex: "#60a5fa",
        opacity_pct: 54.0,
        blur_px: 26.0,
        radius_scale: 1.05,
        ambient_enabled: true,
        style: BackdropStyle::Snow,
        mouse_effect: MouseEffect::Snow,
    },
    ThemeProfile {
        id: "sakura",
        label: "Sakura",
        accent_hex: "#f472b6",
        opacity_pct: 58.0,
        blur_px: 24.0,
        radius_scale: 1.2,
        ambient_enabled: true,
        style: BackdropStyle::Petals,
        mouse_effect: MouseEffect::Bloom,
    },
    ThemeProfile {
        id: "ember",
        label: "Ember",
        accent_hex: "#f97316",
        opacity_pct: 54.0,
        blur_px: 26.0,
        radius_scale: 1.0,
        ambient_enabled: true,
        style: BackdropStyle::Embers,
        mouse_effect: MouseEffect::Embers,
    },
    ThemeProfile {
        id: "minimal",
        label: "Minimal",
        accent_hex: "#6366f1",
        opacity_pct: 72.0,
        blur_px: 20.0,
        radius_scale: 0.85,
        ambient_enabled: true,
        style: BackdropStyle::None,
        mouse_effect: MouseEffect::Spotlight,
    },
];

pub fn apply_theme_profile(theme: &mut ConnectThemeContext, p: &ThemeProfile) {
    theme.set_custom_accent(p.accent_hex);
    {
        let mut s = theme.surface.write();
        s.opacity_pct = p.opacity_pct;
        s.blur_px = p.blur_px;
        s.radius_scale = p.radius_scale;
    }
    {
        let mut b = theme.backdrop.write();
        b.ambient_enabled = p.ambient_enabled;
        b.style = p.style;
        b.mouse_reactive = true;
        b.mouse_effect = p.mouse_effect;
    }
}
