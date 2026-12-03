use connect_widgets::{
    capture_chord_from_key, compute_harmony_swatches, compute_rotary_arc_path, map_levels_value,
    normalize_range_bounds, sanitize_pin_value, try_append_tag, validate_field,
    validate_form_fields, Button, ButtonVariant, Checkbox, ColorHarmonyStrip, ColorSwatchPicker,
    ColorSwatchPopover, ComboBox, ConnectThemeProvider, ControlSize, DropDownButton,
    FloatingButton, FloatingButtonMode, Form, FormField, HarmonyRule, HotkeyRecorder, IconName,
    LevelsHistogram, LevelsParams,
    MenuActionItem, PinInput, RadioGroup, RadioOption, RangeSlider, RatingControl, RotaryKnob,
    SelectOption, ShortcutChord, Slider, SplitButton, TagInput, TextBox, ToggleButton,
    ToggleSwitch, ValidationRule, XyVectorPad,
};
use dioxus::prelude::*;

#[component]
fn InputsShowcase() -> Element {
    rsx! {
        ConnectThemeProvider {
            Button {
                variant: ButtonVariant::Accent,
                size: ControlSize::Md,
                left_icon: Some(IconName::Send),
                "Submit Action"
            }
            ToggleButton {
                pressed: true,
                on_toggle: move |_| {},
                "Bookmarked"
            }
            FloatingButton {
                label: "Quick Refresh".to_string(),
                icon: IconName::RotateCcw,
            }
            FloatingButton {
                mode: FloatingButtonMode::Toggle,
                label: "Quick Palette".to_string(),
                icon: IconName::Palette,
                active: true,
            }
            SplitButton {
                label: "Deploy".to_string(),
                items: vec![MenuActionItem::new("staging", "Deploy Staging")],
                on_primary_click: move |_| {},
                on_select_item: move |_| {},
            }
            DropDownButton {
                label: "Format".to_string(),
                items: vec![MenuActionItem::new("json", "JSON")],
                on_select_item: move |_| {},
            }
            ToggleSwitch {
                checked: true,
                on_toggle: move |_| {},
                on_label: Some("Auto-save enabled".to_string()),
            }
            Checkbox {
                checked: false,
                indeterminate: true,
                label: Some("Select all modules".to_string()),
                on_change: move |_| {},
            }
            RadioGroup {
                label: Some("Density".to_string()),
                options: vec![
                    RadioOption::new("comfortable", "Comfortable"),
                    RadioOption::new("compact", "Compact"),
                ],
                value: "comfortable".to_string(),
                on_change: move |_| {},
            }
            ComboBox {
                label: Some("Runtime".to_string()),
                options: vec![
                    SelectOption::new("dioxus", "Dioxus 0.6"),
                    SelectOption::new("tokio", "Tokio Async"),
                ],
                value: "dioxus".to_string(),
                on_change: move |_| {},
            }
            Slider {
                label: Some("Master Level".to_string()),
                value_label: Some("68%".to_string()),
                value: 68.0,
                on_change: move |_| {},
            }
            RatingControl {
                label: Some("Polish".to_string()),
                value: 4,
                on_change: move |_| {},
            }
            ColorSwatchPicker {
                label: "Global Accent".to_string(),
                value: "#c97b63".to_string(),
                on_change: move |_| {},
            }
            RangeSlider {
                label: Some("Frequency Window".to_string()),
                value_label: Some("20% - 80%".to_string()),
                value: (20.0, 80.0),
                on_change: move |_| {},
            }
            TagInput {
                label: Some("Release Tags".to_string()),
                tags: vec!["rust".to_string(), "dioxus".to_string()],
                max_tags: Some(5),
                on_change: move |_| {},
            }
            PinInput {
                label: Some("Verification PIN".to_string()),
                length: 6,
                value: "482910".to_string(),
                on_change: move |_| {},
            }
            ColorSwatchPopover {
                value_hex: "#6366f1".to_string(),
                label: "Stop Swatch".to_string(),
                on_change: move |_| {},
            }
            RotaryKnob {
                label: "Bloom Gain".to_string(),
                value: 64.0,
                unit: "%".to_string(),
            }
            XyVectorPad {
                label: "Light Vector".to_string(),
                value: (25.0, -15.0),
            }
            HotkeyRecorder {
                label: Some("Export Shortcut".to_string()),
                value: ShortcutChord::new(true, false, true, "E"),
                on_change: move |_| {},
            }
            LevelsHistogram {
                bins: vec![0.2, 0.6, 0.8, 0.4],
                value: LevelsParams::default(),
            }
            ColorHarmonyStrip {
                seed_hex: "#38bdf8".to_string(),
                default_rule: HarmonyRule::Triadic,
            }
            Form {
                on_submit: move |_| {},
                error_summary: Some("Fix highlighted fields".to_string()),
                FormField {
                    label: "Service Email".to_string(),
                    required: true,
                    error: Some("Enter a valid email address".to_string()),
                    TextBox {
                        value: "bad-email".to_string(),
                        on_change: move |_| {},
                    }
                }
            }
        }
    }
}

