use std::f64::consts::PI;

use dioxus::prelude::*;

/// Computes a 180° semi-circular SVG arc path from left (`180°`) to `180° - fraction * 180°`.
pub fn compute_gauge_arc_path(fraction: f64, cx: f64, cy: f64, radius: f64) -> String {
    let f = fraction.clamp(0.0, 1.0);
    if f <= 0.002 {
        return String::new();
    }
    let sx = cx - radius;
    let sy = cy;
    let end_rad = PI * (1.0 - f);
    let ex = cx + radius * end_rad.cos();
    let ey = cy - radius * end_rad.sin();
    format!("M {sx:.2} {sy:.2} A {radius:.2} {radius:.2} 0 0 1 {ex:.2} {ey:.2}")
}

#[component]
pub fn GaugeMeter(
    label: String,
    value: f64,
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = String::new())] unit: String,
    #[props(default)] subtitle: Option<String>,
    #[props(default = 0.75)] warn_at_fraction: f64,
    #[props(default = 0.90)] crit_at_fraction: f64,
) -> Element {
    let span = (max - min).abs().max(1e-6);
    let frac = ((value - min) / span).clamp(0.0, 1.0);
    let track_d = compute_gauge_arc_path(1.0, 80.0, 74.0, 60.0);
    let fill_d = compute_gauge_arc_path(frac, 80.0, 74.0, 60.0);

    let stroke_color = if frac >= crit_at_fraction {
        "var(--cw-status-danger)"
    } else if frac >= warn_at_fraction {
        "var(--cw-status-warning)"
    } else {
        "var(--cw-accent-primary)"
    };

    rsx! {
        div {
            role: "meter",
            aria_label: "{label}",
            aria_valuemin: "{min}",
            aria_valuemax: "{max}",
            aria_valuenow: "{value:.1}",
            class: "cw-gauge-card",
            div {
                class: "cw-gauge-svg-wrap",
                svg {
                    "aria-label": "Semi-circular meter arc",
                    view_box: "0 0 160 86",
                    class: "cw-chart-svg",
                    path {
                        d: "{track_d}",
                        fill: "none",
                        stroke: "var(--cw-border-strong)",
                        stroke_width: "9",
                        stroke_linecap: "round",
                    }
                    if !fill_d.is_empty() {
                        path {
                            "pathLength": "1",
                            class: "cw-svg-line-draw",
                            d: "{fill_d}",
                            fill: "none",
                            stroke: "{stroke_color}",
                            stroke_width: "9",
                            stroke_linecap: "round",
                        }
                    }
                }
                div {
                    class: "cw-gauge-readout",
                    span {
                        class: "cw-mono cw-text-fg cw-tabular",
                        style: "font-size:18px;font-weight:800;",
                        "{value:.1}{unit}"
                    }
                }
            }
            div {
                style: "text-align:center;",
                div { class: "cw-text-xs cw-text-fg", style: "font-weight:700;", "{label}" }
                if let Some(sub) = subtitle {
                    div { class: "cw-text-xs cw-text-muted", "{sub}" }
                }
            }
        }
    }
}
