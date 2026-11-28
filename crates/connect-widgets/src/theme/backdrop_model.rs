#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BackdropStyle {
    #[default]
    Ambient,
    Particles,
    Stars,
    Snow,
    Fireflies,
    Bokeh,
    Bubbles,
    Petals,
}

impl BackdropStyle {
    pub const ALL: [Self; 8] = [
        Self::Ambient,
        Self::Particles,
        Self::Stars,
        Self::Snow,
        Self::Fireflies,
        Self::Bokeh,
        Self::Bubbles,
        Self::Petals,
    ];

    pub const fn as_id(self) -> &'static str {
        match self {
            Self::Ambient => "ambient",
            Self::Particles => "particles",
            Self::Stars => "stars",
            Self::Snow => "snow",
            Self::Fireflies => "fireflies",
            Self::Bokeh => "bokeh",
            Self::Bubbles => "bubbles",
            Self::Petals => "petals",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Ambient => "Ambient",
            Self::Particles => "Particles",
            Self::Stars => "Stars",
            Self::Snow => "Snow",
            Self::Fireflies => "Fireflies",
            Self::Bokeh => "Bokeh",
            Self::Bubbles => "Bubbles",
            Self::Petals => "Petals",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id.trim() {
            "particles" => Self::Particles,
            "stars" => Self::Stars,
            "snow" => Self::Snow,
            "fireflies" => Self::Fireflies,
            "bokeh" => Self::Bokeh,
            "bubbles" => Self::Bubbles,
            "petals" => Self::Petals,
            _ => Self::Ambient,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct BackdropSettings {
    pub style: BackdropStyle,
    /// Visual intensity percentage (`10.0..=100.0`).
    pub intensity_pct: f64,
    /// Animation speed percentage (`20.0..=200.0`).
    pub speed_pct: f64,
    /// Whether presets respond subtly to pointer movement.
    pub mouse_reactive: bool,
}

impl Default for BackdropSettings {
    fn default() -> Self {
        Self {
            style: BackdropStyle::Ambient,
            intensity_pct: 65.0,
            speed_pct: 100.0,
            mouse_reactive: true,
        }
    }
}

impl BackdropSettings {
    pub fn normalized(self) -> Self {
        Self {
            style: self.style,
            intensity_pct: self.intensity_pct.clamp(10.0, 100.0),
            speed_pct: self.speed_pct.clamp(20.0, 200.0),
            mouse_reactive: self.mouse_reactive,
        }
    }
}
