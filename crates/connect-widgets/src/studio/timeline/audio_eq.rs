use std::rc::Rc;

use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum EqBandKind {
    LowShelf,
    #[default]
    Peaking,
    HighShelf,
}

impl EqBandKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::LowShelf => "Low Shelf",
            Self::Peaking => "Bell",
            Self::HighShelf => "High Shelf",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct EqBand {
    pub id: String,
    pub kind: EqBandKind,
    pub freq_norm: f64,
    pub gain_db: f64,
    pub q: f64,
}

impl EqBand {
    pub fn new(id: impl Into<String>, kind: EqBandKind, freq_norm: f64, gain_db: f64) -> Self {
        Self {
            id: id.into(),
            kind,
            freq_norm: freq_norm.clamp(0.02, 0.98),
            gain_db: gain_db.clamp(-18.0, 18.0),
            q: 1.4,
        }
    }

    pub fn with_q(mut self, q: f64) -> Self {
        self.q = q.clamp(0.4, 6.0);
        self
    }
}

/// Maps normalized logarithmic position `0.0..=1.0` to `20 Hz ..= 20,000 Hz`.
pub fn norm_to_freq_hz(norm: f64) -> f64 {
    20.0 * 1000.0_f64.powf(norm.clamp(0.0, 1.0))
}

pub fn format_freq_hz(hz: f64) -> String {
    if hz >= 1000.0 {
        format!("{:.1} kHz", hz / 1000.0)
    } else {
        format!("{:.0} Hz", hz)
    }
}

/// Evaluates composite parametric EQ gain in dB (`-18.0..=18.0`) at `freq_norm`.
pub fn evaluate_eq_response_db(bands: &[EqBand], freq_norm: f64) -> f64 {
    let x = freq_norm.clamp(0.0, 1.0);
    let mut sum = 0.0_f64;
    for b in bands {
        let width = (0.18 / b.q.max(0.4)).max(0.03);
        let dist = (x - b.freq_norm) / width;
        let weight = match b.kind {
            EqBandKind::Peaking => (-0.5 * dist * dist).exp(),
            EqBandKind::LowShelf => 1.0 / (1.0 + (dist * 2.2).exp()),
            EqBandKind::HighShelf => 1.0 / (1.0 + (-dist * 2.2).exp()),
        };
        sum += b.gain_db * weight;
    }
    sum.clamp(-18.0, 18.0)
}

/// Builds `(stroke_path, area_to_zero_db_path)` for the parametric EQ response graph.
pub fn build_eq_curve_svg_paths(bands: &[EqBand], size: (f64, f64)) -> (String, String) {
    let (w, h) = (size.0.max(120.0), size.1.max(80.0));
    let pad = 10.0;
    let mid_y = h * 0.5;
    let half_span = (h * 0.5 - pad).max(1.0);
    let samples = 64_usize;

    let mut stroke = String::new();
    for i in 0..=samples {
        let t = (i as f64) / (samples as f64);
        let db = evaluate_eq_response_db(bands, t);
        let x = pad + t * (w - pad * 2.0);
        let y = mid_y - (db / 18.0) * half_span;
        if i == 0 {
            stroke.push_str(&format!("M {x:.2} {y:.2}"));
        } else {
            stroke.push_str(&format!(" L {x:.2} {y:.2}"));
        }
    }
    let x_start = pad;
    let x_end = w - pad;
    let area = format!("{stroke} L {x_end:.2} {mid_y:.2} L {x_start:.2} {mid_y:.2} Z");
    (stroke, area)
}

#[derive(Clone)]
struct BandDrag {
    id: String,
    ox: f64,
    oy: f64,
    w: f64,
    h: f64,
}

