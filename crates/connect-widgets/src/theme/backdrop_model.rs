#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BackdropStyle {
    None,
    #[default]
    Particles,
    Stars,
    Snow,
    Fireflies,
    Bokeh,
    Bubbles,
    Petals,
    Aurora,
    Constellation,
    Meteors,
    Rain,
    Embers,
    Prism,
}

impl BackdropStyle {
    pub const ALL: [Self; 14] = [
        Self::None,
        Self::Particles,
        Self::Stars,
        Self::Snow,
        Self::Fireflies,
        Self::Bokeh,
        Self::Bubbles,
        Self::Petals,
        Self::Aurora,
        Self::Constellation,
        Self::Meteors,
        Self::Rain,
        Self::Embers,
        Self::Prism,
    ];

    pub const fn as_id(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Particles => "particles",
            Self::Stars => "stars",
            Self::Snow => "snow",
            Self::Fireflies => "fireflies",
            Self::Bokeh => "bokeh",
            Self::Bubbles => "bubbles",
            Self::Petals => "petals",
            Self::Aurora => "aurora",
            Self::Constellation => "constellation",
            Self::Meteors => "meteors",
            Self::Rain => "rain",
            Self::Embers => "embers",
            Self::Prism => "prism",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Particles => "Particles",
            Self::Stars => "Stars",
            Self::Snow => "Snow",
            Self::Fireflies => "Fireflies",
            Self::Bokeh => "Bokeh",
            Self::Bubbles => "Bubbles",
            Self::Petals => "Petals",
            Self::Aurora => "Aurora",
            Self::Constellation => "Constellation",
            Self::Meteors => "Meteors",
            Self::Rain => "Rain",
            Self::Embers => "Embers",
            Self::Prism => "Prism",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id.trim() {
            "none" | "off" | "ambient" => Self::None,
            "particles" => Self::Particles,
            "stars" => Self::Stars,
            "snow" => Self::Snow,
            "fireflies" => Self::Fireflies,
            "bokeh" => Self::Bokeh,
            "bubbles" => Self::Bubbles,
            "petals" => Self::Petals,
            "aurora" => Self::Aurora,
            "constellation" => Self::Constellation,
            "meteors" => Self::Meteors,
            "rain" => Self::Rain,
            "embers" => Self::Embers,
            "prism" => Self::Prism,
            _ => Self::Particles,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MouseEffect {
    #[default]
    Spotlight,
    Trail,
    Ripples,
    Sparkles,
    Snow,
    Petals,
    Bubbles,
    Embers,
    Orbit,
    Swarm,
    Vortex,
    Bloom,
    Halo,
    Field,
}

impl MouseEffect {
    pub const ALL: [Self; 14] = [
        Self::Spotlight,
        Self::Trail,
        Self::Ripples,
        Self::Sparkles,
        Self::Snow,
        Self::Petals,
        Self::Bubbles,
        Self::Embers,
        Self::Orbit,
        Self::Swarm,
        Self::Vortex,
        Self::Bloom,
        Self::Halo,
        Self::Field,
    ];

    pub const fn as_id(self) -> &'static str {
        match self {
            Self::Spotlight => "spotlight",
            Self::Trail => "trail",
            Self::Ripples => "ripples",
            Self::Sparkles => "sparkles",
            Self::Snow => "snow",
            Self::Petals => "petals",
            Self::Bubbles => "bubbles",
            Self::Embers => "embers",
            Self::Orbit => "orbit",
            Self::Swarm => "swarm",
            Self::Vortex => "vortex",
            Self::Bloom => "bloom",
            Self::Halo => "halo",
            Self::Field => "field",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Spotlight => "Spotlight",
            Self::Trail => "Trail",
            Self::Ripples => "Ripples",
            Self::Sparkles => "Sparkles",
            Self::Snow => "Snow",
            Self::Petals => "Petals",
            Self::Bubbles => "Bubbles",
            Self::Embers => "Embers",
            Self::Orbit => "Orbit",
            Self::Swarm => "Swarm",
            Self::Vortex => "Vortex",
            Self::Bloom => "Bloom",
            Self::Halo => "Halo",
            Self::Field => "Field",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id.trim() {
            "spotlight" | "glow" => Self::Spotlight,
            "trail" => Self::Trail,
            "ripples" | "ripple" => Self::Ripples,
            "sparkles" | "sparkle" => Self::Sparkles,
            "snow" => Self::Snow,
            "petals" | "petal" => Self::Petals,
            "bubbles" | "bubble" => Self::Bubbles,
            "embers" | "ember" => Self::Embers,
            "orbit" => Self::Orbit,
            "swarm" | "boids" => Self::Swarm,
            "vortex" | "spiral" => Self::Vortex,
            "bloom" | "blossom" => Self::Bloom,
            "halo" | "ring" => Self::Halo,
            "field" | "repel" => Self::Field,
            _ => Self::Spotlight,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct BackdropSettings {
    /// Whether the drifting radial ambient layer is active.
    pub ambient_enabled: bool,
    /// Active Canvas2D scene layer (`BackdropStyle::None` disables scene particles).
    pub style: BackdropStyle,
    /// Active pointer hover animation when `mouse_reactive` is enabled.
    pub mouse_effect: MouseEffect,
    /// Visual intensity percentage (`10.0..=100.0`).
    pub intensity_pct: f64,
    /// Animation speed percentage (`20.0..=200.0`).
    pub speed_pct: f64,
    /// Whether active layers respond to pointer movement.
    pub mouse_reactive: bool,
    /// Whether canvas animation automatically pauses when the window loses focus.
    pub pause_on_blur: bool,
}

impl Default for BackdropSettings {
    fn default() -> Self {
        Self {
            ambient_enabled: true,
            style: BackdropStyle::Particles,
            mouse_effect: MouseEffect::Spotlight,
            intensity_pct: 78.0,
            speed_pct: 100.0,
            mouse_reactive: true,
            pause_on_blur: true,
        }
    }
}

impl BackdropSettings {
    pub fn normalized(self) -> Self {
        Self {
            ambient_enabled: self.ambient_enabled,
            style: self.style,
            mouse_effect: self.mouse_effect,
            intensity_pct: self.intensity_pct.clamp(10.0, 100.0),
            speed_pct: self.speed_pct.clamp(20.0, 200.0),
            mouse_reactive: self.mouse_reactive,
            pause_on_blur: self.pause_on_blur,
        }
    }
}