#[test]
fn validates_range_tags_and_pin_helpers() {
    assert_eq!(normalize_range_bounds(90.0, 30.0, 0.0, 100.0), (90.0, 90.0));
    assert_eq!(normalize_range_bounds(-5.0, 120.0, 0.0, 100.0), (0.0, 100.0));

    let base = vec!["rust".to_string()];
    assert!(try_append_tag(&base, "RUST", Some(4), false).is_none());
    let added = try_append_tag(&base, " wasm, ", Some(4), false).expect("appended tag");
    assert_eq!(added, vec!["rust".to_string(), "wasm".to_string()]);

    assert_eq!(sanitize_pin_value("48a-29!1099", 6, true), "482910");
    assert_eq!(sanitize_pin_value("ab-12z", 4, false), "AB12");

    let email_rules = [ValidationRule::required(), ValidationRule::email()];
    assert!(validate_field("", &email_rules).is_some());
    assert!(validate_field("invalid@", &email_rules).is_some());
    assert!(validate_field("dev@connect.rs", &email_rules).is_none());
    assert!(validate_field("50", &[ValidationRule::range(1.0, 32.0)]).is_some());
    assert!(validate_field("16", &[ValidationRule::range(1.0, 32.0)]).is_none());
    let batch = validate_form_fields(&[
        ("name", "ab", &[ValidationRule::min_len(3)]),
        ("mail", "ok@host.io", &[ValidationRule::email()]),
    ]);
    assert_eq!(batch.len(), 1);
    assert_eq!(batch[0].0, "name");
}

#[test]
fn renders_all_basic_input_controls() {
    let mut vdom = VirtualDom::new(InputsShowcase);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("Submit Action"));
    assert!(html.contains("cw-btn-accent"));
    assert!(html.contains("cw-floating-btn"));
    assert!(html.contains("data-mode=\"action\""));
    assert!(html.contains("data-mode=\"toggle\""));
    assert!(html.contains("Quick Palette"));
    assert!(html.contains("Auto-save enabled"));
    assert!(html.contains("aria-checked=\"mixed\""));
    assert!(html.contains("Dioxus 0.6"));
    assert!(html.contains("Global Accent"));
    assert!(html.contains("Frequency Window"));
    assert!(html.contains("2 / 5"));
    assert!(html.contains("Verification PIN"));
    assert!(html.contains("Stop Swatch"));
    assert!(!html.contains("type=\"color\""));
    assert!(html.contains("Bloom Gain"));
    assert!(html.contains("64.0%"));
    assert!(html.contains("Light Vector"));
    assert!(compute_rotary_arc_path(0.0, 36.0, 36.0, 27.0).is_empty());
    assert!(compute_rotary_arc_path(0.75, 36.0, 36.0, 27.0).starts_with("M "));
    assert!(html.contains("Export Shortcut"));
    assert!(capture_chord_from_key(true, false, false, false, &Key::Control).is_none());
    let chord = capture_chord_from_key(true, false, true, false, &Key::Character("k".into()))
        .expect("captured chord");
    assert_eq!(chord.to_display_string(), "Ctrl+Shift+K");
    assert!(html.contains("Luminance Input Levels"));
    assert!(html.contains("Color Harmony Generator"));
    assert_eq!(compute_harmony_swatches("#38bdf8", HarmonyRule::Triadic).len(), 3);
    assert!((map_levels_value(0.0, LevelsParams::default()) - 0.0).abs() < 1e-6);
    assert!((map_levels_value(255.0, LevelsParams::default()) - 1.0).abs() < 1e-6);
    assert!(html.contains("Fix highlighted fields"));
    assert!(html.contains("Service Email"));
    assert!(html.contains("data-invalid=\"true\""));
}
