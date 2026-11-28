use super::appearance::{SurfaceSettings, UiDensity, ViewTransition};
use super::backdrop_model::{BackdropSettings, BackdropStyle, MouseEffect};
use super::palette::{normalize_hex, ThemePreference, DEFAULT_ACCENT_HEX};

#[derive(Clone, PartialEq, Debug)]
pub struct PersistedThemeConfig {
    pub mode_preference: ThemePreference,
    pub auto_accent: bool,
    pub accent_hex: String,
    pub reduced_motion: bool,
    pub surface: SurfaceSettings,
    pub backdrop: BackdropSettings,
}

impl Default for PersistedThemeConfig {
    fn default() -> Self {
        Self {
            mode_preference: ThemePreference::Auto,
            auto_accent: true,
            accent_hex: DEFAULT_ACCENT_HEX.to_string(),
            reduced_motion: false,
            surface: SurfaceSettings::default(),
            backdrop: BackdropSettings::default(),
        }
    }
}

impl PersistedThemeConfig {
    pub fn to_kv_string(&self) -> String {
        format!(
            "mode_preference={}\n\
             auto_accent={}\n\
             accent_hex={}\n\
             reduced_motion={}\n\
             opacity_pct={:.1}\n\
             blur_px={:.1}\n\
             radius_scale={:.2}\n\
             density={}\n\
             view_transition={}\n\
             backdrop_ambient={}\n\
             backdrop_style={}\n\
             backdrop_mouse_effect={}\n\
             backdrop_intensity={:.0}\n\
             backdrop_speed={:.0}\n\
             backdrop_mouse={}\n\
             backdrop_pause_blur={}\n",
            self.mode_preference.as_str(),
            self.auto_accent,
            normalize_hex(&self.accent_hex),
            self.reduced_motion,
            self.surface.opacity_pct,
            self.surface.blur_px,
            self.surface.radius_scale,
            self.surface.density.as_str(),
            self.surface.transition.as_id(),
            self.backdrop.ambient_enabled,
            self.backdrop.style.as_id(),
            self.backdrop.mouse_effect.as_id(),
            self.backdrop.intensity_pct,
            self.backdrop.speed_pct,
            self.backdrop.mouse_reactive,
            self.backdrop.pause_on_blur,
        )
    }

    pub fn from_kv_str(raw: &str) -> Option<Self> {
        let mut cfg = Self::default();
        let mut parsed_any = false;
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((k, v)) = trimmed.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            match key {
                "mode_preference" => {
                    cfg.mode_preference = ThemePreference::from_id(val);
                    parsed_any = true;
                }
                "auto_accent" => {
                    cfg.auto_accent = val == "true";
                    parsed_any = true;
                }
                "accent_hex" => {
                    cfg.accent_hex = normalize_hex(val);
                    parsed_any = true;
                }
                "reduced_motion" => {
                    cfg.reduced_motion = val == "true";
                    parsed_any = true;
                }
                "opacity_pct" => {
                    if let Ok(n) = val.parse::<f64>() {
                        cfg.surface.opacity_pct = n.clamp(25.0, 92.0);
                        parsed_any = true;
                    }
                }
                "blur_px" => {
                    if let Ok(n) = val.parse::<f64>() {
                        cfg.surface.blur_px = n.clamp(6.0, 44.0);
                        parsed_any = true;
                    }
                }
                "radius_scale" => {
                    if let Ok(n) = val.parse::<f64>() {
                        cfg.surface.radius_scale = n.clamp(0.5, 1.5);
                        parsed_any = true;
                    }
                }
                "density" => {
                    cfg.surface.density = if val == "compact" {
                        UiDensity::Compact
                    } else {
                        UiDensity::Comfortable
                    };
                    parsed_any = true;
                }
                "view_transition" => {
                    cfg.surface.transition = ViewTransition::from_id(val);
                    parsed_any = true;
                }
                "backdrop_ambient" => {
                    cfg.backdrop.ambient_enabled = val == "true";
                    parsed_any = true;
                }
                "backdrop_style" => {
                    cfg.backdrop.style = BackdropStyle::from_id(val);
                    parsed_any = true;
                }
                "backdrop_mouse_effect" => {
                    cfg.backdrop.mouse_effect = MouseEffect::from_id(val);
                    parsed_any = true;
                }
                "backdrop_intensity" => {
                    if let Ok(n) = val.parse::<f64>() {
                        cfg.backdrop.intensity_pct = n.clamp(10.0, 100.0);
                        parsed_any = true;
                    }
                }
                "backdrop_speed" => {
                    if let Ok(n) = val.parse::<f64>() {
                        cfg.backdrop.speed_pct = n.clamp(20.0, 200.0);
                        parsed_any = true;
                    }
                }
                "backdrop_mouse" => {
                    cfg.backdrop.mouse_reactive = val == "true";
                    parsed_any = true;
                }
                "backdrop_pause_blur" => {
                    cfg.backdrop.pause_on_blur = val == "true";
                    parsed_any = true;
                }
                _ => {}
            }
        }
        parsed_any.then_some(cfg)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PersistedWindowState {
    pub width: f64,
    pub height: f64,
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub maximized: bool,
}

impl Default for PersistedWindowState {
    fn default() -> Self {
        Self {
            width: 1380.0,
            height: 880.0,
            x: None,
            y: None,
            maximized: false,
        }
    }
}

impl PersistedWindowState {
    pub fn to_kv_string(self) -> String {
        let mut out = format!(
            "width={:.0}\nheight={:.0}\nmaximized={}\n",
            self.width.clamp(360.0, 7680.0),
            self.height.clamp(520.0, 4320.0),
            self.maximized,
        );
        if let (Some(px), Some(py)) = (self.x, self.y) {
            out.push_str(&format!("x={px}\ny={py}\n"));
        }
        out
    }

