use connect_widgets::{
    evaluate_eq_response_db, EqBand, EqBandKind, ParametricEqGraph, SpectrumBars, SubtitleCue,
    SubtitleCueEditor, TimelineMarker, TimelineMarkerBar, TransportControlBar,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn MediaTransportDemoSection() -> Element {
    let mut cur_time = use_signal(|| 4.5_f64);
    let mut playing = use_signal(|| false);
    let mut looping = use_signal(|| true);
    let mut speed = use_signal(|| 1.0_f64);
    let mut markers = use_signal(|| {
        vec![
            TimelineMarker::new("m1", 1.2, "Intro", "#38bdf8"),
            TimelineMarker::new("m2", 5.0, "Beat Drop", "#a855f7"),
            TimelineMarker::new("m3", 10.4, "Key Reveal", "#10b981"),
            TimelineMarker::new("m4", 14.2, "Outro", "#f59e0b"),
        ]
    });
    let mut cues = use_signal(|| {
        vec![
            SubtitleCue::new("c1", 0.5, 4.0, "Narrator", "Welcome to the Liquid Glass NLE deck."),
            SubtitleCue::new("c2", 4.1, 9.5, "Director", "Scrub SMPTE frames or jump between chapter pins."),
            SubtitleCue::new("c3", 9.8, 15.5, "Narrator", "Export frame-accurate WebVTT captions directly."),
        ]
    });
    let mut bands = use_signal(|| {
        vec![
            EqBand::new("b1", EqBandKind::LowShelf, 0.16, 4.5),
            EqBand::new("b2", EqBandKind::Peaking, 0.44, -3.5).with_q(1.8),
            EqBand::new("b3", EqBandKind::Peaking, 0.68, 6.0).with_q(1.5),
            EqBand::new("b4", EqBandKind::HighShelf, 0.88, 3.0),
        ]
    });

    let active_bands = bands();
    let t_phase = cur_time();
    let magnitudes: Vec<f32> = (0..32)
        .map(|i| {
            let norm = (i as f64) / 31.0;
            let base = 0.48 + 0.22 * ((norm * 9.0 + t_phase * 1.7).sin());
            let eq_gain = evaluate_eq_response_db(&active_bands, norm) / 36.0;
            (base + eq_gain).clamp(0.06, 0.98) as f32
        })
        .collect();

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "TransportControlBar, ParametricEqGraph & SpectrumBars".to_string(),
            description: "SMPTE HH:MM:SS:FF frame-stepping transport deck paired with a 4-band Parametric EQ curve and live EQ-shaped 32-band spectrum analyzer.".to_string(),
            code: "TransportControlBar { current_time: t(), duration_secs: 16.0, fps: 24 }\nParametricEqGraph { bands: bands(), on_change: Some(EventHandler::new(move |b| bands.set(b))) }\nSpectrumBars { magnitudes }".to_string(),
            div {
                class: "cw-stack-md cw-w-full",
                TransportControlBar {
                    current_time: cur_time(),
                    duration_secs: 16.0,
                    fps: 24,
                    is_playing: playing(),
                    loop_enabled: looping(),
                    speed_rate: speed(),
                    on_toggle_play: Some(EventHandler::new(move |p| playing.set(p))),
                    on_seek: Some(EventHandler::new(move |t| cur_time.set(t))),
                    on_toggle_loop: Some(EventHandler::new(move |l| looping.set(l))),
                    on_change_speed: Some(EventHandler::new(move |s| speed.set(s))),
                }
                ParametricEqGraph {
                    label: "Master Bus 4-Band Parametric EQ".to_string(),
                    bands: bands(),
                    on_change: Some(EventHandler::new(move |next| bands.set(next))),
                }
                SpectrumBars {
                    magnitudes,
                    height_px: 82.0,
                }
                TimelineMarkerBar {
                    markers: markers(),
                    duration_secs: 16.0,
                    current_time: cur_time(),
                    on_seek: Some(EventHandler::new(move |t| cur_time.set(t))),
                    on_change_markers: Some(EventHandler::new(move |next| markers.set(next))),
                }
                SubtitleCueEditor {
                    cues: cues(),
                    current_time: cur_time(),
                    on_seek: Some(EventHandler::new(move |t| cur_time.set(t))),
                    on_change: Some(EventHandler::new(move |next| cues.set(next))),
                }
            }
        }
    }
}