#[component]
pub fn ParametricEqGraph(
    #[props(default = "Parametric Equalizer".to_string())] label: String,
    bands: Vec<EqBand>,
    #[props(default)] on_change: Option<EventHandler<Vec<EqBand>>>,
) -> Element {
    let mut prev_prop = use_signal(|| bands.clone());
    let mut live_bands = use_signal(|| bands.clone());
    let mut selected_id = use_signal(|| bands.first().map(|b| b.id.clone()).unwrap_or_default());
    let mut plot_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut drag: Signal<Option<BandDrag>> = use_signal(|| None);

    if *prev_prop.peek() != bands {
        prev_prop.set(bands.clone());
        live_bands.set(bands);
    }

    let emit = move |mut sig: Signal<Vec<EqBand>>, next: Vec<EqBand>| {
        sig.set(next.clone());
        if let Some(cb) = &on_change {
            cb.call(next);
        }
    };

    let svg_w = 540.0_f64;
    let svg_h = 160.0_f64;
    let pad = 10.0_f64;
    let cur_bands = live_bands.read().clone();
    let (stroke_d, area_d) = build_eq_curve_svg_paths(&cur_bands, (svg_w, svg_h));
    let sel_id = selected_id();
    let active_readout = cur_bands.iter().find(|b| b.id == sel_id).map(|ab| {
        format!(
            "{} · {} · {:+.1} dB",
            ab.kind.label(),
            format_freq_hz(norm_to_freq_hz(ab.freq_norm)),
            ab.gain_db
        )
    });

    rsx! {
        if drag().is_some() {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:var(--cw-cursor-grabbing);user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag.set(None);
                        return;
                    }
                    if let Some(d) = drag() {
                        let c = evt.data().client_coordinates();
                        let fnm = ((c.x - d.ox) / d.w.max(1.0)).clamp(0.02, 0.98);
                        let gdb = ((0.5 - (c.y - d.oy) / d.h.max(1.0)) * 36.0).clamp(-18.0, 18.0);
                        let rounded_db = (gdb * 10.0).round() / 10.0;
                        let mut next = live_bands.read().clone();
                        if let Some(b) = next.iter_mut().find(|x| x.id == d.id) {
                            b.freq_norm = fnm;
                            b.gain_db = rounded_db;
                        }
                        emit(live_bands, next);
                    }
                },
                onmouseup: move |_| drag.set(None),
            }
        }

        div {
            class: "cw-eq-card",
            div {
                class: "cw-row-between",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{label}" }
                if let Some(readout) = active_readout {
                    span {
                        class: "cw-chart-tooltip cw-mono",
                        "{readout}"
                    }
                }
            }

            div {
                aria_label: "Parametric EQ frequency response graph",
                class: "cw-eq-plot",
                style: "touch-action:none;",
                onmounted: move |evt| plot_el.set(Some(evt.data())),
                ontouchmove: move |evt| {
                    if let (Some(d), Some(t)) = (drag(), evt.data().touches().first()) {
                        evt.prevent_default();
                        let c = t.client_coordinates();
                        let fnm = ((c.x - d.ox) / d.w.max(1.0)).clamp(0.02, 0.98);
                        let gdb = ((0.5 - (c.y - d.oy) / d.h.max(1.0)) * 36.0).clamp(-18.0, 18.0);
                        let rounded_db = (gdb * 10.0).round() / 10.0;
                        let mut next = live_bands.read().clone();
                        if let Some(b) = next.iter_mut().find(|x| x.id == d.id) {
                            b.freq_norm = fnm;
                            b.gain_db = rounded_db;
                        }
                        emit(live_bands, next);
                    }
                },
                ontouchend: move |_| drag.set(None),
                ontouchcancel: move |_| drag.set(None),
                svg {
                    "aria-label": "EQ response curve",
                    view_box: "0 0 {svg_w} {svg_h}",
                    preserve_aspect_ratio: "none",
                    class: "cw-curve-svg",
                    line {
                        x1: "0",
                        y1: "{svg_h * 0.5:.1}",
                        x2: "{svg_w}",
                        y2: "{svg_h * 0.5:.1}",
                        stroke: "var(--cw-border-strong)",
                        stroke_dasharray: "4 4",
                        stroke_width: "1",
                    }
                    for gx in [0.23_f64, 0.56, 0.90] {
                        line {
                            key: "gx-{gx}",
                            x1: "{svg_w * gx:.1}",
                            y1: "0",
                            x2: "{svg_w * gx:.1}",
                            y2: "{svg_h}",
                            stroke: "var(--cw-border)",
                            stroke_dasharray: "3 4",
                            stroke_width: "1",
                        }
                    }
                    path { d: "{area_d}", fill: "rgba(var(--cw-accent-rgb), 0.18)" }
                    path {
                        d: "{stroke_d}",
                        fill: "none",
                        stroke: "var(--cw-accent-primary)",
                        stroke_width: "2.5",
                        stroke_linecap: "round",
                    }
                }

                for (idx, band) in cur_bands.iter().enumerate() {
                    {
                        let x_px = pad + band.freq_norm * (svg_w - pad * 2.0);
                        let y_px = (svg_h * 0.5) - (band.gain_db / 18.0) * (svg_h * 0.5 - pad);
                        let l_pct = ((x_px / svg_w) * 100.0).clamp(2.0, 98.0);
                        let t_pct = ((y_px / svg_h) * 100.0).clamp(4.0, 96.0);
                        let is_sel = band.id == sel_id;
                        let bid = band.id.clone();
                        let touch_bid = band.id.clone();
                        let reset_id = band.id.clone();
                        let num = idx + 1;
                        rsx! {
                            button {
                                key: "{band.id}",
                                r#type: "button",
                                aria_label: "EQ band {num}",
                                title: "Drag to tune frequency & gain (Double-click resets to 0 dB)",
                                "data-selected": "{is_sel}",
                                class: "cw-eq-node cw-mono",
                                style: "left:{l_pct:.2}%;top:{t_pct:.2}%;touch-action:none;",
                                onmousedown: move |evt| {
                                    evt.stop_propagation();
                                    evt.prevent_default();
                                    selected_id.set(bid.clone());
                                    let did = bid.clone();
                                    spawn(async move {
                                        if let Some(el) = plot_el() {
                                            if let Ok(r) = el.get_client_rect().await {
                                                drag.set(Some(BandDrag {
                                                    id: did,
                                                    ox: r.origin.x,
                                                    oy: r.origin.y,
                                                    w: r.size.width.max(1.0),
                                                    h: r.size.height.max(1.0),
                                                }));
                                            }
                                        }
                                    });
                                },
                                ontouchstart: move |evt| {
                                    evt.stop_propagation();
                                    evt.prevent_default();
                                    selected_id.set(touch_bid.clone());
                                    let did = touch_bid.clone();
                                    spawn(async move {
                                        if let Some(el) = plot_el() {
                                            if let Ok(r) = el.get_client_rect().await {
                                                drag.set(Some(BandDrag {
                                                    id: did,
                                                    ox: r.origin.x,
                                                    oy: r.origin.y,
                                                    w: r.size.width.max(1.0),
                                                    h: r.size.height.max(1.0),
                                                }));
                                            }
                                        }
                                    });
                                },
                                ondoubleclick: move |evt| {
                                    evt.stop_propagation();
                                    let mut next = live_bands.read().clone();
                                    if let Some(b) = next.iter_mut().find(|x| x.id == reset_id) {
                                        b.gain_db = 0.0;
                                    }
                                    emit(live_bands, next);
                                },
                                "{num}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn SpectrumBars(
    magnitudes: Vec<f32>,
    #[props(default = 84.0)] height_px: f64,
    #[props(default = true)] show_peaks: bool,
) -> Element {
    let safe_h = height_px.max(44.0);

    rsx! {
        div {
            role: "img",
            aria_label: "Audio frequency spectrum analyzer",
            class: "cw-spectrum-strip",
            style: "height:{safe_h:.0}px;",
            for (idx, mag) in magnitudes.iter().copied().enumerate() {
                {
                    let pct = (mag.clamp(0.04, 1.0) * 100.0) as f64;
                    let peak_pct = (pct + 7.0).min(100.0);
                    rsx! {
                        div {
                            key: "bar-{idx}",
                            class: "cw-spectrum-col",
                            if show_peaks {
                                span {
                                    class: "cw-spectrum-peak",
                                    style: "bottom:{peak_pct:.1}%;",
                                }
                            }
                            span {
                                class: "cw-spectrum-fill",
                                style: "height:{pct:.1}%;",
                            }
                        }
                    }
                }
            }
        }
    }
}
