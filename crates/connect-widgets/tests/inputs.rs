use connect_widgets::{
    Button, ButtonVariant, Checkbox, ColorSwatchPicker, ComboBox, ConnectThemeProvider,
    ControlSize, DropDownButton, IconName, MenuActionItem, RadioGroup, RadioOption, RatingControl,
    SelectOption, Slider, SplitButton, ToggleButton, ToggleSwitch,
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
        }
    }
}

#[test]
fn renders_all_basic_input_controls() {
    let mut vdom = VirtualDom::new(InputsShowcase);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("Submit Action"));
    assert!(html.contains("cw-btn-accent"));
    assert!(html.contains("Auto-save enabled"));
    assert!(html.contains("aria-checked=\"mixed\""));
    assert!(html.contains("Dioxus 0.6"));
    assert!(html.contains("Global Accent"));
}
