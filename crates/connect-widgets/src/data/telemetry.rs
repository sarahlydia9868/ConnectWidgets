use dioxus::prelude::*;

use crate::feedback::BadgeSeverity;
use crate::icons::{Icon, IconName};

pub fn build_sparkline_paths(data: &[f64], width: f64, height: f64, pad: f64) -> (String, String) {
    if data.is_empty() {
        return (String::new(), String::new());
    }
    let w = width.max(16.0);
    let h = height.max(12.0);
    let usable_w = (w - pad * 2.0).max(1.0);
    let usable_h = (h - pad * 2.0).max(1.0);

    let min_v = data.iter().copied().fold(f64::INFINITY, f64::min);
    let max_v = data.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let range = (max_v - min_v).abs();

    let count = data.len();
    let mut coords = Vec::with_capacity(count);
    for (idx, val) in data.iter().enumerate() {
        let x = if count <= 1 {
            w * 0.5
        } else {
            pad + (idx as f64 / (count - 1) as f64) * usable_w
        };
        let norm_y = if range < 1e-9 {
            0.5
        } else {
            (*val - min_v) / range
        };
        let y = pad + (1.0 - norm_y) * usable_h;
        coords.push((x, y));
    }

    if coords.len() == 1 {
        let y = coords[0].1;
        let line = format!("M {pad:.1} {y:.1} L {:.1} {y:.1}", w - pad);
        let bottom = h - pad;
        let area = format!(
            "M {pad:.1} {bottom:.1} L {pad:.1} {y:.1} L {:.1} {y:.1} L {:.1} {bottom:.1} Z",
            w - pad,
            w - pad
        );
        return (line, area);
    }

    let mut line = String::new();
    for (idx, (x, y)) in coords.iter().enumerate() {
        if idx == 0 {
            line.push_str(&format!("M {x:.1} {y:.1}"));
        } else {
            line.push_str(&format!(" L {x:.1} {y:.1}"));
        }
    }

    let first_x = coords[0].0;
    let last_x = coords[coords.len() - 1].0;
    let bottom = h - pad;
    let mut area = format!("M {first_x:.1} {bottom:.1}");
    for (x, y) in coords.iter() {
        area.push_str(&format!(" L {x:.1} {y:.1}"));
    }
    area.push_str(&format!(" L {last_x:.1} {bottom:.1} Z"));

    (line, area)
}

