use dioxus::prelude::*;

use super::date_utils::parse_iso_parts;
use crate::input::{Button, ButtonVariant, ControlSize};

/// Summarizes a 5-field cron expression (`min hour dom mon dow`) in plain English.
pub fn describe_cron_expression(expr: &str) -> String {
    let parts: Vec<&str> = expr.split_whitespace().collect();
    if parts.len() != 5 {
        return format!("Invalid cron ({} fields; expected 5)", parts.len());
    }
    let (min_f, hr_f, dom_f, mon_f, dow_f) = (parts[0], parts[1], parts[2], parts[3], parts[4]);
    let min_desc = if min_f == "*" {
        "Every minute".to_string()
    } else if let Some(step) = min_f.strip_prefix("*/") {
        format!("Every {step} minutes")
    } else {
        format!("At minute {min_f}")
    };
    let hr_desc = if hr_f == "*" {
        "every hour".to_string()
    } else {
        format!("hour {hr_f}")
    };
    let dow_desc = match dow_f {
        "*" => "every day".to_string(),
        "1-5" => "Mon–Fri".to_string(),
        "0,6" | "6,0" => "Weekends".to_string(),
        "0" => "Sundays".to_string(),
        other => format!("DOW {other}"),
    };
    let cal_suffix = if dom_f == "*" && mon_f == "*" {
        String::new()
    } else {
        format!(" · DOM {dom_f} MON {mon_f}")
    };
    format!("{min_desc} · {hr_desc} · {dow_desc}{cal_suffix}")
}