    pub fn from_kv_str(raw: &str) -> Option<Self> {
        let mut st = Self::default();
        let mut parsed_any = false;
        let mut px: Option<i32> = None;
        let mut py: Option<i32> = None;
        for line in raw.lines() {
            let Some((k, v)) = line.trim().split_once('=') else {
                continue;
            };
            match k.trim() {
                "width" => {
                    if let Ok(w) = v.trim().parse::<f64>() {
                        st.width = w.clamp(360.0, 7680.0);
                        parsed_any = true;
                    }
                }
                "height" => {
                    if let Ok(h) = v.trim().parse::<f64>() {
                        st.height = h.clamp(520.0, 4320.0);
                        parsed_any = true;
                    }
                }
                "maximized" => {
                    st.maximized = v.trim() == "true";
                    parsed_any = true;
                }
                "x" => {
                    if let Ok(val) = v.trim().parse::<i32>() {
                        if (-8000..=16000).contains(&val) {
                            px = Some(val);
                        }
                    }
                }
                "y" => {
                    if let Ok(val) = v.trim().parse::<i32>() {
                        if (-4000..=12000).contains(&val) {
                            py = Some(val);
                        }
                    }
                }
                _ => {}
            }
        }
        if let (Some(x), Some(y)) = (px, py) {
            st.x = Some(x);
            st.y = Some(y);
        }
        parsed_any.then_some(st)
    }
}

fn sanitize_key(key: &str) -> String {
    let s: String = key
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if s.is_empty() {
        "default".to_string()
    } else {
        s
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn resolve_config_file(prefix: &str, key: &str) -> Option<std::path::PathBuf> {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(|h| std::path::PathBuf::from(h).join(".config"))
        })?;
    Some(
        base.join("connect-widgets")
            .join(format!("{prefix}_{}.conf", sanitize_key(key))),
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn read_raw_slot(prefix: &str, key: &str) -> Option<String> {
    let path = resolve_config_file(prefix, key)?;
    std::fs::read_to_string(path).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn write_raw_slot(prefix: &str, key: &str, content: &str) {
    let Some(path) = resolve_config_file(prefix, key) else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, content);
}

#[cfg(all(target_arch = "wasm32", feature = "web"))]
fn read_raw_slot(prefix: &str, key: &str) -> Option<String> {
    let storage = web_sys::window()?.local_storage().ok()??;
    storage
        .get_item(&format!("cw_{prefix}_{}", sanitize_key(key)))
        .ok()
        .flatten()
}

#[cfg(all(target_arch = "wasm32", feature = "web"))]
fn write_raw_slot(prefix: &str, key: &str, content: &str) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item(&format!("cw_{prefix}_{}", sanitize_key(key)), content);
    }
}

#[cfg(all(target_arch = "wasm32", not(feature = "web")))]
fn read_raw_slot(_prefix: &str, _key: &str) -> Option<String> {
    None
}

#[cfg(all(target_arch = "wasm32", not(feature = "web")))]
fn write_raw_slot(_prefix: &str, _key: &str, _content: &str) {}

pub fn load_theme_config(key: &str) -> Option<PersistedThemeConfig> {
    let raw = read_raw_slot("theme", key)?;
    PersistedThemeConfig::from_kv_str(&raw)
}

pub fn save_theme_config(key: &str, cfg: &PersistedThemeConfig) {
    write_raw_slot("theme", key, &cfg.to_kv_string());
}

pub fn load_window_state(key: &str) -> Option<PersistedWindowState> {
    let raw = read_raw_slot("window", key)?;
    PersistedWindowState::from_kv_str(&raw)
}

pub fn save_window_state(key: &str, state: &PersistedWindowState) {
    write_raw_slot("window", key, &state.to_kv_string());
}
