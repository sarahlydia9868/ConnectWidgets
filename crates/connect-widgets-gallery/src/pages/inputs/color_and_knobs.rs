use connect_widgets::{
    use_connect_theme, GradientBarEditor, GradientSpec, HotkeyRecorder, HsvColorPicker, HsvaColor,
    RotaryKnob, ShortcutChord, XyVectorPad,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn ColorStudioDemoSection() -> Element {
    let mut theme = use_connect_theme();
    let mut hsv = use_signal(|| HsvaColor::from_hex("#38bdf8", 0.92));
    let mut gradient = use_signal(GradientSpec::default);
    let mut bloom_gain = use_signal(|| 64.0_f64);
    let mut filter_cutoff = use_signal(|| 420.0_f64);
    let mut reverb_mix = use_signal(|| 28.0_f64);
    let mut light_vec = use_signal(|| (24.0_f64, -18.0_f64));
    let mut export_chord = use_signal(|| ShortcutChord::new(true, false, true, "E"));
    let mut play_chord = use_signal(|| ShortcutChord::new(false, false, false, "Space"));

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "HsvColorPicker & GradientBarEditor".to_string(),
            code: "HsvColorPicker { value: hsv(), on_change: Some(EventHandler::new(move |c| hsv.set(c))) }\nGradientBarEditor { value: gradient(), on_change: Some(EventHandler::new(move |g| gradient.set(g))) }".to_string(),
            div {
                class: "cw-grid-2 cw-w-full",
                HsvColorPicker {
                    value: hsv(),
                    on_change: Some(EventHandler::new(move |next: HsvaColor| {
                        hsv.set(next);
                        theme.set_custom_accent(next.to_hex());
                    })),
                }
                GradientBarEditor {
                    value: gradient(),
                    on_change: Some(EventHandler::new(move |next| gradient.set(next))),
                }
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "RotaryKnob, XyVectorPad & HotkeyRecorder".to_string(),
            code: "RotaryKnob { label: \"Gain\".into(), value: gain(), min: 0.0, max: 100.0, unit: \"%\".into() }\nXyVectorPad { label: \"Offset\".into(), value: vec2() }".to_string(),
            div {
                class: "cw-row-between cw-w-full",
                style: "flex-wrap:wrap;gap:24px;padding:8px 12px;",
                div {
                    class: "cw-row-wrap",
                    style: "gap:26px;",
                    RotaryKnob {
                        label: "Gain".to_string(),
                        value: bloom_gain(),
                        min: 0.0,
                        max: 100.0,
                        default_value: Some(50.0),
                        unit: "%".to_string(),
                        on_change: Some(EventHandler::new(move |v| bloom_gain.set(v))),
                    }
                    RotaryKnob {
                        label: "Cutoff".to_string(),
                        value: filter_cutoff(),
                        min: 80.0,
                        max: 1200.0,
                        default_value: Some(420.0),
                        unit: "Hz".to_string(),
                        on_change: Some(EventHandler::new(move |v| filter_cutoff.set(v))),
                    }
                    RotaryKnob {
                        label: "Mix".to_string(),
                        value: reverb_mix(),
                        min: 0.0,
                        max: 100.0,
                        default_value: Some(25.0),
                        unit: "%".to_string(),
                        on_change: Some(EventHandler::new(move |v| reverb_mix.set(v))),
                    }
                }
                XyVectorPad {
                    label: "2D Vector".to_string(),
                    value: light_vec(),
                    x_range: (-100.0, 100.0),
                    y_range: (-100.0, 100.0),
                    on_change: Some(EventHandler::new(move |pt| light_vec.set(pt))),
                }
            }
            div {
                class: "cw-grid-2 cw-w-full",
                HotkeyRecorder {
                    label: Some("Export Shortcut".to_string()),
                    value: export_chord(),
                    on_change: move |c| export_chord.set(c),
                }
                HotkeyRecorder {
                    label: Some("Play / Pause Shortcut".to_string()),
                    value: play_chord(),
                    on_change: move |c| play_chord.set(c),
                }
            }
        }
    }
}
