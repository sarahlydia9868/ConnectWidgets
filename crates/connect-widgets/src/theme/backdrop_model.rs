#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BackdropStyle {
    #[default]
    Ambient,
    Particles,
    Constellation,
    DotMatrix,
    WaveFlow,
    Meteor,
    Solid,
}

impl BackdropStyle {
    pub const ALL: [Self; 7] = [
        Self::Ambient,
        Self::Particles,
        Self::Constellation,
        Self::DotMatrix,
        Self::WaveFlow,
        Self::Meteor,
        Self::Solid,
    ];

    pub const fn as_id(self) -> &'static str {
        match self {
            Self::Ambient => "ambient",
            Self::Particles => "particles",
            Self::Constellation => "constellation",
            Self::DotMatrix => "dot-matrix",
            Self::WaveFlow => "wave-flow",
            Self::Meteor => "meteor",
            Self::Solid => "solid",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Ambient => "Ambient",
            Self::Particles => "Particles",
            Self::Constellation => "Constellation",
            Self::DotMatrix => "Dot Matrix",
            Self::WaveFlow => "Wave Flow",
            Self::Meteor => "Meteor",
            Self::Solid => "Solid",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id.trim() {
            "particles" => Self::Particles,
            "constellation" => Self::Constellation,
            "dot-matrix" => Self::DotMatrix,
            "wave-flow" => Self::WaveFlow,
            "meteor" => Self::Meteor,
            "solid" => Self::Solid,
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
    /// Whether interactive presets respond subtly to pointer movement.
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
