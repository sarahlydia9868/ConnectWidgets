use dioxus::prelude::*;

#[derive(Clone, PartialEq, Debug)]
pub struct ChartPoint {
    pub label: String,
    pub value: f64,
}

impl ChartPoint {
    pub fn new(label: impl Into<String>, value: f64) -> Self {
        Self {
            label: label.into(),
            value,
        }
    }
}

pub fn build_area_chart_geometry(
    points: &[ChartPoint],
    width: f64,
    height: f64,
    pad_x: f64,
    pad_y: f64,
) -> (String, String, Vec<(f64, f64)>) {
    if points.is_empty() {
        return (String::new(), String::new(), Vec::new());
    }
    let w = (width - pad_x * 2.0).max(10.0);
    let h = (height - pad_y * 2.0).max(10.0);
    let min_v = points
        .iter()
        .map(|p| p.value)
        .fold(f64::INFINITY, f64::min)
        .min(0.0);
    let max_v = points
        .iter()
        .map(|p| p.value)
        .fold(f64::NEG_INFINITY, f64::max)
        .max(min_v + 1.0);
    let span = (max_v - min_v).max(1e-6);

    let mut coords = Vec::with_capacity(points.len());
    for (i, pt) in points.iter().enumerate() {
        let tx = if points.len() == 1 {
            0.5
        } else {
            i as f64 / (points.len() - 1) as f64
        };
        let x = pad_x + tx * w;
        let y = pad_y + h - ((pt.value - min_v) / span) * h;
        coords.push((x, y));
    }

    let mut line = format!("M {:.1} {:.1}", coords[0].0, coords[0].1);
    for &(x, y) in &coords[1..] {
        line.push_str(&format!(" L {x:.1} {y:.1}"));
    }
    let baseline = pad_y + h;
    let last_x = coords[coords.len() - 1].0;
    let first_x = coords[0].0;
    let area = format!("{line} L {last_x:.1} {baseline:.1} L {first_x:.1} {baseline:.1} Z");
    (line, area, coords)
}

