use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

/// Formats seconds and frame rate into a zero-padded SMPTE `HH:MM:SS:FF` timecode string.
pub fn format_smpte_timecode(seconds: f64, fps: u32) -> String {
    let safe_fps = fps.max(1);
    let clamped = seconds.max(0.0);
    let total_secs = clamped.floor() as u64;
    let frac = clamped - (total_secs as f64);
    let frame = ((frac * (safe_fps as f64)).floor() as u32).min(safe_fps - 1);
    let hrs = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    let secs = total_secs % 60;
    format!("{hrs:02}:{mins:02}:{secs:02}:{frame:02}")
}

#[component]
pub fn TransportControlBar(
    current_time: f64,
    duration_secs: f64,
    #[props(default = 24)] fps: u32,
    #[props(default = false)] is_playing: bool,
    #[props(default = true)] loop_enabled: bool,
    #[props(default = 1.0)] speed_rate: f64,
    #[props(default)] on_toggle_play: Option<EventHandler<bool>>,
    #[props(default)] on_seek: Option<EventHandler<f64>>,
    #[props(default)] on_toggle_loop: Option<EventHandler<bool>>,
    #[props(default)] on_change_speed: Option<EventHandler<f64>>,
) -> Element {
    let safe_dur = duration_secs.max(0.1);
    let safe_fps = fps.max(1);
    let frame_step = 1.0 / (safe_fps as f64);
    let smpte = format_smpte_timecode(current_time, safe_fps);
    let dur_smpte = format_smpte_timecode(safe_dur, safe_fps);
    let play_lbl = if is_playing { "Pause playback" } else { "Start playback" };

    rsx! {
        div {
            role: "toolbar",
            aria_label: "Media transport controls",
            class: "cw-transport-bar cw-flyout",
            div {
                class: "cw-row",
                style: "gap:5px;",
                button {
                    r#type: "button",
                    aria_label: "Jump to start",
                    title: "Jump to start",
                    class: "cw-btn-subtle cw-icon-btn cw-icon-btn-sm",
                    onclick: move |_| {
                        if let Some(cb) = &on_seek {
                            cb.call(0.0);
                        }
                    },
                    Icon { name: IconName::SkipBack, size: 15 }
                }
                button {
                    r#type: "button",
                    aria_label: "Step back one frame",
                    title: "Previous frame (-1f)",
                    class: "cw-btn-subtle cw-icon-btn cw-icon-btn-sm",
                    onclick: move |_| {
                        if let Some(cb) = &on_seek {
                            cb.call((current_time - frame_step).clamp(0.0, safe_dur));
                        }
                    },
                    Icon { name: IconName::ChevronLeft, size: 15 }
                }
                button {
                    r#type: "button",
                    aria_label: "{play_lbl}",
                    title: "{play_lbl}",
                    class: "cw-btn-accent cw-icon-btn cw-icon-btn-md",
                    style: "border-radius:999px;",
                    onclick: move |_| {
                        if let Some(cb) = &on_toggle_play {
                            cb.call(!is_playing);
                        }
                    },
                    Icon {
                        name: if is_playing { IconName::Pause } else { IconName::Play },
                        size: 16,
                    }
                }
                button {
                    r#type: "button",
                    aria_label: "Step forward one frame",
                    title: "Next frame (+1f)",
                    class: "cw-btn-subtle cw-icon-btn cw-icon-btn-sm",
                    onclick: move |_| {
                        if let Some(cb) = &on_seek {
                            cb.call((current_time + frame_step).clamp(0.0, safe_dur));
                        }
                    },
                    Icon { name: IconName::ChevronRight, size: 15 }
                }
                button {
                    r#type: "button",
                    aria_label: "Jump to end",
                    title: "Jump to end",
                    class: "cw-btn-subtle cw-icon-btn cw-icon-btn-sm",
                    onclick: move |_| {
                        if let Some(cb) = &on_seek {
                            cb.call(safe_dur);
                        }
                    },
                    Icon { name: IconName::SkipForward, size: 15 }
                }
            }

            div {
                class: "cw-transport-led cw-mono cw-tabular",
                span { class: "cw-text-accent", style: "font-weight:800;", "{smpte}" }
                span { class: "cw-text-muted", " / {dur_smpte} · {safe_fps}fps" }
            }

            div {
                class: "cw-row",
                style: "gap:6px;",
                button {
                    r#type: "button",
                    aria_pressed: "{loop_enabled}",
                    class: if loop_enabled { "cw-btn-accent cw-mono" } else { "cw-btn-standard cw-mono" },
                    style: "height:28px;padding:0 10px;border-radius:999px;font-size:11px;font-weight:700;cursor:pointer;",
                    onclick: move |_| {
                        if let Some(cb) = &on_toggle_loop {
                            cb.call(!loop_enabled);
                        }
                    },
                    "LOOP"
                }
                button {
                    r#type: "button",
                    title: "Cycle playback speed",
                    class: "cw-btn-standard cw-mono",
                    style: "height:28px;padding:0 10px;border-radius:999px;font-size:11px;font-weight:700;cursor:pointer;",
                    onclick: move |_| {
                        let next = if (speed_rate - 0.5).abs() < 0.05 {
                            1.0
                        } else if (speed_rate - 1.0).abs() < 0.05 {
                            2.0
                        } else {
                            0.5
                        };
                        if let Some(cb) = &on_change_speed {
                            cb.call(next);
                        }
                    },
                    "{speed_rate:.1}×"
                }
            }
        }
    }
}
