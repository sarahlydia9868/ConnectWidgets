use dioxus::prelude::*;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HeatmapDay {
    pub date_label: String,
    pub count: u32,
}

impl HeatmapDay {
    pub fn new(date_label: impl Into<String>, count: u32) -> Self {
        Self {
            date_label: date_label.into(),
            count,
        }
    }
}

/// Maps an activity count (`0..=max_count`) onto 5 discrete intensity tiers (`0..=4`).
pub fn compute_heatmap_level(count: u32, max_count: u32) -> u8 {
    if count == 0 || max_count == 0 {
        return 0;
    }
    let ratio = (count as f64) / (max_count as f64);
    if ratio <= 0.25 {
        1
    } else if ratio <= 0.50 {
        2
    } else if ratio <= 0.75 {
        3
    } else {
        4
    }
}

fn level_bg(level: u8) -> &'static str {
    match level {
        0 => "background:var(--cw-bg-app);border:1px solid var(--cw-border);",
        1 => "background:rgba(var(--cw-accent-rgb), 0.24);border:1px solid rgba(var(--cw-accent-border-rgb), 0.3);",
        2 => "background:rgba(var(--cw-accent-rgb), 0.46);border:1px solid rgba(var(--cw-accent-border-rgb), 0.45);",
        3 => "background:rgba(var(--cw-accent-rgb), 0.70);border:1px solid rgba(var(--cw-accent-border-rgb), 0.65);",
        _ => "background:var(--cw-accent-primary);border:1px solid rgba(255,255,255,0.35);",
    }
}

#[component]
pub fn ActivityHeatmap(
    #[props(default = "Activity Heatmap".to_string())] title: String,
    #[props(default = "events".to_string())] unit_label: String,
    days: Vec<HeatmapDay>,
) -> Element {
    let mut hovered: Signal<Option<usize>> = use_signal(|| None);
    let max_c = days.iter().map(|d| d.count).max().unwrap_or(1).max(1);
    let total: u32 = days.iter().map(|d| d.count).sum();
    let cols = days.len().div_ceil(7).max(1);

    let readout = hovered()
        .and_then(|i| days.get(i))
        .map(|d| format!("{} · {} {}", d.date_label, d.count, unit_label))
        .unwrap_or_else(|| format!("{total} total {unit_label}"));

    rsx! {
        div {
            role: "region",
            aria_label: "{title}",
            class: "cw-heatmap-card",
            div {
                class: "cw-row-between",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                span { class: "cw-chart-tooltip cw-mono", "{readout}" }
            }

            div {
                class: "cw-heatmap-scroll",
                div {
                    class: "cw-heatmap-grid",
                    style: "grid-template-columns:repeat({cols}, 14px);",
                    onmouseleave: move |_| hovered.set(None),
                    for (idx, day) in days.iter().enumerate() {
                        {
                            let lvl = compute_heatmap_level(day.count, max_c);
                            let cell_style = level_bg(lvl);
                            rsx! {
                                span {
                                    key: "hm-{idx}",
                                    title: "{day.date_label}: {day.count} {unit_label}",
                                    "data-level": "{lvl}",
                                    class: "cw-heatmap-cell",
                                    style: "{cell_style}",
                                    onmouseenter: move |_| hovered.set(Some(idx)),
                                }
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-row-between cw-text-xs cw-text-muted",
                span { "{cols} weeks" }
                div {
                    class: "cw-row",
                    style: "gap:4px;",
                    span { "Less" }
                    for lvl in 0..=4_u8 {
                        span {
                            key: "lg-{lvl}",
                            class: "cw-heatmap-cell",
                            style: "{level_bg(lvl)}",
                        }
                    }
                    span { "More" }
                }
            }
        }
    }
}
