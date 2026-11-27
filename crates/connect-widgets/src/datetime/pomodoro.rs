use std::f64::consts::TAU;

use dioxus::prelude::*;

use crate::feedback::{BadgeSeverity, InfoBadge};
use crate::icons::{Icon, IconName};
use crate::input::{Button, ButtonVariant, ControlSize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FocusPhase {
    #[default]
    Focus,
    ShortBreak,
    LongBreak,
}

impl FocusPhase {
    pub const ALL: [Self; 3] = [Self::Focus, Self::ShortBreak, Self::LongBreak];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Focus => "Focus 25m",
            Self::ShortBreak => "Break 5m",
            Self::LongBreak => "Rest 15m",
        }
    }

    pub const fn duration_secs(self) -> u32 {
        match self {
            Self::Focus => 25 * 60,
            Self::ShortBreak => 5 * 60,
            Self::LongBreak => 15 * 60,
        }
    }
}

pub fn format_countdown_mm_ss(remaining_secs: u32) -> String {
    let mins = remaining_secs / 60;
    let secs = remaining_secs % 60;
    format!("{mins:02}:{secs:02}")
}

#[component]
pub fn PomodoroTimerCard(
    #[props(default)] default_phase: FocusPhase,
    #[props(default = 3)] completed_sessions: u32,
) -> Element {
    let mut phase = use_signal(|| default_phase);
    let mut remaining = use_signal(|| default_phase.duration_secs());
    let mut running = use_signal(|| false);
    let mut sessions = use_signal(|| completed_sessions);

    let cur_phase = phase();
    let total = cur_phase.duration_secs().max(1);
    let rem = remaining().min(total);
    let frac = (rem as f64 / total as f64).clamp(0.0, 1.0);
    let radius = 54.0_f64;
    let circum = TAU * radius;
    let dash_offset = circum * (1.0 - frac);
    let mm_ss = format_countdown_mm_ss(rem);

    rsx! {
        div {
            role: "timer",
            aria_label: "Studio focus timer",
            class: "cw-pomo-card",
            div {
                class: "cw-row-between cw-w-full",
                div {
                    class: "cw-row-wrap",
                    style: "gap:5px;",
                    for p in FocusPhase::ALL {
                        Button {
                            key: "{p.label()}",
                            size: ControlSize::Sm,
                            variant: if cur_phase == p {
                                ButtonVariant::Accent
                            } else {
                                ButtonVariant::Standard
                            },
                            onclick: move |_| {
                                running.set(false);
                                phase.set(p);
                                remaining.set(p.duration_secs());
                            },
                            "{p.label()}"
                        }
                    }
                }
                InfoBadge {
                    value: format!("{} sessions", sessions()),
                    severity: BadgeSeverity::Accent,
                }
            }

            div {
                class: "cw-pomo-ring-wrap",
                svg {
                    "aria-label": "Countdown progress ring",
                    view_box: "0 0 132 132",
                    class: "cw-donut-svg",
                    circle {
                        cx: "66",
                        cy: "66",
                        r: "{radius}",
                        fill: "none",
                        stroke: "var(--cw-border-strong)",
                        stroke_width: "8",
                    }
                    circle {
                        cx: "66",
                        cy: "66",
                        r: "{radius}",
                        fill: "none",
                        stroke: "var(--cw-accent-primary)",
                        stroke_width: "8",
                        stroke_linecap: "round",
                        stroke_dasharray: "{circum:.2}",
                        stroke_dashoffset: "{dash_offset:.2}",
                        transform: "rotate(-90 66 66)",
                    }
                }
                div {
                    class: "cw-pomo-center",
                    span {
                        class: "cw-mono cw-text-fg cw-tabular",
                        style: "font-size:22px;font-weight:800;",
                        "{mm_ss}"
                    }
                    span {
                        class: "cw-text-xs cw-text-muted",
                        if running() { "Running" } else { "Paused" }
                    }
                }
            }

            div {
                class: "cw-row",
                style: "gap:6px;",
                Button {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Standard,
                    onclick: move |_| remaining.set(remaining().saturating_sub(60)),
                    "-1m"
                }
                Button {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Accent,
                    left_icon: Some(if running() { IconName::Pause } else { IconName::Play }),
                    onclick: move |_| {
                        if rem == 0 {
                            remaining.set(total);
                            sessions.set(sessions() + 1);
                            running.set(true);
                        } else {
                            running.set(!running());
                        }
                    },
                    if running() { "Pause" } else { "Start" }
                }
                Button {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Subtle,
                    onclick: move |_| {
                        running.set(false);
                        remaining.set(total);
                    },
                    Icon { name: IconName::RotateCcw, size: 13 }
                }
            }
        }
    }
}