#[component]
pub fn CronScheduleBuilder(
    #[props(default = "*/15 9-17 * * 1-5".to_string())] expression: String,
    #[props(default)] on_change: Option<EventHandler<String>>,
    #[props(default)] class: String,
) -> Element {
    let raw_parts: Vec<String> = {
        let mut p: Vec<String> = expression.split_whitespace().map(str::to_string).collect();
        while p.len() < 5 {
            p.push("*".to_string());
        }
        p.truncate(5);
        p
    };
    let summary = describe_cron_expression(&expression);
    let labels = ["Minute", "Hour", "Day (M)", "Month", "Weekday"];
    let presets = [
        ("Every 5m", "*/5 * * * *"),
        ("Workdays 9am", "0 9 * * 1-5"),
        ("Midnight", "0 0 * * *"),
        ("Sun 02:30", "30 2 * * 0"),
    ];

    rsx! {
        div {
            class: "cw-cron-card {class}",
            role: "region",
            "aria-label": "Cron schedule expression builder",
            div {
                class: "cw-row-between cw-row-wrap",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Cron Schedule Builder" }
                span { class: "cw-mono cw-text-xs cw-text-muted", "{expression}" }
            }
            div {
                class: "cw-row-wrap",
                style: "gap:6px;",
                for (lbl, preset_expr) in presets {
                    {
                        let p_str = preset_expr.to_string();
                        rsx! {
                            Button {
                                key: "{lbl}",
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Subtle,
                                onclick: move |_| {
                                    if let Some(cb) = &on_change {
                                        cb.call(p_str.clone());
                                    }
                                },
                                "{lbl}"
                            }
                        }
                    }
                }
            }
            div {
                class: "cw-cron-fields",
                for (idx, field_lbl) in labels.iter().enumerate() {
                    {
                        let val = raw_parts[idx].clone();
                        let parts_clone = raw_parts.clone();
                        rsx! {
                            div {
                                key: "cf-{idx}",
                                class: "cw-stack-xs",
                                span { class: "cw-text-xs cw-text-muted", "{field_lbl}" }
                                input {
                                    class: "cw-env-cell-input cw-mono",
                                    style: "text-align:center;",
                                    r#type: "text",
                                    value: "{val}",
                                    "aria-label": "{field_lbl}",
                                    oninput: move |e| {
                                        if let Some(cb) = &on_change {
                                            let mut next = parts_clone.clone();
                                            let cleaned = e.value();
                                            next[idx] = if cleaned.trim().is_empty() {
                                                "*".to_string()
                                            } else {
                                                cleaned.trim().to_string()
                                            };
                                            cb.call(next.join(" "));
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
            }
            div {
                class: "cw-cue-monitor cw-mono",
                style: "font-size:11.5px;",
                "{summary}"
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldClockZone {
    pub id: String,
    pub city: String,
    pub utc_offset_minutes: i32,
}

impl WorldClockZone {
    pub fn new(id: impl Into<String>, city: impl Into<String>, utc_offset_minutes: i32) -> Self {
        Self {
            id: id.into(),
            city: city.into(),
            utc_offset_minutes: utc_offset_minutes.clamp(-720, 840),
        }
    }
}

/// Converts `(utc_hour, utc_minute)` by `offset_minutes`, returning `("HH:MM", day_shift)`.
pub fn format_zone_time_from_utc(
    utc_hour: u32,
    utc_minute: u32,
    offset_minutes: i32,
) -> (String, &'static str) {
    let base_mins = (utc_hour as i32) * 60 + (utc_minute as i32) + offset_minutes;
    let day_shift = if base_mins < 0 {
        "Prev Day"
    } else if base_mins >= 1440 {
        "Next Day"
    } else {
        "Same Day"
    };
    let wrapped = base_mins.rem_euclid(1440);
    let h = wrapped / 60;
    let m = wrapped % 60;
    (format!("{h:02}:{m:02}"), day_shift)
}

#[component]
pub fn TimezoneWorldClockStrip(
    #[props(default = "2026-12-20T14:30:00Z".to_string())] utc_iso: String,
    #[props(default)] zones: Vec<WorldClockZone>,
    #[props(default)] class: String,
) -> Element {
    let parts = parse_iso_parts(&utc_iso);
    let active_zones = if zones.is_empty() {
        vec![
            WorldClockZone::new("utc", "UTC", 0),
            WorldClockZone::new("sfo", "San Francisco", -480),
            WorldClockZone::new("lon", "London", 0),
            WorldClockZone::new("sgn", "Ho Chi Minh", 420),
            WorldClockZone::new("tyo", "Tokyo", 540),
        ]
    } else {
        zones
    };

    rsx! {
        div {
            class: "cw-worldclock-strip {class}",
            role: "region",
            "aria-label": "Multi-timezone world clock strip",
            div {
                class: "cw-row-between",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Multi-Timezone World Clock" }
                span { class: "cw-mono cw-text-xs cw-text-muted", "Base UTC: {utc_iso}" }
            }
            div {
                class: "cw-worldclock-grid",
                for z in active_zones {
                    {
                        let (hh_mm, shift) = format_zone_time_from_utc(parts.hour24, parts.minute, z.utc_offset_minutes);
                        let h_num: u32 = hh_mm[..2].parse().unwrap_or(12);
                        let sky = if (6..18).contains(&h_num) { "☀" } else { "☾" };
                        let sign = if z.utc_offset_minutes >= 0 { "+" } else { "-" };
                        let abs_m = z.utc_offset_minutes.unsigned_abs();
                        let off_str = format!("UTC{sign}{:02}:{:02}", abs_m / 60, abs_m % 60);
                        let meta_line = format!("{off_str} · {shift}");
                        rsx! {
                            div {
                                key: "{z.id}",
                                class: "cw-worldclock-tile",
                                div {
                                    class: "cw-row-between",
                                    span { class: "cw-text-xs cw-text-fg", style: "font-weight:600;", "{z.city}" }
                                    span { class: "cw-text-xs", "{sky}" }
                                }
                                span { class: "cw-mono cw-text-fg", style: "font-size:18px;font-weight:800;", "{hh_mm}" }
                                span { class: "cw-mono cw-text-xs cw-text-muted", "{meta_line}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
