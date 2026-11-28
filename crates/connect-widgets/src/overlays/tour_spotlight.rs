use dioxus::prelude::*;

use crate::feedback::{BadgeSeverity, InfoBadge};
use crate::icons::{Icon, IconName};
use crate::inputs::{Button, ButtonVariant, ControlSize};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TourStep {
    pub id: String,
    pub title: String,
    pub description: String,
    pub icon: Option<IconName>,
    pub badge: Option<String>,
}

impl TourStep {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: description.into(),
            icon: None,
            badge: None,
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

#[component]
pub fn TourSpotlightCard(
    #[props(default = true)] is_open: bool,
    steps: Vec<TourStep>,
    #[props(default = 0)] active_step: usize,
    #[props(default)] on_step_change: Option<EventHandler<usize>>,
    #[props(default)] on_finish: Option<EventHandler<()>>,
) -> Element {
    let mut prev_prop = use_signal(|| active_step);
    let mut live_idx = use_signal(|| active_step);

    if *prev_prop.peek() != active_step {
        prev_prop.set(active_step);
        live_idx.set(active_step);
    }

    if !is_open || steps.is_empty() {
        return rsx! {};
    }

    let total = steps.len();
    let idx = live_idx().min(total - 1);
    let step = &steps[idx];
    let is_last = idx + 1 >= total;

    let go_to = move |mut sig: Signal<usize>, next: usize| {
        sig.set(next);
        if let Some(cb) = &on_step_change {
            cb.call(next);
        }
    };

    rsx! {
        div {
            role: "dialog",
            aria_label: "Guided feature walkthrough",
            class: "cw-tour-card cw-flyout cw-anim-pop",
            div {
                class: "cw-row-between",
                div {
                    class: "cw-row",
                    style: "gap:9px;",
                    if let Some(ic) = step.icon {
                        span {
                            style: "width:30px;height:30px;border-radius:10px;background:rgba(var(--cw-accent-rgb),0.18);\
                                    border:1px solid rgba(var(--cw-accent-border-rgb),0.4);display:flex;align-items:center;justify-content:center;",
                            Icon { name: ic, size: 15, class: "cw-text-accent".to_string() }
                        }
                    }
                    span { class: "cw-mono cw-text-xs cw-text-muted", "Step {idx + 1} of {total}" }
                }
                if let Some(b) = &step.badge {
                    InfoBadge { value: b.clone(), severity: BadgeSeverity::Accent }
                }
            }

            div {
                key: "{step.id}",
                class: "cw-stack-xs cw-anim-fade",
                h4 { class: "cw-text-sm cw-text-fg", style: "margin:0;font-weight:800;", "{step.title}" }
                p { class: "cw-text-xs cw-text-muted", style: "margin:0;line-height:1.5;", "{step.description}" }
            }

            div {
                class: "cw-row-between",
                div {
                    class: "cw-row",
                    style: "gap:5px;",
                    for dot_i in 0..total {
                        button {
                            key: "dot-{dot_i}",
                            r#type: "button",
                            aria_label: "Go to tour step {dot_i + 1}",
                            "data-active": "{dot_i == idx}",
                            class: "cw-tour-dot",
                            onclick: move |_| go_to(live_idx, dot_i),
                        }
                    }
                }

                div {
                    class: "cw-row",
                    style: "gap:6px;",
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        onclick: move |_| {
                            if let Some(cb) = &on_finish {
                                cb.call(());
                            }
                        },
                        "Skip"
                    }
                    if idx > 0 {
                        Button {
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Standard,
                            onclick: move |_| go_to(live_idx, idx.saturating_sub(1)),
                            "Back"
                        }
                    }
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Accent,
                        onclick: move |_| {
                            if is_last {
                                if let Some(cb) = &on_finish {
                                    cb.call(());
                                }
                            } else {
                                go_to(live_idx, idx + 1);
                            }
                        },
                        if is_last { "Finish" } else { "Next" }
                    }
                }
            }
        }
    }
}
