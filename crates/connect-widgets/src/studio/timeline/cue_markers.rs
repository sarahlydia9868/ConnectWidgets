use dioxus::prelude::*;

use crate::inputs::{Button, ButtonVariant, ControlSize};

#[derive(Clone, Debug, PartialEq)]
pub struct TimelineMarker {
    pub id: String,
    pub time_secs: f64,
    pub label: String,
    pub color_hex: String,
}

impl TimelineMarker {
    pub fn new(
        id: impl Into<String>,
        time_secs: f64,
        label: impl Into<String>,
        color_hex: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            time_secs: time_secs.max(0.0),
            label: label.into(),
            color_hex: color_hex.into(),
        }
    }
}

/// Finds the nearest chapter/cue marker index relative to `current_time`.
pub fn find_nearest_marker_index(markers: &[TimelineMarker], current_time: f64) -> Option<usize> {
    markers
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            let da = (a.time_secs - current_time).abs();
            let db = (b.time_secs - current_time).abs();
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(idx, _)| idx)
}

/// Steps to the previous or next marker timestamp strictly beyond `epsilon = 0.05s`.
pub fn step_marker_time(
    markers: &[TimelineMarker],
    current_time: f64,
    forward: bool,
) -> Option<f64> {
    let mut sorted: Vec<f64> = markers.iter().map(|m| m.time_secs).collect();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    if forward {
        sorted.into_iter().find(|&t| t > current_time + 0.05)
    } else {
        sorted.into_iter().rev().find(|&t| t < current_time - 0.05)
    }
}