#[component]
pub fn LineAreaChart(
    #[props(default)] title: Option<String>,
    points: Vec<ChartPoint>,
    #[props(default)] unit: String,
    #[props(default = 156.0)] height_px: f64,
) -> Element {
    let mut hovered_idx: Signal<Option<usize>> = use_signal(|| None);
    let vb_w = 480.0;
    let vb_h = height_px.clamp(110.0, 260.0);
    let pad_x = 22.0;
    let pad_y = 18.0;
    let (line_d, area_d, coords) = build_area_chart_geometry(&points, vb_w, vb_h, pad_x, pad_y);
    let cur_h = hovered_idx();

    let active_info = cur_h.and_then(|i| {
        let pt = points.get(i)?;
        let &(cx, cy) = coords.get(i)?;
        Some((i, pt.label.clone(), pt.value, cx, cy))
    });

    rsx! {
        div {
            class: "cw-chart-card",
            if title.is_some() || active_info.is_some() {
                div {
                    class: "cw-row-between",
                    if let Some(t) = title {
                        span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{t}" }
                    } else {
                        span {}
                    }
                    if let Some((_, lbl, val, _, _)) = &active_info {
                        span {
                            class: "cw-chart-tooltip cw-mono",
                            "{lbl}: {val:.1}{unit}"
                        }
                    }
                }
            }

            svg {
                "aria-label": "Interactive line area chart",
                class: "cw-chart-svg",
                style: "height:{vb_h:.0}px;",
                view_box: "0 0 {vb_w:.0} {vb_h:.0}",
                onmouseleave: move |_| hovered_idx.set(None),
                defs {
                    linearGradient {
                        id: "cw-area-grad",
                        x1: "0",
                        y1: "0",
                        x2: "0",
                        y2: "1",
                        stop { offset: "0%", stop_color: "var(--cw-accent-primary)", stop_opacity: "0.42" }
                        stop { offset: "100%", stop_color: "var(--cw-accent-primary)", stop_opacity: "0.02" }
                    }
                }

                for g in 0..4 {
                    {
                        let gy = pad_y + (g as f64 / 3.0) * (vb_h - pad_y * 2.0);
                        rsx! {
                            line {
                                key: "grid-{g}",
                                x1: "{pad_x:.1}",
                                y1: "{gy:.1}",
                                x2: "{vb_w - pad_x:.1}",
                                y2: "{gy:.1}",
                                stroke: "var(--cw-border)",
                                stroke_dasharray: "4 4",
                            }
                        }
                    }
                }

                if !area_d.is_empty() {
                    path { class: "cw-svg-area-fade", d: "{area_d}", fill: "url(#cw-area-grad)" }
                    path {
                        "pathLength": "1",
                        class: "cw-svg-line-draw",
                        d: "{line_d}",
                        fill: "none",
                        stroke: "var(--cw-accent-primary)",
                        stroke_width: "2.6",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                    }
                }

                if let Some((_, _, _, hx, hy)) = active_info {
                    line {
                        x1: "{hx:.1}",
                        y1: "{pad_y:.1}",
                        x2: "{hx:.1}",
                        y2: "{vb_h - pad_y:.1}",
                        stroke: "var(--cw-accent-light)",
                        stroke_width: "1.4",
                        stroke_dasharray: "3 3",
                    }
                    circle {
                        cx: "{hx:.1}",
                        cy: "{hy:.1}",
                        r: "5.5",
                        fill: "var(--cw-accent-primary)",
                        stroke: "#ffffff",
                        stroke_width: "2",
                    }
                }

                for (i, &(cx, cy)) in coords.iter().enumerate() {
                    {
                        let col_w = (vb_w / coords.len().max(1) as f64).max(16.0);
                        rsx! {
                            circle {
                                key: "pt-{i}",
                                cx: "{cx:.1}",
                                cy: "{cy:.1}",
                                r: "3.2",
                                fill: "var(--cw-accent-light)",
                            }
                            rect {
                                key: "hit-{i}",
                                x: "{(cx - col_w * 0.5).max(0.0):.1}",
                                y: "0",
                                width: "{col_w:.1}",
                                height: "{vb_h:.1}",
                                fill: "transparent",
                                style: "cursor:crosshair;",
                                onmouseenter: move |_| hovered_idx.set(Some(i)),
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-row-between cw-mono cw-text-subtle",
                style: "font-size:10.5px;padding:0 4px;",
                for pt in points.iter() {
                    span { key: "{pt.label}", "{pt.label}" }
                }
            }
        }
    }
}

#[component]
pub fn BarChart(
    #[props(default)] title: Option<String>,
    bars: Vec<ChartPoint>,
    #[props(default)] unit: String,
) -> Element {
    let mut hovered: Signal<Option<usize>> = use_signal(|| None);
    let max_val = bars
        .iter()
        .map(|b| b.value)
        .fold(1.0_f64, f64::max);
    let active = hovered().and_then(|i| bars.get(i));

    rsx! {
        div {
            class: "cw-chart-card",
            div {
                class: "cw-row-between",
                if let Some(t) = title {
                    span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{t}" }
                } else {
                    span {}
                }
                if let Some(b) = active {
                    span { class: "cw-chart-tooltip cw-mono", "{b.label}: {b.value:.1}{unit}" }
                }
            }

            div {
                aria_label: "Interactive categorical bar chart",
                class: "cw-barchart-bars",
                onmouseleave: move |_| hovered.set(None),
                for (i, b) in bars.iter().enumerate() {
                    {
                        let pct = ((b.value / max_val) * 100.0).clamp(4.0, 100.0);
                        let is_hov = hovered() == Some(i);
                        let delay_ms = (i.min(10)) * 28;
                        rsx! {
                            div {
                                key: "{b.label}",
                                class: "cw-barchart-col",
                                onmouseenter: move |_| hovered.set(Some(i)),
                                div {
                                    class: "cw-barchart-track",
                                    div {
                                        "data-hovered": "{is_hov}",
                                        class: "cw-barchart-fill",
                                        style: "height:{pct:.1}%;--cw-bar-delay:{delay_ms}ms;",
                                    }
                                }
                                span { class: "cw-mono cw-text-subtle", style: "font-size:10.5px;", "{b.label}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct DonutSlice {
    pub label: String,
    pub value: f64,
    pub color_hex: String,
}

impl DonutSlice {
    pub fn new(label: impl Into<String>, value: f64, color_hex: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.max(0.0),
            color_hex: color_hex.into(),
        }
    }
}

/// Returns `(dash_len, gap_len, dash_offset, percentage)` for each slice around `radius`.
pub fn compute_donut_arcs(slices: &[DonutSlice], radius: f64) -> Vec<(f64, f64, f64, f64)> {
    let circum = 2.0 * std::f64::consts::PI * radius;
    let total: f64 = slices.iter().map(|s| s.value).sum::<f64>().max(1e-6);
    let mut accum = 0.0;
    let mut out = Vec::with_capacity(slices.len());
    for sl in slices {
        let frac = sl.value / total;
        let len = frac * circum;
        let offset = -accum;
        accum += len;
        out.push((len, (circum - len).max(0.0), offset, frac * 100.0));
    }
    out
}

#[component]
pub fn DonutChart(
    #[props(default)] title: Option<String>,
    slices: Vec<DonutSlice>,
    #[props(default)] center_label: Option<String>,
) -> Element {
    let mut hovered: Signal<Option<usize>> = use_signal(|| None);
    let r = 52.0;
    let arcs = compute_donut_arcs(&slices, r);
    let total: f64 = slices.iter().map(|s| s.value).sum();
    let active_idx = hovered();

    let (headline_val, headline_sub) = match active_idx.and_then(|i| Some((slices.get(i)?, arcs.get(i)?))) {
        Some((sl, &(.., pct))) => (format!("{pct:.0}%"), sl.label.clone()),
        None => (
            format!("{total:.0}"),
            center_label.unwrap_or_else(|| "Total".to_string()),
        ),
    };

    rsx! {
        div {
            class: "cw-chart-card",
            if let Some(t) = title {
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{t}" }
            }
            div {
                class: "cw-donut-layout",
                onmouseleave: move |_| hovered.set(None),
                div {
                    class: "cw-donut-ring-wrap",
                    svg {
                        "aria-label": "Interactive donut chart",
                        view_box: "0 0 140 140",
                        class: "cw-donut-svg",
                        for (i, (sl, &(len, gap, offset, _))) in slices.iter().zip(arcs.iter()).enumerate() {
                            {
                                let sw = if active_idx == Some(i) { 19.0 } else { 15.0 };
                                rsx! {
                                    circle {
                                        key: "{sl.label}",
                                        cx: "70",
                                        cy: "70",
                                        r: "{r:.1}",
                                        fill: "none",
                                        stroke: "{sl.color_hex}",
                                        stroke_width: "{sw:.1}",
                                        stroke_dasharray: "{len:.2} {gap:.2}",
                                        stroke_dashoffset: "{offset:.2}",
                                        transform: "rotate(-90 70 70)",
                                        style: "cursor:pointer;transition:stroke-width 0.14s ease;",
                                        onmouseenter: move |_| hovered.set(Some(i)),
                                    }
                                }
                            }
                        }
                    }
                    div {
                        class: "cw-donut-center",
                        span { class: "cw-mono cw-text-base cw-text-fg", style: "font-weight:800;", "{headline_val}" }
                        span { class: "cw-text-xs cw-text-muted cw-truncate", "{headline_sub}" }
                    }
                }

                div {
                    class: "cw-stack-xs cw-flex-1",
                    for (i, (sl, &(.., pct))) in slices.iter().zip(arcs.iter()).enumerate() {
                        div {
                            key: "leg-{sl.label}",
                            class: "cw-row-between cw-text-xs",
                            style: "padding:4px 8px;border-radius:8px;cursor:pointer;",
                            onmouseenter: move |_| hovered.set(Some(i)),
                            span {
                                class: "cw-row",
                                style: "gap:7px;",
                                span {
                                    style: "width:10px;height:10px;border-radius:999px;background:{sl.color_hex};",
                                }
                                span { class: "cw-text-fg", "{sl.label}" }
                            }
                            span { class: "cw-mono cw-text-muted", "{pct:.0}%" }
                        }
                    }
                }
            }
        }
    }
}
