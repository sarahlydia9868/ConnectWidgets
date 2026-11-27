use connect_widgets::{
    use_connect_theme, Button, ButtonVariant, Checkbox, ColorSwatchPicker, ComboBox, ControlSize,
    DropDownButton, HyperlinkButton, IconButton, IconName, MenuActionItem, MorphButtonState,
    MorphingButton, RadioGroup, RadioOption, RangeSlider, RatingControl, SectionHeader,
    SelectOption, Slider, SplitButton, ToggleButton, ToggleSwitch,
};
use dioxus::prelude::*;

use crate::sample_card::{ControlSampleCard, SampleGrid};

#[component]
pub fn BasicInputPage() -> Element {
    let mut theme = use_connect_theme();
    let mut btn_variant = use_signal(|| ButtonVariant::Accent);
    let mut btn_size = use_signal(|| ControlSize::Md);
    let mut btn_loading = use_signal(|| false);
    let mut morph_state = use_signal(MorphButtonState::default);
    let mut bookmarked = use_signal(|| true);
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
    let accent_hex = theme.accent_hex.read().clone();

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader {
                title: "Basic Input".to_string(),
                subtitle: Some("Tactile frosted glass buttons, selection controls, smart-flip dropdowns, sliders, ratings, and color pickers.".to_string()),
            }

            SampleGrid {
                ControlSampleCard {
                    title: "Button & IconButton".to_string(),
                    description: "Supports accent, standard, subtle, outline, and danger styles across three sizes.".to_string(),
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
                                on_label: Some("Loading spinner".to_string()),
                                off_label: Some("Idle".to_string()),
                            }
                        }
                    }),
                    code: format!(
                        "Button {{\n    variant: ButtonVariant::{:?},\n    size: ControlSize::{:?},\n    loading: {},\n    left_icon: Some(IconName::Send),\n    \"Submit Action\"\n}}",
                        btn_variant(),
                        btn_size(),
                        btn_loading()
                    ),
                    Button {
                        variant: btn_variant(),
                        size: btn_size(),
                        loading: btn_loading(),
                        left_icon: Some(IconName::Send),
                        "Submit Action"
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
                        "Bundle"
                    }
                    IconButton {
                        variant: ButtonVariant::Danger,
                        size: btn_size(),
                        label: "Delete item".to_string(),
                        icon: IconName::Trash,
                    }
                }

                ControlSampleCard {
                    title: "MorphingButton (Spring State Morphing)".to_string(),
                    description: "Spring-animated button that morphs smoothly between Idle, Loading, Success, and Error states with live ARIA announcements.".to_string(),
                    code: "MorphingButton {\n    state: morph_state(),\n    idle_label: \"Publish Release\".into(),\n    loading_label: \"Compiling Bundle...\".into(),\n    success_label: \"Published v0.20.0\".into(),\n    onclick: move |_| trigger_build(),\n}".to_string(),
                    div {
                        class: "cw-stack-sm cw-w-full",
                        div {
                            class: "cw-row-wrap",
                            MorphingButton {
                                state: morph_state(),
                                idle_label: "Publish Release".to_string(),
                                loading_label: "Compiling Bundle...".to_string(),
                                success_label: "Published Cleanly".to_string(),
                                error_label: "Build Failed · Retry".to_string(),
                                idle_icon: Some(IconName::Rocket),
                                onclick: move |_| {
                                    let next = match morph_state() {
                                        MorphButtonState::Idle => MorphButtonState::Loading,
                                        MorphButtonState::Loading => MorphButtonState::Success,
                                        MorphButtonState::Success => MorphButtonState::Idle,
                                        MorphButtonState::Error => MorphButtonState::Loading,
                                    };
                                    morph_state.set(next);
                                },
                            }
                        }
                        div {
                            class: "cw-row-wrap",
                            for (st, lbl) in [
                                (MorphButtonState::Idle, "Idle"),
                                (MorphButtonState::Loading, "Loading"),
                                (MorphButtonState::Success, "Success"),
                                (MorphButtonState::Error, "Error"),
                            ] {
                                Button {
                                    key: "{lbl}",
                                    size: ControlSize::Sm,
                                    variant: if morph_state() == st {
                                        ButtonVariant::Accent
                                    } else {
                                        ButtonVariant::Standard
                                    },
                                    onclick: move |_| morph_state.set(st),
                                    "{lbl}"
                                }
                            }
                        }
                    }
                }

                ControlSampleCard {
                    title: "SplitButton, DropDownButton & ToggleButton".to_string(),
                    description: "Primary action paired with contextual flyout menus, stateful toggle buttons, and hyperlink actions.".to_string(),
                    code: "SplitButton {\n    label: \"Deploy\",\n    items: vec![MenuActionItem::new(\"staging\", \"Deploy Staging\")],\n    on_primary_click: move |_| {},\n    on_select_item: move |id| {},\n}".to_string(),
                    SplitButton {
                        label: "Deploy".to_string(),
                        icon: Some(IconName::Rocket),
                        items: vec![
                            MenuActionItem::new("Staging", "Deploy to Staging"),
                            MenuActionItem::new("Canary", "Deploy Canary"),
                        ],
                        on_primary_click: move |_| split_status.set("Deployed Production".to_string()),
                        on_select_item: move |id| split_status.set(format!("Deployed {id}")),
                    }
                    DropDownButton {
                        label: "Format".to_string(),
                        items: vec![
                            MenuActionItem::new("TOML", "TOML Manifest"),
                            MenuActionItem::new("JSON", "JSON Schema"),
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
                        onclick: move |_| split_status.set("Opened Reference".to_string()),
                        "API Docs"
                    }
                    span { class: "cw-mono cw-text-xs cw-text-muted", "{split_status}" }
                }

                ControlSampleCard {
                    title: "Checkbox, ToggleSwitch & RadioGroup".to_string(),
                    description: "Tri-state indeterminate checkboxes, smooth sliding switches, and accessible radio groups.".to_string(),
                    code: "Checkbox {\n    checked: all_checked,\n    indeterminate: some_checked,\n    label: Some(\"Select all crates\".into()),\n    on_change: move |next| {},\n}".to_string(),
                    div {
                        class: "cw-grid-3",
                        div {
                            class: "cw-stack-sm",
                            Checkbox {
                                checked: all_checked,
                                indeterminate: some_checked,
                                label: Some("Select all modules".to_string()),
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
                            div { class: "cw-label-caps", "Toggle Switch" }
                            ToggleSwitch {
                                checked: auto_save(),
                                on_toggle: move |v| auto_save.set(v),
                                on_label: Some("Auto-save enabled".to_string()),
                                off_label: Some("Auto-save paused".to_string()),
                            }
                        }
                        RadioGroup {
                            label: Some("Layout Density".to_string()),
                            options: vec![
                                RadioOption::new("comfortable", "Comfortable").with_description("Balanced spacing"),
                                RadioOption::new("compact", "Compact").with_description("High density"),
                                RadioOption::new("spacious", "Spacious").with_description("Touch friendly"),
                            ],
                            value: density(),
                            on_change: move |v| density.set(v),
                        }
                    }
                }

                ControlSampleCard {
                    title: "ComboBox, Slider, RatingControl & ColorSwatchPicker".to_string(),
                    description: "Searchable dropdown select, range slider, interactive star rating, and global accent picker.".to_string(),
                    code: "ComboBox {\n    searchable: true,\n    label: Some(\"Target Platform\".into()),\n    options: items,\n    value: stack(),\n    on_change: move |v| stack.set(v),\n}".to_string(),
                    div {
                        class: "cw-grid-2",
                        div {
                            class: "cw-stack-md",
                            ComboBox {
                                searchable: true,
                                label: Some("Target Platform".to_string()),
                                options: vec![
                                    SelectOption::new("dioxus", "Dioxus Desktop").with_description("Native Rust + WebView"),
                                    SelectOption::new("android", "Dioxus Android").with_description("Mobile JNI + Chromium"),
                                    SelectOption::new("wasm", "Dioxus Web").with_description("WebAssembly target"),
                                ],
                                value: stack(),
                                on_change: move |v| stack.set(v),
                            }
                            Slider {
                                label: Some("Master Level".to_string()),
                                value_label: Some(format!("{}%", volume() as i32)),
                                min: 0.0,
                                max: 100.0,
                                value: volume(),
                                on_change: move |v| volume.set(v),
                            }
                            RangeSlider {
                                label: Some("Frequency Window".to_string()),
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
                            RatingControl {
                                label: Some("Component Polish".to_string()),
                                value: rating(),
                                on_change: move |v| rating.set(v),
                            }
                        }
                        ColorSwatchPicker {
                            label: "Global Theme Accent".to_string(),
                            value: accent_hex,
                            on_change: move |hex| theme.set_custom_accent(hex),
                        }
                    }
                }

                crate::pages::color_and_shell_demo::ColorStudioDemoSection {}

                crate::pages::harmony_levels_demo::HarmonyAndLevelsDemoSection {}
            }
        }
    }
}
