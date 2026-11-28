use dioxus::prelude::*;

use crate::feedback::{BadgeSeverity, InfoBadge};
use crate::icons::{Icon, IconName};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CarouselSlide {
    pub id: String,
    pub badge: Option<String>,
    pub title: String,
    pub subtitle: String,
    pub accent_hex: String,
}

impl CarouselSlide {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        subtitle: impl Into<String>,
        accent_hex: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            badge: None,
            title: title.into(),
            subtitle: subtitle.into(),
            accent_hex: accent_hex.into(),
        }
    }

    pub fn with_badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

pub fn wrap_carousel_index(current: usize, delta: isize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let n = len as isize;
    (((current as isize) + delta).rem_euclid(n)) as usize
}

pub fn resolve_carousel_swipe(dx: f64, threshold: f64) -> isize {
    let limit = threshold.abs().max(12.0);
    if dx <= -limit {
        1
    } else if dx >= limit {
        -1
    } else {
        0
    }
}

#[component]
pub fn Carousel(
    slides: Vec<CarouselSlide>,
    #[props(default = 0)] default_index: usize,
    #[props(default)] on_change: Option<EventHandler<usize>>,
) -> Element {
    let active = use_signal(|| default_index);
    let mut drag_start_x: Signal<Option<f64>> = use_signal(|| None);
    let mut drag_dx = use_signal(|| 0.0_f64);

    if slides.is_empty() {
        return rsx! {};
    }

    let len = slides.len();
    let idx = active().min(len - 1);
    let offset_pct = -(idx as f64) * 100.0;
    let is_dragging = drag_start_x().is_some();
    let dx = drag_dx();

    let step_to = move |mut sig: Signal<usize>, next: usize| {
        sig.set(next);
        if let Some(cb) = &on_change {
            cb.call(next);
        }
    };

    let mut finish_drag = move || {
        if drag_start_x().is_some() {
            let delta = resolve_carousel_swipe(drag_dx(), 44.0);
            drag_start_x.set(None);
            drag_dx.set(0.0);
            if delta != 0 {
                let cur = active().min(len - 1);
                step_to(active, wrap_carousel_index(cur, delta, len));
            }
        }
    };

    let track_style = if is_dragging {
        format!(
            "transform:translate3d(calc({offset_pct:.1}% + {dx:.1}px), 0, 0);\
             transition:none;cursor:var(--cw-cursor-grabbing);user-select:none;"
        )
    } else {
        format!(
            "transform:translate3d({offset_pct:.1}%, 0, 0);cursor:var(--cw-cursor-grab);user-select:none;"
        )
    };

    rsx! {
        div {
            role: "region",
            tabindex: "0",
            aria_roledescription: "carousel",
            aria_label: "Interactive media carousel",
            class: "cw-carousel",
            onkeydown: move |evt| {
                match evt.key() {
                    Key::ArrowLeft => {
                        evt.prevent_default();
                        step_to(active, wrap_carousel_index(active(), -1, len));
                    }
                    Key::ArrowRight => {
                        evt.prevent_default();
                        step_to(active, wrap_carousel_index(active(), 1, len));
                    }
                    _ => {}
                }
            },

            div {
                class: "cw-carousel-track",
                style: "{track_style}",
                onmousedown: move |evt| {
                    drag_start_x.set(Some(evt.data().client_coordinates().x));
                    drag_dx.set(0.0);
                },
                onmousemove: move |evt| {
                    if let Some(sx) = drag_start_x() {
                        if evt.data().held_buttons().is_empty() {
                            finish_drag();
                        } else {
                            drag_dx.set(evt.data().client_coordinates().x - sx);
                        }
                    }
                },
                onmouseup: move |_| finish_drag(),
                onmouseleave: move |_| finish_drag(),
                ontouchstart: move |evt| {
                    if let Some(t) = evt.data().touches().first() {
                        drag_start_x.set(Some(t.client_coordinates().x));
                        drag_dx.set(0.0);
                    }
                },
                ontouchmove: move |evt| {
                    if let (Some(sx), Some(t)) = (drag_start_x(), evt.data().touches().first()) {
                        drag_dx.set(t.client_coordinates().x - sx);
                    }
                },
                ontouchend: move |_| finish_drag(),
                ontouchcancel: move |_| {
                    drag_start_x.set(None);
                    drag_dx.set(0.0);
                },
                for slide in slides.iter() {
                    div {
                        key: "{slide.id}",
                        class: "cw-carousel-slide",
                        style: "background:radial-gradient(circle at 22% 28%, {slide.accent_hex}44, transparent 62%);",
                        if let Some(b) = &slide.badge {
                            div {
                                style: "align-self:flex-start;",
                                InfoBadge { value: b.clone(), severity: BadgeSeverity::Accent }
                            }
                        }
                        h3 {
                            class: "cw-text-fg",
                            style: "font-size:20px;font-weight:800;margin:0;letter-spacing:-0.02em;",
                            "{slide.title}"
                        }
                        p {
                            class: "cw-text-xs cw-text-muted",
                            style: "margin:0;max-width:520px;line-height:1.55;",
                            "{slide.subtitle}"
                        }
                    }
                }
            }

            button {
                r#type: "button",
                aria_label: "Previous slide",
                class: "cw-carousel-nav cw-carousel-prev cw-flyout",
                onclick: move |_| step_to(active, wrap_carousel_index(idx, -1, len)),
                Icon { name: IconName::ChevronLeft, size: 16 }
            }
            button {
                r#type: "button",
                aria_label: "Next slide",
                class: "cw-carousel-nav cw-carousel-next cw-flyout",
                onclick: move |_| step_to(active, wrap_carousel_index(idx, 1, len)),
                Icon { name: IconName::ChevronRight, size: 16 }
            }

            div {
                class: "cw-carousel-dots cw-flyout",
                for i in 0..len {
                    button {
                        key: "cd-{i}",
                        r#type: "button",
                        aria_label: "Slide {i + 1}",
                        "data-active": "{i == idx}",
                        class: "cw-tour-dot",
                        onclick: move |_| step_to(active, i),
                    }
                }
            }
        }
    }
}