#[component]
pub fn Sparkline(
    data: Vec<f64>,
    #[props(default = 112)] width: u32,
    #[props(default = 36)] height: u32,
    #[props(default = true)] show_area: bool,
) -> Element {
    let (line_d, area_d) = build_sparkline_paths(&data, f64::from(width), f64::from(height), 3.0);

    rsx! {
        svg {
            role: "img",
            "aria-label": "Sparkline chart",
            width: "{width}",
            height: "{height}",
            view_box: "0 0 {width} {height}",
            class: "cw-shrink-0",
            if show_area && !area_d.is_empty() {
                path {
                    class: "cw-svg-area-fade",
                    d: "{area_d}",
                    fill: "rgba(var(--cw-accent-rgb), 0.2)",
                    stroke: "none",
                }
            }
            if !line_d.is_empty() {
                path {
                    "pathLength": "1",
                    class: "cw-svg-line-draw",
                    d: "{line_d}",
                    fill: "none",
                    stroke: "var(--cw-accent-primary)",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TrendDirection {
    #[default]
    Neutral,
    Up,
    Down,
}

#[component]
pub fn StatCard(
    title: String,
    value: String,
    #[props(default)] delta: Option<String>,
    #[props(default)] trend: TrendDirection,
    #[props(default)] icon: Option<IconName>,
    #[props(default)] sparkline: Option<Vec<f64>>,
    #[props(default)] subtitle: Option<String>,
) -> Element {
    let delta_style = match trend {
        TrendDirection::Up => {
            "background:rgba(16,185,129,0.18);border:1px solid rgba(52,211,153,0.42);color:#34d399;"
        }
        TrendDirection::Down => {
            "background:rgba(244,63,94,0.18);border:1px solid rgba(251,113,133,0.45);color:#fb7185;"
        }
        TrendDirection::Neutral => {
            "background:var(--cw-bg-subtle);border:1px solid var(--cw-border);color:var(--cw-text-secondary);"
        }
    };

    rsx! {
        div {
            class: "cw-card cw-stack-sm cw-w-full",
            style: "border-radius:20px;padding:18px 20px;",
            div {
                class: "cw-row-between",
                span {
                    class: "cw-text-xs cw-text-muted",
                    style: "font-weight:600;",
                    "{title}"
                }
                if let Some(ic) = icon {
                    span {
                        style: "width:32px;height:32px;border-radius:10px;background:rgba(var(--cw-accent-rgb),0.16);\
                                border:1px solid rgba(var(--cw-accent-border-rgb),0.36);display:flex;align-items:center;justify-content:center;",
                        Icon { name: ic, size: 15, class: "cw-text-accent".to_string() }
                    }
                }
            }

            div {
                class: "cw-row-between",
                style: "align-items:flex-end;",
                div {
                    class: "cw-stack-xs",
                    div {
                        key: "{value}",
                        class: "cw-tabular cw-text-fg cw-animate-number-pop",
                        style: "font-size:24px;font-weight:800;letter-spacing:-0.02em;line-height:1.15;",
                        "{value}"
                    }
                    div {
                        class: "cw-row-wrap",
                        style: "gap:6px;",
                        if let Some(d) = delta {
                            span {
                                class: "cw-tabular",
                                style: "display:inline-flex;align-items:center;padding:2px 8px;border-radius:999px;font-size:11px;font-weight:700;{delta_style}",
                                "{d}"
                            }
                        }
                        if let Some(sub) = subtitle {
                            span { class: "cw-text-xs cw-text-subtle", "{sub}" }
                        }
                    }
                }
                if let Some(series) = sparkline {
                    Sparkline { data: series, width: 104, height: 34 }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TimelineItem {
    pub id: String,
    pub title: String,
    pub timestamp: String,
    pub description: Option<String>,
    pub severity: BadgeSeverity,
    pub icon: Option<IconName>,
}

impl TimelineItem {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        timestamp: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            timestamp: timestamp.into(),
            description: None,
            severity: BadgeSeverity::Accent,
            icon: None,
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn with_severity(mut self, severity: BadgeSeverity) -> Self {
        self.severity = severity;
        self
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[component]
pub fn Timeline(items: Vec<TimelineItem>) -> Element {
    let last_idx = items.len().saturating_sub(1);

    rsx! {
        ol {
            aria_label: "Activity timeline",
            class: "cw-card cw-w-full",
            style: "list-style:none;margin:0;border-radius:18px;padding:16px 18px;display:flex;flex-direction:column;",
            for (idx, item) in items.iter().enumerate() {
                {
                    let is_last = idx == last_idx;
                    let id = item.id.clone();
                    let title = item.title.clone();
                    let ts = item.timestamp.clone();
                    let desc = item.description.clone();
                    let icon = item.icon;
                    let dot_style = match item.severity {
                        BadgeSeverity::Success => "background:rgba(16,185,129,0.2);border:1.5px solid #34d399;color:#34d399;",
                        BadgeSeverity::Caution => "background:rgba(245,158,11,0.2);border:1.5px solid #fbbf24;color:#fbbf24;",
                        BadgeSeverity::Critical => "background:rgba(244,63,94,0.2);border:1.5px solid #fb7185;color:#fb7185;",
                        BadgeSeverity::Neutral => "background:var(--cw-bg-subtle);border:1.5px solid var(--cw-border-strong);color:var(--cw-text-secondary);",
                        BadgeSeverity::Accent => "background:rgba(var(--cw-accent-rgb),0.22);border:1.5px solid var(--cw-accent-primary);color:var(--cw-accent-light);",
                    };
                    rsx! {
                        li {
                            key: "{id}",
                            style: "display:flex;align-items:stretch;gap:12px;",
                            div {
                                style: "display:flex;flex-direction:column;align-items:center;",
                                span {
                                    style: "width:26px;height:26px;border-radius:999px;display:flex;align-items:center;justify-content:center;flex-shrink:0;{dot_style}",
                                    if let Some(ic) = icon {
                                        Icon { name: ic, size: 13 }
                                    } else {
                                        span { style: "width:7px;height:7px;border-radius:999px;background:currentColor;" }
                                    }
                                }
                                if !is_last {
                                    span {
                                        style: "width:1.5px;flex:1 1 0%;min-height:18px;margin:4px 0;background:var(--cw-border);",
                                    }
                                }
                            }
                            div {
                                class: "cw-flex-1",
                                style: if is_last { "padding:2px 0;" } else { "padding:2px 0 16px;" },
                                div {
                                    class: "cw-row-between",
                                    span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                                    span { class: "cw-mono cw-text-xs cw-text-subtle", "{ts}" }
                                }
                                if let Some(d) = desc {
                                    p { class: "cw-text-xs cw-text-muted", style: "margin:3px 0 0;", "{d}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
