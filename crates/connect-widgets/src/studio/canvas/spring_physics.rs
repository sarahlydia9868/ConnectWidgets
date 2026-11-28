use std::f64::consts::PI;

use dioxus::prelude::*;

use crate::inputs::{Button, ButtonVariant, ControlSize, Slider};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringConfig {
    pub stiffness: f64,
    pub damping: f64,
    pub mass: f64,
}

impl Default for SpringConfig {
    fn default() -> Self {
        Self {
            stiffness: 220.0,
            damping: 16.0,
            mass: 1.0,
        }
    }
}

impl SpringConfig {
    pub fn new(stiffness: f64, damping: f64, mass: f64) -> Self {
        Self {
            stiffness: stiffness.clamp(10.0, 900.0),
            damping: damping.clamp(1.0, 120.0),
            mass: mass.clamp(0.1, 10.0),
        }
    }

    pub fn damping_ratio(self) -> f64 {
        let k = self.stiffness.max(1.0);
        let m = self.mass.max(0.05);
        self.damping / (2.0 * (k * m).sqrt())
    }

    pub fn regime_label(self) -> &'static str {
        let z = self.damping_ratio();
        if (z - 1.0).abs() <= 0.03 {
            "Critically Damped"
        } else if z < 1.0 {
            "Underdamped"
        } else {
            "Overdamped"
        }
    }
}

/// Analytical step response `x(t)` from `0.0` toward `1.0` for a damped harmonic spring.
pub fn evaluate_spring_response(cfg: SpringConfig, t_sec: f64) -> f64 {
    if t_sec <= 0.0 {
        return 0.0;
    }
    let k = cfg.stiffness.max(1.0);
    let m = cfg.mass.max(0.05);
    let c = cfg.damping.max(0.0);
    let omega0 = (k / m).sqrt();
    let zeta = c / (2.0 * (k * m).sqrt());

    if zeta < 1.0 - 1e-5 {
        let s = (1.0 - zeta * zeta).sqrt();
        let omega_d = omega0 * s;
        let env = (-zeta * omega0 * t_sec).exp();
        1.0 - env * ((omega_d * t_sec).cos() + (zeta / s) * (omega_d * t_sec).sin())
    } else if zeta <= 1.0 + 1e-5 {
        let env = (-omega0 * t_sec).exp();
        1.0 - env * (1.0 + omega0 * t_sec)
    } else {
        let s = (zeta * zeta - 1.0).sqrt();
        let r1 = omega0 * (zeta - s);
        let r2 = omega0 * (zeta + s);
        let denom = (r2 - r1).max(1e-9);
        1.0 - (r2 * (-r1 * t_sec).exp() - r1 * (-r2 * t_sec).exp()) / denom
    }
}

/// Estimates 0.5%-band settling duration in milliseconds (up to 3000 ms).
pub fn estimate_spring_settling_ms(cfg: SpringConfig) -> u32 {
    let mut last_unsettled_ms = 0_u32;
    for step in 0..=300 {
        let ms = step * 10;
        let val = evaluate_spring_response(cfg, (ms as f64) / 1000.0);
        if (val - 1.0).abs() > 0.005 {
            last_unsettled_ms = ms;
        }
    }
    (last_unsettled_ms + 10).min(3000)
}

/// Synthesizes an SVG `<path d="...">` curve for the spring response over `duration_sec`.
pub fn build_spring_svg_path(
    cfg: SpringConfig,
    duration_sec: f64,
    width: f64,
    height: f64,
) -> String {
    let dur = duration_sec.max(0.2);
    let pad_x = 12.0;
    let usable_w = (width - pad_x * 2.0).max(20.0);
    // Map y in [-0.15, 1.45] into [height - 10, 10]
    let map_y = |v: f64| -> f64 {
        let norm = ((v + 0.15) / 1.60).clamp(0.0, 1.0);
        (height - 10.0) - norm * (height - 20.0)
    };
    let samples = 72_usize;
    let mut d = String::new();
    for i in 0..=samples {
        let frac = (i as f64) / (samples as f64);
        let x = pad_x + frac * usable_w;
        let y = map_y(evaluate_spring_response(cfg, frac * dur));
        if i == 0 {
            d.push_str(&format!("M {x:.1} {y:.1}"));
        } else {
            d.push_str(&format!(" L {x:.1} {y:.1}"));
        }
    }
    d
}

