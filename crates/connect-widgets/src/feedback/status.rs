use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum StatusSeverity {
    #[default]
    Informational,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BadgeSeverity {
    #[default]
    Neutral,
    Accent,
    Success,
    Caution,
    Critical,
}

#[component]
pub fn InfoBadge(
    value: String,
    #[props(default)] severity: BadgeSeverity,
) -> Element {
    let badge_style = match severity {
        BadgeSeverity::Neutral => {
            "background:var(--cw-bg-subtle);border:1px solid var(--cw-border);color:var(--cw-text-secondary);"
        }
        BadgeSeverity::Accent => {
            "background:rgba(var(--cw-accent-rgb),0.24);border:1px solid rgba(var(--cw-accent-border-rgb),0.5);color:var(--cw-text-primary);"
        }
        BadgeSeverity::Success => {
            "background:rgba(16,185,129,0.16);border:1px solid rgba(16,185,129,0.38);color:var(--cw-status-success);"
        }
        BadgeSeverity::Caution => {
            "background:rgba(245,158,11,0.16);border:1px solid rgba(245,158,11,0.38);color:var(--cw-status-warning);"
        }
        BadgeSeverity::Critical => {
            "background:rgba(244,63,94,0.16);border:1px solid rgba(244,63,94,0.38);color:var(--cw-status-danger);"
        }
    };

    rsx! {
        span {
            class: "cw-tabular",
            style: "display:inline-flex;align-items:center;justify-content:center;padding:2px 9px;\
                    border-radius:999px;font-size:11px;font-weight:700;{badge_style}",
            "{value}"
        }
    }
}

#[component]
pub fn InfoBar(
    #[props(default)] severity: StatusSeverity,
    title: String,
    message: String,
    #[props(default)] action: Option<Element>,
    #[props(default)] on_close: Option<EventHandler<MouseEvent>>,
) -> Element {
    let (bar_style, icon_name, icon_color) = match severity {
        StatusSeverity::Informational => (
            "background:rgba(56,189,248,0.1);border:1px solid rgba(56,189,248,0.3);",
            IconName::Info,
            "var(--cw-status-info)",
        ),
        StatusSeverity::Success => (
            "background:rgba(16,185,129,0.1);border:1px solid rgba(16,185,129,0.32);",
            IconName::CheckCircle,
            "var(--cw-status-success)",
        ),
        StatusSeverity::Warning => (
            "background:rgba(245,158,11,0.1);border:1px solid rgba(245,158,11,0.32);",
            IconName::AlertTriangle,
            "var(--cw-status-warning)",
        ),
        StatusSeverity::Error => (
            "background:rgba(244,63,94,0.11);border:1px solid rgba(244,63,94,0.34);",
            IconName::AlertTriangle,
            "var(--cw-status-danger)",
        ),
    };

    rsx! {
        div {
            role: "status",
            class: "cw-row-between cw-w-full",
            style: "padding:11px 14px;border-radius:16px;{bar_style}",
            div {
                class: "cw-row cw-flex-1",
                span {
                    style: "color:{icon_color};display:flex;flex-shrink:0;",
                    Icon { name: icon_name, size: 17 }
                }
                div {
                    class: "cw-row-wrap",
                    style: "gap:6px;",
                    span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                    span { class: "cw-text-xs cw-text-muted", "{message}" }
                }
            }
            div {
                class: "cw-row",
                if let Some(act) = action {
                    {act}
                }
                if let Some(close_fn) = &on_close {
                    {
                        let close_handler = *close_fn;
                        rsx! {
                            button {
                                r#type: "button",
                                aria_label: "Dismiss alert",
                                class: "cw-text-muted",
                                style: "padding:4px;cursor:pointer;display:flex;",
                                onclick: move |evt| close_handler.call(evt),
                                Icon { name: IconName::X, size: 14 }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ProgressBar(
    #[props(default)] label: Option<String>,
    #[props(default = 0.0)] value: f64,
    #[props(default = false)] indeterminate: bool,
    #[props(default = false)] show_value_label: bool,
) -> Element {
    let pct = value.clamp(0.0, 100.0);
    let pct_text = format!("{}%", pct.round() as i32);
    let bar_style = if indeterminate {
        "height:100%;width:45%;border-radius:999px;background:var(--cw-accent-primary);".to_string()
    } else {
        format!(
            "height:100%;width:{pct}%;border-radius:999px;background:linear-gradient(90deg,var(--cw-accent-primary),var(--cw-accent-light));\
             box-shadow:0 0 10px rgba(var(--cw-accent-rgb),0.42);transition:width 0.32s cubic-bezier(0.22,1,0.36,1);"
        )
    };
    let bar_cls = if indeterminate { "cw-anim-indeterminate" } else { "" };

    rsx! {
        div {
            class: "cw-stack-xs cw-w-full",
            if label.is_some() || (show_value_label && !indeterminate) {
                div {
                    class: "cw-row-between cw-text-xs",
                    if let Some(lbl) = &label {
                        span { class: "cw-text-muted", style: "font-weight:600;", "{lbl}" }
                    } else {
                        span {}
                    }
                    if show_value_label && !indeterminate {
                        span { class: "cw-mono cw-text-accent", style: "font-weight:700;", "{pct_text}" }
                    }
                }
            }
            div {
                role: "progressbar",
                style: "height:7px;width:100%;border-radius:999px;background:var(--cw-bg-subtle);border:1px solid var(--cw-border);overflow:hidden;",
                div { class: "{bar_cls}", style: "{bar_style}" }
            }
        }
    }
}

#[component]
pub fn ProgressRing(
    #[props(default = 50.0)] value: f64,
    #[props(default = false)] indeterminate: bool,
    #[props(default = 40)] size_px: u32,
) -> Element {
    let pct = value.clamp(0.0, 100.0);
    let stroke = 4.0_f64;
    let r = (f64::from(size_px) - stroke * 2.0) / 2.0;
    let c = f64::from(size_px) / 2.0;
    let circum = 2.0 * std::f64::consts::PI * r;
    let offset = if indeterminate {
        circum * 0.72
    } else {
        circum * (1.0 - pct / 100.0)
    };
    let spin_cls = if indeterminate { "cw-spin" } else { "" };

    rsx! {
        svg {
            role: "progressbar",
            width: "{size_px}",
            height: "{size_px}",
            view_box: "0 0 {size_px} {size_px}",
            class: "{spin_cls}",
            style: "transform:rotate(-90deg);flex-shrink:0;",
            circle {
                cx: "{c}",
                cy: "{c}",
                r: "{r}",
                fill: "none",
                stroke: "var(--cw-border-strong)",
                stroke_width: "{stroke}",
            }
            circle {
                cx: "{c}",
                cy: "{c}",
                r: "{r}",
                fill: "none",
                stroke: "var(--cw-accent-primary)",
                stroke_width: "{stroke}",
                stroke_linecap: "round",
                stroke_dasharray: "{circum}",
                stroke_dashoffset: "{offset}",
            }
        }
    }
}
