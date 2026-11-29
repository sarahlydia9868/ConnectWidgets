use crate::theme::normalize_hex_with_fallback;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum GradientKind {
    #[default]
    Linear,
    Radial,
}

impl GradientKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Radial => "radial",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct GradientStop {
    pub id: String,
    pub offset_pct: f64,
    pub hex: String,
}

impl GradientStop {
    pub fn new(id: impl Into<String>, offset_pct: f64, hex: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            offset_pct: offset_pct.clamp(0.0, 100.0),
            hex: normalize_hex_with_fallback(&hex.into(), "#38bdf8"),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct GradientSpec {
    pub kind: GradientKind,
    pub angle_deg: f64,
    pub stops: Vec<GradientStop>,
}

impl Default for GradientSpec {
    fn default() -> Self {
        Self {
            kind: GradientKind::Linear,
            angle_deg: 135.0,
            stops: vec![
                GradientStop::new("s1", 0.0, "#38bdf8"),
                GradientStop::new("s2", 52.0, "#6366f1"),
                GradientStop::new("s3", 100.0, "#ec4899"),
            ],
        }
    }
}

fn hex_rgb(hex: &str) -> [u8; 3] {
    let n = normalize_hex_with_fallback(hex, "#38bdf8");
    let b = &n[1..];
    [
        u8::from_str_radix(&b[0..2], 16).unwrap_or(56),
        u8::from_str_radix(&b[2..4], 16).unwrap_or(189),
        u8::from_str_radix(&b[4..6], 16).unwrap_or(248),
    ]
}

impl GradientSpec {
    pub fn sorted_stops(&self) -> Vec<GradientStop> {
        let mut s = self.stops.clone();
        s.sort_by(|a, b| {
            a.offset_pct
                .partial_cmp(&b.offset_pct)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        s
    }

    pub fn to_css_background(&self) -> String {
        let sorted = self.sorted_stops();
        if sorted.is_empty() {
            return "linear-gradient(90deg, #38bdf8 0%, #6366f1 100%)".to_string();
        }
        let stop_list: String = sorted
            .iter()
            .map(|st| format!("{} {:.1}%", st.hex, st.offset_pct))
            .collect::<Vec<_>>()
            .join(", ");
        match self.kind {
            GradientKind::Linear => {
                format!("linear-gradient({:.0}deg, {stop_list})", self.angle_deg)
            }
            GradientKind::Radial => format!("radial-gradient(circle, {stop_list})"),
        }
    }

    pub fn to_linear_bar_css(&self) -> String {
        let sorted = self.sorted_stops();
        if sorted.is_empty() {
            return "linear-gradient(90deg, #38bdf8 0%, #6366f1 100%)".to_string();
        }
        let stop_list: String = sorted
            .iter()
            .map(|st| format!("{} {:.1}%", st.hex, st.offset_pct))
            .collect::<Vec<_>>()
            .join(", ");
        format!("linear-gradient(90deg, {stop_list})")
    }

    pub fn sample_hex_at(&self, pct: f64) -> String {
        let sorted = self.sorted_stops();
        if sorted.is_empty() {
            return "#38bdf8".to_string();
        }
        let p = pct.clamp(0.0, 100.0);
        if p <= sorted[0].offset_pct {
            return sorted[0].hex.clone();
        }
        let last = &sorted[sorted.len() - 1];
        if p >= last.offset_pct {
            return last.hex.clone();
        }
        for pair in sorted.windows(2) {
            let a = &pair[0];
            let b = &pair[1];
            if p >= a.offset_pct && p <= b.offset_pct {
                let span = (b.offset_pct - a.offset_pct).max(0.001);
                let t = ((p - a.offset_pct) / span).clamp(0.0, 1.0);
                let ca = hex_rgb(&a.hex);
                let cb = hex_rgb(&b.hex);
                let mix = |u: u8, v: u8| -> u8 {
                    (f64::from(u) + (f64::from(v) - f64::from(u)) * t)
                        .round()
                        .clamp(0.0, 255.0) as u8
                };
                return format!(
                    "#{:02x}{:02x}{:02x}",
                    mix(ca[0], cb[0]),
                    mix(ca[1], cb[1]),
                    mix(ca[2], cb[2])
                );
            }
        }
        last.hex.clone()
    }
}