#[component]
pub fn SpringPhysicsPlayground(
    #[props(default)] config: SpringConfig,
    #[props(default)] on_change: Option<EventHandler<SpringConfig>>,
    #[props(default)] class: String,
) -> Element {
    let mut scrub_t = use_signal(|| 0.36_f64);
    let duration_sec = 1.4_f64;
    let svg_w = 460.0_f64;
    let svg_h = 136.0_f64;

    let path_d = build_spring_svg_path(config, duration_sec, svg_w, svg_h);
    let eq_y = (svg_h - 10.0) - ((1.0 + 0.15) / 1.60) * (svg_h - 20.0);
    let cur_t = scrub_t();
    let cur_val = evaluate_spring_response(config, cur_t);
    let dot_x = 12.0 + (cur_t / duration_sec).clamp(0.0, 1.0) * (svg_w - 24.0);
    let dot_y = (svg_h - 10.0) - ((cur_val + 0.15) / 1.60).clamp(0.0, 1.0) * (svg_h - 20.0);
    let puck_pct = (cur_val * 72.0).clamp(0.0, 92.0);
    let puck_style = format!("transform:translateX({puck_pct:.1}px);");

    let zeta = config.damping_ratio();
    let settle_ms = estimate_spring_settling_ms(config);
    let badge_text = format!(
        "{} · ζ={zeta:.2} · ~{settle_ms} ms",
        config.regime_label()
    );
    let k_lbl = format!("{:.0}", config.stiffness);
    let c_lbl = format!("{:.1}", config.damping);
    let m_lbl = format!("{:.1}", config.mass);
    let t_lbl = format!("{cur_t:.2}s ({cur_val:.2}×)");

    let presets: [(&str, SpringConfig); 4] = [
        ("Snappy", SpringConfig::new(320.0, 22.0, 1.0)),
        ("Bouncy", SpringConfig::new(260.0, 9.5, 1.0)),
        ("Critical", SpringConfig::new(200.0, 28.3, 1.0)),
        ("Gentle", SpringConfig::new(110.0, 18.0, 1.3)),
    ];

    rsx! {
        div {
            class: "cw-spring-card {class}",
            div {
                class: "cw-row-between cw-row-wrap",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Spring Harmonic Oscillator" }
                span { class: "cw-mono cw-text-xs cw-text-muted", "{badge_text}" }
            }
            div {
                class: "cw-row-wrap",
                style: "gap:6px;",
                for (name, preset_cfg) in presets {
                    Button {
                        key: "{name}",
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        onclick: move |_| {
                            if let Some(cb) = &on_change {
                                cb.call(preset_cfg);
                            }
                        },
                        "{name}"
                    }
                }
            }
            svg {
                width: "100%",
                height: "{svg_h}",
                view_box: "0 0 {svg_w} {svg_h}",
                role: "img",
                "aria-label": "Damped harmonic spring step response graph",
                line {
                    x1: "12",
                    y1: "{eq_y:.1}",
                    x2: "448",
                    y2: "{eq_y:.1}",
                    stroke: "rgba(127, 134, 156, 0.35)",
                    stroke_width: "1",
                    stroke_dasharray: "4 4",
                }
                path {
                    d: "{path_d}",
                    fill: "none",
                    stroke: "var(--cw-accent-primary)",
                    stroke_width: "2.4",
                    stroke_linecap: "round",
                }
                circle {
                    cx: "{dot_x:.1}",
                    cy: "{dot_y:.1}",
                    r: "5",
                    fill: "var(--cw-accent-primary)",
                    stroke: "#ffffff",
                    stroke_width: "1.5",
                }
            }
            div {
                class: "cw-spring-stage",
                div {
                    class: "cw-spring-puck",
                    style: "{puck_style}",
                }
            }
            div {
                class: "cw-grid-2",
                Slider {
                    label: Some("Stiffness (k)".to_string()),
                    value_label: Some(k_lbl),
                    min: 20.0,
                    max: 600.0,
                    value: config.stiffness,
                    on_change: move |v| {
                        if let Some(cb) = &on_change {
                            cb.call(SpringConfig::new(v, config.damping, config.mass));
                        }
                    },
                }
                Slider {
                    label: Some("Damping (c)".to_string()),
                    value_label: Some(c_lbl),
                    min: 2.0,
                    max: 60.0,
                    step: 0.5,
                    value: config.damping,
                    on_change: move |v| {
                        if let Some(cb) = &on_change {
                            cb.call(SpringConfig::new(config.stiffness, v, config.mass));
                        }
                    },
                }
                Slider {
                    label: Some("Mass (m)".to_string()),
                    value_label: Some(m_lbl),
                    min: 0.2,
                    max: 4.0,
                    step: 0.1,
                    value: config.mass,
                    on_change: move |v| {
                        if let Some(cb) = &on_change {
                            cb.call(SpringConfig::new(config.stiffness, config.damping, v));
                        }
                    },
                }
                Slider {
                    label: Some("Probe Time".to_string()),
                    value_label: Some(t_lbl),
                    min: 0.0,
                    max: duration_sec,
                    step: 0.02,
                    value: cur_t,
                    on_change: move |v| scrub_t.set(v),
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleSample {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub alpha: f64,
}

/// Deterministic 2D ballistic emitter sampler for studio VFX previews.
pub fn compute_emitter_particles(
    origin: (f64, f64),
    count: usize,
    spread_deg: f64,
    gravity: f64,
    phase: f64,
) -> Vec<ParticleSample> {
    let n = count.clamp(1, 64);
    let half_rad = (spread_deg.clamp(5.0, 360.0) * 0.5) * PI / 180.0;
    (0..n)
        .map(|i| {
            let u = if n > 1 {
                (i as f64) / ((n - 1) as f64) * 2.0 - 1.0
            } else {
                0.0
            };
            let angle = -PI * 0.5 + u * half_rad;
            let life = ((phase + (i as f64) * 0.137) % 1.0).abs();
            let speed = 78.0 + ((i * 19) % 37) as f64;
            let x = origin.0 + angle.cos() * speed * life;
            let y = origin.1 + angle.sin() * speed * life + 0.5 * gravity * life * life;
            let radius = (4.8 * (1.0 - life * 0.65)).max(1.4);
            let alpha = (1.0 - life * 0.85).clamp(0.12, 1.0);
            ParticleSample {
                x,
                y,
                radius,
                alpha,
            }
        })
        .collect()
}

#[component]
pub fn ParticleEmitterCard(
    #[props(default = 24)] count: usize,
    #[props(default = 85.0)] spread_deg: f64,
    #[props(default = 110.0)] gravity: f64,
    #[props(default)] class: String,
) -> Element {
    let mut phase = use_signal(|| 0.42_f64);
    let mut spread = use_signal(|| spread_deg);
    let mut grav = use_signal(|| gravity);

    let particles = compute_emitter_particles((180.0, 118.0), count, spread(), grav(), phase());
    let spread_lbl = format!("{:.0}°", spread());
    let grav_lbl = format!("{:.0}", grav());
    let phase_lbl = format!("{:.2}s", phase());

    rsx! {
        div {
            class: "cw-emitter-card {class}",
            div {
                class: "cw-row-between",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "2D VFX Particle Emitter" }
                span { class: "cw-mono cw-text-xs cw-text-muted", "{count} particles" }
            }
            svg {
                width: "100%",
                height: "144",
                view_box: "0 0 360 144",
                role: "img",
                "aria-label": "2D ballistic particle emitter preview",
                rect {
                    x: "0",
                    y: "0",
                    width: "360",
                    height: "144",
                    rx: "12",
                    fill: "rgba(11, 14, 23, 0.45)",
                }
                circle {
                    cx: "180",
                    cy: "118",
                    r: "5",
                    fill: "#ffffff",
                }
                for (idx, p) in particles.iter().enumerate() {
                    circle {
                        key: "pt-{idx}",
                        cx: "{p.x:.1}",
                        cy: "{p.y:.1}",
                        r: "{p.radius:.1}",
                        fill: "var(--cw-accent-primary)",
                        fill_opacity: "{p.alpha:.2}",
                    }
                }
            }
            div {
                class: "cw-stack-xs",
                Slider {
                    label: Some("Cone Spread".to_string()),
                    value_label: Some(spread_lbl),
                    min: 15.0,
                    max: 240.0,
                    value: spread(),
                    on_change: move |v| spread.set(v),
                }
                Slider {
                    label: Some("Gravity Pull".to_string()),
                    value_label: Some(grav_lbl),
                    min: -60.0,
                    max: 240.0,
                    value: grav(),
                    on_change: move |v| grav.set(v),
                }
                Slider {
                    label: Some("Burst Phase".to_string()),
                    value_label: Some(phase_lbl),
                    min: 0.0,
                    max: 1.0,
                    step: 0.02,
                    value: phase(),
                    on_change: move |v| phase.set(v),
                }
            }
        }
    }
}
