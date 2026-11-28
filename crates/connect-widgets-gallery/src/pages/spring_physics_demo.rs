use connect_widgets::{
    ParticleEmitterCard, SafeFrameViewportCard, SpringConfig, SpringPhysicsPlayground,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn SpringPhysicsDemoSection() -> Element {
    let mut spring_cfg = use_signal(|| SpringConfig::new(260.0, 13.0, 1.0));

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "SpringPhysicsPlayground & ParticleEmitterCard".to_string(),
            description: "Analytical damped harmonic oscillator solver (underdamped, critical, overdamped) with settling-time readout alongside a deterministic 2D ballistic VFX particle emitter.".to_string(),
            code: "SpringPhysicsPlayground {\n    config: spring_cfg(),\n    on_change: Some(EventHandler::new(move |c| spring_cfg.set(c))),\n}\nParticleEmitterCard { count: 28, spread_deg: 95.0, gravity: 110.0 }".to_string(),
            div {
                class: "cw-grid-2 cw-w-full",
                SpringPhysicsPlayground {
                    config: spring_cfg(),
                    on_change: Some(EventHandler::new(move |next| spring_cfg.set(next))),
                }
                ParticleEmitterCard {
                    count: 28,
                    spread_deg: 95.0,
                    gravity: 110.0,
                }
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "SafeFrameOverlay & SafeFrameViewportCard".to_string(),
            description: "Broadcast SMPTE Action Safe (90%), Title Safe (80%), Rule-of-Thirds grid, center crosshair, and 2.35:1 Cinemascope matte guides.".to_string(),
            code: "SafeFrameViewportCard {}".to_string(),
            SafeFrameViewportCard {}
        }
    }
}
