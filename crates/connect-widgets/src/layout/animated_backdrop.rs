use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

use super::backdrop_script::build_backdrop_init_script;
use crate::theme::{use_connect_theme, BackdropSettings, BackdropStyle};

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
    let show_orbs = match cfg.style {
        BackdropStyle::Ambient => intensity_norm,
        BackdropStyle::Bokeh => (intensity_norm * 0.62).clamp(0.12, 0.68),
        BackdropStyle::Stars | BackdropStyle::Fireflies => {
            (intensity_norm * 0.54).clamp(0.10, 0.60)
        }
        BackdropStyle::Particles | BackdropStyle::Bubbles | BackdropStyle::Petals => {
            (intensity_norm * 0.48).clamp(0.10, 0.55)
        }
        BackdropStyle::Snow => (intensity_norm * 0.44).clamp(0.08, 0.50),
    };

    let dur_1 = 20.0 / speed_norm;
    let dur_2 = 25.0 / speed_norm;
    let dur_3 = 22.0 / speed_norm;
    let inline_vars = format!(
        "--cw-bd-orb-alpha:{show_orbs:.2};--cw-bd-dur-1:{dur_1:.1}s;\
         --cw-bd-dur-2:{dur_2:.1}s;--cw-bd-dur-3:{dur_3:.1}s;{style}"
    );

    rsx! {
        div {
            aria_hidden: "true",
            "data-cw-backdrop-id": "{host_id}",
            "data-fullscreen": "{fullscreen}",
            "data-style": "{cfg.style.as_id()}",
            "data-intensity": "{intensity_norm:.2}",
            "data-speed": "{speed_norm:.2}",
            "data-mouse": "{cfg.mouse_reactive}",
            "data-mode": "{mode_str}",
            "data-rgb": "{pal.rgb}",
            "data-light-rgb": "{pal.light_rgb}",
            "data-reduced": "{reduced}",
            class: "cw-backdrop-stage {class}",
            style: "{inline_vars}",
            div {
                class: "cw-backdrop-orbs",
                div { class: "cw-bd-orb cw-bd-orb-1" }
                div { class: "cw-bd-orb cw-bd-orb-2" }
                div { class: "cw-bd-orb cw-bd-orb-3" }
                div { class: "cw-bd-cursor-glow" }
            }
            canvas { class: "cw-backdrop-canvas" }
        }
    }
}
