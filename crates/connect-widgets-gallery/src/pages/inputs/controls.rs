use connect_widgets::{
    BadgeSeverity, Button, ButtonVariant, Checkbox, ComboBox, ControlSize, DropDownButton,
    FloatingButton, FloatingButtonMode, HyperlinkButton, IconButton, IconName, InfoBadge,
    MenuActionItem, RadioGroup, RadioOption, RangeSlider, RatingControl, SelectOption, Slider,
    SplitButton, ToggleButton, ToggleSwitch,
};
use dioxus::prelude::*;

use crate::sample_card::{ControlSampleCard, SampleGrid};

#[component]
pub fn BasicControlsSection() -> Element {
    let mut btn_variant = use_signal(|| ButtonVariant::Accent);
    let mut btn_size = use_signal(|| ControlSize::Md);
    let mut btn_loading = use_signal(|| false);
    let mut bookmarked = use_signal(|| true);
    let mut float_action_log = use_signal(|| "Click an action".to_string());
    let mut float_toggles = use_signal(|| vec!["palette".to_string()]);
    let mut split_status = use_signal(|| "Ready".to_string());

    let mut checks = use_signal(|| [true, false, true]);
    let mut auto_save = use_signal(|| true);
    let mut density = use_signal(|| "comfortable".to_string());
    let mut stack = use_signal(|| "dioxus".to_string());
    let mut volume = use_signal(|| 68.0_f64);
    let mut freq_band = use_signal(|| (24.0_f64, 78.0_f64));
    let mut rating = use_signal(|| 4_u8);

    let c = checks();
    let all_checked = c.iter().all(|v| *v);
    let some_checked = !all_checked && c.iter().any(|v| *v);

    let var_val = btn_variant().as_label().to_string();
    let size_val = btn_size().as_label().to_string();

    rsx! {
        SampleGrid {
            ControlSampleCard {
                title: "Button & IconButton".to_string(),
                options_slot: Some(rsx! {
                    div {
                        class: "cw-stack-sm",
                        ComboBox {
                            label: Some("Variant".to_string()),
                            options: vec![
                                SelectOption::new("accent", "Accent"),
                                SelectOption::new("standard", "Standard"),
                                SelectOption::new("subtle", "Subtle"),
                                SelectOption::new("outline", "Outline"),
                                SelectOption::new("danger", "Danger"),
                            ],
                            value: var_val.clone(),
                            on_change: move |v: String| {
                                btn_variant.set(match v.as_str() {
                                    "standard" => ButtonVariant::Standard,
                                    "subtle" => ButtonVariant::Subtle,
                                    "outline" => ButtonVariant::Outline,
                                    "danger" => ButtonVariant::Danger,
                                    _ => ButtonVariant::Accent,
                                });
                            },
                        }
                        ComboBox {
                            label: Some("Size".to_string()),
                            options: vec![
                                SelectOption::new("sm", "Small (sm)"),
                                SelectOption::new("md", "Medium (md)"),
                                SelectOption::new("lg", "Large (lg)"),
                            ],
                            value: size_val.clone(),
                            on_change: move |v: String| {
                                btn_size.set(match v.as_str() {
                                    "sm" => ControlSize::Sm,
                                    "lg" => ControlSize::Lg,
                                    _ => ControlSize::Md,
                                });
                            },
                        }
                        ToggleSwitch {
                            checked: btn_loading(),
                            on_toggle: move |v| btn_loading.set(v),
                            on_label: Some("Loading".to_string()),
                            off_label: Some("Idle".to_string()),
                        }
                    }
                }),
                code: format!(
                    "Button {{\n    variant: ButtonVariant::{:?},\n    size: ControlSize::{:?},\n    loading: {},\n    left_icon: Some(IconName::Send),\n    \"Submit\"\n}}",
                    btn_variant(),
                    btn_size(),
                    btn_loading()
                ),
                Button {
                    variant: btn_variant(),
                    size: btn_size(),
                    loading: btn_loading(),
                    left_icon: Some(IconName::Send),
                    "Submit"
                }
                Button {
                    variant: ButtonVariant::Standard,
                    size: btn_size(),
                    left_icon: Some(IconName::Plus),
                    "Create"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: btn_size(),
                    left_icon: Some(IconName::Download),
                    "Export"
                }
                IconButton {
                    variant: ButtonVariant::Danger,
                    size: btn_size(),
                    label: "Delete item".to_string(),
                    icon: IconName::Trash,
                }
            }

            ControlSampleCard {
                title: "FloatingButton".to_string(),
                code: "FloatingButton { label: \"Refresh\".into(), icon: IconName::RotateCcw, onclick: move |_| {} }\nFloatingButton { mode: FloatingButtonMode::Toggle, label: \"Palette\".into(), icon: IconName::Palette, active: on(), on_toggle: move |v| on.set(v) }".to_string(),
                div {
                    class: "cw-stack-md cw-w-full",
                    div {
                        class: "cw-stack-xs",
                        div {
                            class: "cw-row-between",
                            span { class: "cw-text-xs cw-text-muted", style: "font-weight:600;", "Action" }
                            InfoBadge {
                                value: float_action_log(),
                                severity: if float_action_log().starts_with("Triggered") {
                                    BadgeSeverity::Accent
                                } else {
                                    BadgeSeverity::Neutral
                                },
                            }
                        }
                        div {
                            class: "cw-row-wrap",
                            style: "gap:10px;",
                            for (lbl, ic) in [
                                ("Refresh", IconName::RotateCcw),
                                ("Download", IconName::Download),
                                ("Share", IconName::Send),
                            ] {
                                FloatingButton {
                                    key: "{lbl}",
                                    mode: FloatingButtonMode::Action,
                                    label: lbl.to_string(),
                                    icon: ic,
                                    onclick: move |_| float_action_log.set(format!("Triggered: {lbl}")),
                                }
                            }
                        }
                    }
                    div {
                        class: "cw-stack-xs",
                        span { class: "cw-text-xs cw-text-muted", style: "font-weight:600;", "Toggle" }
                        div {
                            class: "cw-row-wrap",
                            style: "gap:10px;",
                            for (id, lbl, ic) in [
                                ("tasks", "Tasks", IconName::CheckCircle),
                                ("media", "Media", IconName::Volume),
                                ("effects", "Effects", IconName::Sliders),
                                ("palette", "Palette", IconName::Palette),
                                ("alerts", "Alerts", IconName::Bell),
                                ("display", "Display", IconName::AppWindow),
                            ] {
                                {
                                    let is_on = float_toggles.read().iter().any(|x| x == id);
                                    rsx! {
                                        FloatingButton {
                                            key: "{id}",
                                            mode: FloatingButtonMode::Toggle,
                                            label: lbl.to_string(),
                                            icon: ic,
                                            active: is_on,
                                            on_toggle: move |next| {
                                                let mut cur = float_toggles.write();
                                                if next {
                                                    if !cur.iter().any(|x| x == id) {
                                                        cur.push(id.to_string());
                                                    }
                                                } else {
                                                    cur.retain(|x| x != id);
                                                }
                                            },
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            ControlSampleCard {
                title: "SplitButton, DropDownButton & ToggleButton".to_string(),
                code: "SplitButton {\n    label: \"Deploy\",\n    items: vec![MenuActionItem::new(\"staging\", \"Deploy Staging\")],\n    on_primary_click: move |_| {},\n    on_select_item: move |id| {},\n}".to_string(),
                SplitButton {
                    label: "Deploy".to_string(),
                    icon: Some(IconName::Rocket),
                    items: vec![
                        MenuActionItem::new("Staging", "Deploy Staging"),
                        MenuActionItem::new("Canary", "Deploy Canary"),
                    ],
                    on_primary_click: move |_| split_status.set("Deployed Production".to_string()),
                    on_select_item: move |id| split_status.set(format!("Deployed {id}")),
                }
                DropDownButton {
                    label: "Format".to_string(),
                    items: vec![
                        MenuActionItem::new("TOML", "TOML"),
                        MenuActionItem::new("JSON", "JSON"),
                    ],
                    on_select_item: move |id| split_status.set(format!("Selected {id}")),
                }
                ToggleButton {
                    pressed: bookmarked(),
                    left_icon: Some(IconName::Bookmark),
                    on_toggle: move |v| bookmarked.set(v),
                    if bookmarked() { "Bookmarked" } else { "Bookmark" }
                }
                HyperlinkButton {
                    onclick: move |_| split_status.set("Opened Docs".to_string()),
                    "Docs"
                }
                InfoBadge {
                    value: split_status(),
                    severity: if split_status() == "Ready" || split_status().starts_with("Deployed") {
                        BadgeSeverity::Success
                    } else {
                        BadgeSeverity::Accent
                    },
                }
            }

            ControlSampleCard {
                title: "Checkbox, ToggleSwitch & RadioGroup".to_string(),
                code: "Checkbox {\n    checked: all_checked,\n    indeterminate: some_checked,\n    label: Some(\"Select all\".into()),\n    on_change: move |next| {},\n}".to_string(),
                div {
                    class: "cw-grid-3",
                    div {
                        class: "cw-stack-sm",
                        Checkbox {
                            checked: all_checked,
                            indeterminate: some_checked,
                            label: Some("Select all".to_string()),
                            on_change: move |next| checks.set([next, next, next]),
                        }
                        div {
                            class: "cw-stack-xs",
                            style: "padding-left:20px;",
                            for (idx, name) in ["Core UI", "Data Grid", "Windows"].iter().enumerate() {
                                Checkbox {
                                    key: "{name}",
                                    checked: c[idx],
                                    label: Some((*name).to_string()),
                                    on_change: move |v| {
                                        let mut next = checks();
                                        next[idx] = v;
                                        checks.set(next);
                                    },
                                }
                            }
                        }
                    }
                    div {
                        class: "cw-stack-sm",
                        div { class: "cw-label-caps", "Switch" }
                        ToggleSwitch {
                            checked: auto_save(),
                            on_toggle: move |v| auto_save.set(v),
                            on_label: Some("Auto-save on".to_string()),
                            off_label: Some("Auto-save off".to_string()),
                        }
                    }
                    RadioGroup {
                        label: Some("Density".to_string()),
                        options: vec![
                            RadioOption::new("comfortable", "Comfortable"),
                            RadioOption::new("compact", "Compact"),
                            RadioOption::new("spacious", "Spacious"),
                        ],
                        value: density(),
                        on_change: move |v| density.set(v),
                    }
                }
            }

            ControlSampleCard {
                title: "ComboBox, Slider, RangeSlider & RatingControl".to_string(),
                code: "ComboBox {\n    searchable: true,\n    label: Some(\"Platform\".into()),\n    options: items,\n    value: stack(),\n    on_change: move |v| stack.set(v),\n}".to_string(),
                div {
                    class: "cw-grid-2 cw-w-full",
                    div {
                        class: "cw-stack-md",
                        ComboBox {
                            searchable: true,
                            label: Some("Platform".to_string()),
                            options: vec![
                                SelectOption::new("dioxus", "Desktop"),
                                SelectOption::new("android", "Mobile"),
                                SelectOption::new("wasm", "WebAssembly"),
                            ],
                            value: stack(),
                            on_change: move |v| stack.set(v),
                        }
                        RatingControl {
                            label: Some("Rating".to_string()),
                            value: rating(),
                            on_change: move |v| rating.set(v),
                        }
                    }
                    div {
                        class: "cw-stack-md",
                        Slider {
                            label: Some("Level".to_string()),
                            value_label: Some(format!("{}%", volume() as i32)),
                            min: 0.0,
                            max: 100.0,
                            value: volume(),
                            on_change: move |v| volume.set(v),
                        }
                        RangeSlider {
                            label: Some("Range".to_string()),
                            value_label: Some(format!(
                                "{}% – {}%",
                                freq_band().0 as i32,
                                freq_band().1 as i32
                            )),
                            min: 0.0,
                            max: 100.0,
                            value: freq_band(),
                            on_change: move |pair| freq_band.set(pair),
                        }
                    }
                }
            }
        }
    }
}
