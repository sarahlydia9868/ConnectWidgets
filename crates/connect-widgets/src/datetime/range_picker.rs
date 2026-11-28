use dioxus::prelude::*;

use super::date_utils::{
    build_month_grid, days_in_month, parse_iso_parts, step_month, MONTH_NAMES_LONG, WEEKDAY_SHORT,
};
use crate::icons::{Icon, IconName};
use crate::inputs::{Button, ButtonVariant, ControlSize};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DateRangeValue {
    pub start_iso: String,
    pub end_iso: String,
}

impl DateRangeValue {
    pub fn new(start_iso: impl Into<String>, end_iso: impl Into<String>) -> Self {
        normalize_iso_date_range(&start_iso.into(), &end_iso.into())
    }
}

/// Normalizes two `YYYY-MM-DD` strings so `start_iso <= end_iso` lexicographically.
pub fn normalize_iso_date_range(a: &str, b: &str) -> DateRangeValue {
    let sa = a.get(..10).unwrap_or(a).to_string();
    let sb = b.get(..10).unwrap_or(b).to_string();
    if sa <= sb {
        DateRangeValue {
            start_iso: sa,
            end_iso: sb,
        }
    } else {
        DateRangeValue {
            start_iso: sb,
            end_iso: sa,
        }
    }
}

pub fn is_date_within_range(day_iso: &str, range: &DateRangeValue) -> bool {
    let d = day_iso.get(..10).unwrap_or(day_iso);
    d >= range.start_iso.as_str() && d <= range.end_iso.as_str()
}

#[component]
pub fn DateRangePicker(
    value: DateRangeValue,
    on_change: EventHandler<DateRangeValue>,
) -> Element {
    let init_parts = parse_iso_parts(&format!("{}T00:00:00Z", value.start_iso));
    let mut view_ym = use_signal(|| (init_parts.year, init_parts.month));
    let mut awaiting_end = use_signal(|| false);
    let mut draft_anchor = use_signal(|| value.start_iso.clone());

    let (year, month) = view_ym();
    let cells = build_month_grid(year, month);
    let month_title = format!("{} {}", MONTH_NAMES_LONG[(month - 1) as usize], year);
    let max_day = days_in_month(year, month);

    rsx! {
        div {
            role: "group",
            aria_label: "Date range calendar picker",
            class: "cw-range-cal",
            div {
                class: "cw-row-between",
                div {
                    class: "cw-row",
                    style: "gap:6px;",
                    button {
                        r#type: "button",
                        aria_label: "Previous month",
                        class: "cw-btn-subtle cw-icon-btn cw-icon-btn-sm",
                        onclick: move |_| view_ym.set(step_month(year, month, -1)),
                        Icon { name: IconName::ChevronLeft, size: 15 }
                    }
                    span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;min-width:130px;text-align:center;", "{month_title}" }
                    button {
                        r#type: "button",
                        aria_label: "Next month",
                        class: "cw-btn-subtle cw-icon-btn cw-icon-btn-sm",
                        onclick: move |_| view_ym.set(step_month(year, month, 1)),
                        Icon { name: IconName::ChevronRight, size: 15 }
                    }
                }
                span {
                    class: "cw-mono cw-text-xs cw-text-accent",
                    style: "font-weight:700;",
                    "{value.start_iso} → {value.end_iso}"
                }
            }

            div {
                class: "cw-range-weekdays",
                for wd in WEEKDAY_SHORT {
                    span { key: "{wd}", class: "cw-text-xs cw-text-subtle", style: "text-align:center;font-weight:700;", "{wd}" }
                }
            }

            div {
                class: "cw-range-days",
                for (idx, cell) in cells.iter().enumerate() {
                    {
                        let day_iso = format!("{:04}-{:02}-{:02}", cell.year, cell.month, cell.day);
                        let is_ep = day_iso == value.start_iso || day_iso == value.end_iso;
                        let in_rng = is_date_within_range(&day_iso, &value);
                        let muted = !cell.in_current_month;
                        let click_iso = day_iso.clone();
                        rsx! {
                            button {
                                key: "rc-{idx}",
                                r#type: "button",
                                "data-endpoint": "{is_ep}",
                                "data-in-range": "{in_rng}",
                                "data-muted": "{muted}",
                                class: "cw-range-day",
                                onclick: move |_| {
                                    if !awaiting_end() {
                                        draft_anchor.set(click_iso.clone());
                                        awaiting_end.set(true);
                                        on_change.call(DateRangeValue::new(&click_iso, &click_iso));
                                    } else {
                                        awaiting_end.set(false);
                                        on_change.call(normalize_iso_date_range(&draft_anchor(), &click_iso));
                                    }
                                },
                                "{cell.day}"
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-row-wrap",
                style: "gap:6px;",
                for (lbl, d_start, d_end) in [
                    ("First 7 Days", 1_u32, 7_u32),
                    ("Mid Sprint (10–20)", 10, 20),
                    ("Full Month", 1, max_day),
                ] {
                    Button {
                        key: "{lbl}",
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Standard,
                        onclick: move |_| {
                            awaiting_end.set(false);
                            on_change.call(DateRangeValue::new(
                                format!("{year:04}-{month:02}-{d_start:02}"),
                                format!("{year:04}-{month:02}-{d_end:02}"),
                            ));
                        },
                        "{lbl}"
                    }
                }
            }
        }
    }
}
