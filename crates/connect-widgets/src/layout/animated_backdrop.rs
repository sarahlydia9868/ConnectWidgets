use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

use super::backdrop_script::build_backdrop_init_script;
use crate::theme::{use_connect_theme, BackdropSettings};

static NEXT_BACKDROP_ID: AtomicU64 = AtomicU64::new(1);

#[component]
pub fn AnimatedBackdrop(
    #[props(default)] settings: Option<BackdropSettings>,
    #[props(default = false)] fullscreen: bool,
    #[props(default)] class: String,
    #[props(default)] style: String,
) -> Element {
    let theme = use_connect_theme();
    let host_id = use_hook(|| format!("cw-bd-{}", NEXT_BACKDROP_ID.fetch_add(1, Ordering::Relaxed)));
    let id_for_effect = host_id.clone();

    use_effect(move || {
        let script = build_backdrop_init_script(&id_for_effect);
        let _ = document::eval(&script);
    });

    let cfg = settings.unwrap_or_else(|| *theme.backdrop.read()).normalized();
    let mode_str = (*theme.mode.read()).as_str();
    let reduced = *theme.reduced_motion.read();
    let pal = theme.palette();

    let intensity_norm = (cfg.intensity_pct / 100.0).clamp(0.1, 1.0);
    let speed_norm = (cfg.speed_pct / 100.0).clamp(0.2, 2.0);

    rsx! {
        div {
            aria_hidden: "true",
            "data-cw-backdrop-id": "{host_id}",
            "data-fullscreen": "{fullscreen}",
            "data-ambient": "{cfg.ambient_enabled}",
            "data-style": "{cfg.style.as_id()}",
            "data-mouse-effect": "{cfg.mouse_effect.as_id()}",
            "data-intensity": "{intensity_norm:.2}",
            "data-speed": "{speed_norm:.2}",
            "data-mouse": "{cfg.mouse_reactive}",
            "data-pause-blur": "{cfg.pause_on_blur}",
            "data-mode": "{mode_str}",
            "data-rgb": "{pal.rgb}",
            "data-light-rgb": "{pal.light_rgb}",
            "data-reduced": "{reduced}",
            class: "cw-backdrop-stage {class}",
            style: "{style}",
            canvas { class: "cw-backdrop-canvas" }
        }
    }
}
