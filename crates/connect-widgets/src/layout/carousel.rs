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

#[component]
pub fn Carousel(
    slides: Vec<CarouselSlide>,
    #[props(default = 0)] default_index: usize,
    #[props(default)] on_change: Option<EventHandler<usize>>,
) -> Element {
    let active = use_signal(|| default_index);

    if slides.is_empty() {
        return rsx! {};
    }

    let len = slides.len();
    let idx = active().min(len - 1);
    let offset_pct = -(idx as f64) * 100.0;

    let step_to = move |mut sig: Signal<usize>, next: usize| {
        sig.set(next);
        if let Some(cb) = &on_change {
            cb.call(next);
        }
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
                style: "transform:translate3d({offset_pct:.1}%, 0, 0);",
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