#[component]
pub fn TimelineMarkerBar(
    #[props(default = "Chapter & Cue Markers".to_string())] title: String,
    markers: Vec<TimelineMarker>,
    #[props(default = 16.0)] duration_secs: f64,
    #[props(default = 0.0)] current_time: f64,
    #[props(default)] on_seek: Option<EventHandler<f64>>,
    #[props(default)] on_change_markers: Option<EventHandler<Vec<TimelineMarker>>>,
    #[props(default)] class: String,
) -> Element {
    let dur = duration_secs.max(0.5);
    let head_pct = ((current_time / dur) * 100.0).clamp(0.0, 100.0);
    let head_style = format!("left:{head_pct:.2}%;");
    let markers_prev = markers.clone();
    let markers_next = markers.clone();
    let markers_add = markers.clone();

    rsx! {
        div {
            class: "cw-marker-bar {class}",
            role: "region",
            "aria-label": "{title}",
            div {
                class: "cw-row-between cw-row-wrap",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                div {
                    class: "cw-row",
                    style: "gap:6px;",
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        onclick: move |_| {
                            if let Some(prev_t) = step_marker_time(&markers_prev, current_time, false) {
                                if let Some(cb) = &on_seek {
                                    cb.call(prev_t);
                                }
                            }
                        },
                        "◀ Prev Cue"
                    }
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        onclick: move |_| {
                            if let Some(next_t) = step_marker_time(&markers_next, current_time, true) {
                                if let Some(cb) = &on_seek {
                                    cb.call(next_t);
                                }
                            }
                        },
                        "Next Cue ▶"
                    }
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Standard,
                        onclick: move |_| {
                            if let Some(cb) = &on_change_markers {
                                let mut next = markers_add.clone();
                                let idx = next.len() + 1;
                                next.push(TimelineMarker::new(
                                    format!("mk-{idx}"),
                                    current_time.clamp(0.0, dur),
                                    format!("Cue {idx}"),
                                    "#ec4899",
                                ));
                                cb.call(next);
                            }
                        },
                        "+ Drop Marker"
                    }
                }
            }
            div {
                class: "cw-marker-track",
                for mk in markers.iter() {
                    {
                        let pct = ((mk.time_secs / dur) * 100.0).clamp(2.0, 98.0);
                        let pin_style = format!("left:{pct:.2}%;background:{};", mk.color_hex);
                        let target_t = mk.time_secs;
                        rsx! {
                            button {
                                key: "{mk.id}",
                                r#type: "button",
                                class: "cw-marker-pin",
                                style: "{pin_style}",
                                onclick: move |_| {
                                    if let Some(cb) = &on_seek {
                                        cb.call(target_t);
                                    }
                                },
                                "{mk.label}"
                            }
                        }
                    }
                }
                div {
                    class: "cw-marker-playhead",
                    style: "{head_style}",
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SubtitleCue {
    pub id: String,
    pub start_secs: f64,
    pub end_secs: f64,
    pub speaker: String,
    pub text: String,
}

impl SubtitleCue {
    pub fn new(
        id: impl Into<String>,
        start_secs: f64,
        end_secs: f64,
        speaker: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        let s = start_secs.max(0.0);
        let e = end_secs.max(s + 0.2);
        Self {
            id: id.into(),
            start_secs: s,
            end_secs: e,
            speaker: speaker.into(),
            text: text.into(),
        }
    }
}

/// Returns the active subtitle cue containing `t_secs`, if any.
pub fn active_subtitle_at_time(cues: &[SubtitleCue], t_secs: f64) -> Option<&SubtitleCue> {
    cues.iter()
        .find(|c| t_secs >= c.start_secs && t_secs <= c.end_secs)
}

fn format_vtt_ts(secs: f64) -> String {
    let total_ms = (secs.max(0.0) * 1000.0).round() as u64;
    let ms = total_ms % 1000;
    let total_s = total_ms / 1000;
    let s = total_s % 60;
    let total_m = total_s / 60;
    let m = total_m % 60;
    let h = total_m / 60;
    format!("{h:02}:{m:02}:{s:02}.{ms:03}")
}

/// Formats a single subtitle cue into a standard WebVTT cue block.
pub fn format_webvtt_cue_block(index: usize, cue: &SubtitleCue) -> String {
    format!(
        "{}\n{} --> {}\n<v {}>{}\n",
        index + 1,
        format_vtt_ts(cue.start_secs),
        format_vtt_ts(cue.end_secs),
        cue.speaker,
        cue.text
    )
}

#[component]
pub fn SubtitleCueEditor(
    #[props(default = "Subtitle & Caption Cues (WebVTT)".to_string())] title: String,
    cues: Vec<SubtitleCue>,
    #[props(default = 0.0)] current_time: f64,
    #[props(default)] on_seek: Option<EventHandler<f64>>,
    #[props(default)] on_change: Option<EventHandler<Vec<SubtitleCue>>>,
    #[props(default)] class: String,
) -> Element {
    let live_caption = active_subtitle_at_time(&cues, current_time)
        .map(|c| format!("{}: {}", c.speaker, c.text))
        .unwrap_or_else(|| "— No active caption at current playhead —".to_string());
    let cues_count = format!("{} cues", cues.len());

    rsx! {
        div {
            class: "cw-cue-editor {class}",
            div {
                class: "cw-row-between",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                span { class: "cw-mono cw-text-xs cw-text-muted", "{cues_count}" }
            }
            div {
                class: "cw-cue-monitor",
                "{live_caption}"
            }
            for (idx, cue) in cues.iter().enumerate() {
                {
                    let is_active = current_time >= cue.start_secs && current_time <= cue.end_secs;
                    let active_attr = if is_active { "true" } else { "false" };
                    let range_lbl = format!("{:.1}s → {:.1}s", cue.start_secs, cue.end_secs);
                    let jump_t = cue.start_secs;
                    let cues_edit = cues.clone();
                    rsx! {
                        div {
                            key: "{cue.id}",
                            class: "cw-cue-row",
                            "data-active": "{active_attr}",
                            button {
                                r#type: "button",
                                class: "cw-mono cw-text-xs cw-text-muted",
                                style: "background:transparent;border:none;cursor:pointer;text-align:left;",
                                onclick: move |_| {
                                    if let Some(cb) = &on_seek {
                                        cb.call(jump_t);
                                    }
                                },
                                "{range_lbl}"
                            }
                            span { class: "cw-text-xs cw-text-fg", style: "font-weight:600;", "{cue.speaker}" }
                            input {
                                class: "cw-env-cell-input",
                                r#type: "text",
                                value: "{cue.text}",
                                "aria-label": "Subtitle cue text",
                                oninput: move |e| {
                                    if let Some(cb) = &on_change {
                                        let mut next = cues_edit.clone();
                                        if let Some(slot) = next.get_mut(idx) {
                                            slot.text = e.value();
                                        }
                                        cb.call(next);
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
