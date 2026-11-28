use std::f64::consts::{FRAC_PI_2, TAU};

use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct RadarAxis {
    pub id: String,
    pub label: String,
    pub max_value: f64,
}

impl RadarAxis {
    pub fn new(id: impl Into<String>, label: impl Into<String>, max_value: f64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            max_value: max_value.max(1e-6),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RadarSeries {
    pub id: String,
    pub name: String,
    pub values: Vec<f64>,
    pub color_hex: String,
}

impl RadarSeries {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        values: Vec<f64>,
        color_hex: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            values,
            color_hex: color_hex.into(),
        }
    }
}

/// Computes the 2D SVG coordinate `(x, y)` for a radar axis index starting at
/// 12-o'clock (`-FRAC_PI_2`) and sweeping clockwise.
pub fn compute_radar_vertex(
    center_x: f64,
    center_y: f64,
    radius: f64,
    axis_idx: usize,
    axis_count: usize,
    normalized: f64,
) -> (f64, f64) {
    if axis_count == 0 {
        return (center_x, center_y);
    }
    let ratio = normalized.clamp(0.0, 1.0);
    let angle = -FRAC_PI_2 + TAU * (axis_idx as f64) / (axis_count as f64);
    let r = radius * ratio;
    (center_x + r * angle.cos(), center_y + r * angle.sin())
}

/// Synthesizes an SVG `<polygon points="...">` string for a radar series against `axes`.
pub fn compute_radar_polygon_points(
    center_x: f64,
    center_y: f64,
    radius: f64,
    axes: &[RadarAxis],
    values: &[f64],
) -> String {
    if axes.len() < 3 {
        return String::new();
    }
    let n = axes.len();
    axes.iter()
        .enumerate()
        .map(|(idx, axis)| {
            let raw = values.get(idx).copied().unwrap_or(0.0);
            let norm = (raw / axis.max_value.max(1e-6)).clamp(0.0, 1.0);
            let (x, y) = compute_radar_vertex(center_x, center_y, radius, idx, n, norm);
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[component]
pub fn RadarSpiderChart(
    #[props(default)] title: Option<String>,
    axes: Vec<RadarAxis>,
    series: Vec<RadarSeries>,
    #[props(default = 250)] size_px: u32,
    #[props(default = 4)] ring_levels: usize,
    #[props(default)] class: String,
) -> Element {
    let mut hovered_tip: Signal<Option<String>> = use_signal(|| None);
    let size = size_px.max(160) as f64;
    let cx = size * 0.5;
    let cy = size * 0.5;
    let radius = (size * 0.33).max(42.0);
    let label_radius = radius + 20.0;
    let axis_count = axes.len();
    let levels = ring_levels.clamp(2, 6);
    let view_box = format!("0 0 {size:.0} {size:.0}");
    let aria = title
        .clone()
        .unwrap_or_else(|| "Multi-axis radar spider chart".to_string());

    let rings: Vec<String> = (1..=levels)
        .map(|lvl| {
            let ratio = (lvl as f64) / (levels as f64);
            (0..axis_count)
                .map(|i| {
                    let (x, y) = compute_radar_vertex(cx, cy, radius, i, axis_count, ratio);
                    format!("{x:.1},{y:.1}")
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();

    let spokes: Vec<(usize, String, f64, f64, f64, f64, &'static str)> = axes
        .iter()
        .enumerate()
        .map(|(i, axis)| {
            let (sx, sy) = compute_radar_vertex(cx, cy, radius, i, axis_count, 1.0);
            let (lx, ly) = compute_radar_vertex(cx, cy, label_radius, i, axis_count, 1.0);
            let dx = lx - cx;
            let anchor = if dx.abs() < 8.0 {
                "middle"
            } else if dx > 0.0 {
                "start"
            } else {
                "end"
            };
            (i, axis.label.clone(), sx, sy, lx, ly + 3.5, anchor)
        })
        .collect();

    let tip_text = hovered_tip().unwrap_or_else(|| "Hover a vertex to inspect axis score".to_string());

    rsx! {
        div {
            class: "cw-radar-card {class}",
            div {
                class: "cw-row-between",
                if let Some(t) = title {
                    span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{t}" }
                } else {
                    span { class: "cw-text-xs cw-text-muted", "Radar Telemetry" }
                }
                span { class: "cw-mono cw-text-xs cw-text-muted", "{tip_text}" }
            }
            div {
                class: "cw-radar-svg-wrap",
                svg {
                    width: "{size_px}",
                    height: "{size_px}",
                    view_box: "{view_box}",
                    role: "img",
                    "aria-label": "{aria}",
                    for (r_idx, pts) in rings.iter().enumerate() {
                        polygon {
                            key: "ring-{r_idx}",
                            points: "{pts}",
                            fill: "none",
                            stroke: "rgba(127, 134, 156, 0.24)",
                            stroke_width: "1",
                            stroke_dasharray: if r_idx + 1 == levels { "none" } else { "3 3" },
                        }
                    }
                    for (s_idx, lbl, sx, sy, lx, ly, anchor) in spokes.iter() {
                        g {
                            key: "spoke-{s_idx}",
                            line {
                                x1: "{cx:.1}",
                                y1: "{cy:.1}",
                                x2: "{sx:.1}",
                                y2: "{sy:.1}",
                                stroke: "rgba(127, 134, 156, 0.22)",
                                stroke_width: "1",
                            }
                            text {
                                x: "{lx:.1}",
                                y: "{ly:.1}",
                                text_anchor: "{anchor}",
                                fill: "var(--cw-fg-muted)",
                                font_size: "10.5",
                                font_weight: "600",
                                "{lbl}"
                            }
                        }
                    }
                    for ser in series.iter() {
                        {
                            let poly_pts = compute_radar_polygon_points(cx, cy, radius, &axes, &ser.values);
                            let ser_name = ser.name.clone();
                            let ser_color = ser.color_hex.clone();
                            let ser_id = ser.id.clone();
                            let dots: Vec<(usize, f64, f64, String)> = axes
                                .iter()
                                .enumerate()
                                .map(|(idx, axis)| {
                                    let val = ser.values.get(idx).copied().unwrap_or(0.0);
                                    let norm = (val / axis.max_value.max(1e-6)).clamp(0.0, 1.0);
                                    let (vx, vy) = compute_radar_vertex(cx, cy, radius, idx, axis_count, norm);
                                    let summary = format!("{}: {} {:.0}/{:.0}", ser_name, axis.label, val, axis.max_value);
                                    (idx, vx, vy, summary)
                                })
                                .collect();
                            rsx! {
                                g {
                                    key: "ser-{ser_id}",
                                    if !poly_pts.is_empty() {
                                        polygon {
                                            points: "{poly_pts}",
                                            fill: "{ser_color}",
                                            fill_opacity: "0.22",
                                            stroke: "{ser_color}",
                                            stroke_width: "2",
                                            stroke_linejoin: "round",
                                        }
                                    }
                                    for (d_idx, vx, vy, summary) in dots {
                                        circle {
                                            key: "dot-{ser_id}-{d_idx}",
                                            cx: "{vx:.1}",
                                            cy: "{vy:.1}",
                                            r: "4",
                                            fill: "{ser_color}",
                                            stroke: "var(--cw-bg-surface, #161822)",
                                            stroke_width: "1.5",
                                            style: "cursor:pointer;",
                                            onmouseenter: move |_| hovered_tip.set(Some(summary.clone())),
                                            onmouseleave: move |_| hovered_tip.set(None),
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if !series.is_empty() {
                div {
                    class: "cw-radar-legend",
                    for ser in series.iter() {
                        span {
                            key: "leg-{ser.id}",
                            class: "cw-radar-legend-pill",
                            span {
                                class: "cw-radar-legend-dot",
                                style: "background:{ser.color_hex};",
                            }
                            "{ser.name}"
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SparkBarItem {
    pub id: String,
    pub label: String,
    pub value: f64,
    pub display_value: String,
    pub color_hex: Option<String>,
}

impl SparkBarItem {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        value: f64,
        display_value: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: value.max(0.0),
            display_value: display_value.into(),
            color_hex: None,
        }
    }

    pub fn with_color(mut self, hex: impl Into<String>) -> Self {
        self.color_hex = Some(hex.into());
        self
    }
}

#[component]
pub fn SparkBarList(
    #[props(default)] title: Option<String>,
    items: Vec<SparkBarItem>,
    #[props(default)] selected_id: Option<String>,
    #[props(default)] on_select: Option<EventHandler<String>>,
    #[props(default)] class: String,
) -> Element {
    let max_val = items
        .iter()
        .map(|it| it.value)
        .fold(0.0_f64, f64::max)
        .max(1e-6);
    let count_badge = format!("{} channels", items.len());

    rsx! {
        div {
            class: "cw-sparkbar-list {class}",
            role: "list",
            "aria-label": "Proportional spark-bar breakdown list",
            if let Some(t) = title {
                div {
                    class: "cw-row-between",
                    style: "padding:0 4px 4px;",
                    span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{t}" }
                    span { class: "cw-mono cw-text-xs cw-text-muted", "{count_badge}" }
                }
            }
            for item in items {
                {
                    let pct = ((item.value / max_val) * 100.0).clamp(2.0, 100.0);
                    let fill_color = item
                        .color_hex
                        .clone()
                        .unwrap_or_else(|| "var(--cw-accent-primary)".to_string());
                    let is_sel = selected_id.as_deref() == Some(item.id.as_str());
                    let sel_attr = if is_sel { "true" } else { "false" };
                    let (row_id, key_id) = (item.id.clone(), item.id.clone());
                    let style_fill = format!("width:{pct:.1}%;background:{fill_color};");
                    rsx! {
                        button {
                            key: "{key_id}",
                            r#type: "button",
                            role: "listitem",
                            class: "cw-sparkbar-row",
                            "data-selected": "{sel_attr}",
                            onclick: move |_| {
                                if let Some(cb) = &on_select {
                                    cb.call(row_id.clone());
                                }
                            },
                            div {
                                class: "cw-row-between cw-w-full",
                                span { class: "cw-text-xs cw-text-fg", style: "font-weight:600;", "{item.label}" }
                                span { class: "cw-mono cw-text-xs cw-text-muted", "{item.display_value}" }
                            }
                            div {
                                class: "cw-sparkbar-track",
                                div {
                                    class: "cw-sparkbar-fill",
                                    style: "{style_fill}",
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
