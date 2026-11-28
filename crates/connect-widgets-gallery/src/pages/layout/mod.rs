pub mod bento_carousel;

use connect_widgets::{
    Accordion, AccordionItem, AnimatedBackdrop, BackdropSettings, BackdropStyle, Button,
    ButtonVariant, Card, Divider, Expander, IconName, MouseEffect, Panel, ResizableSplitPane,
    SectionHeader, SplitDirection, SplitView, ToggleSwitch,
};
use dioxus::prelude::*;

use crate::sample_card::{ControlSampleCard, SampleGrid};
use bento_carousel::LayoutBentoSection;

#[component]
pub fn LayoutPage() -> Element {
    let mut pane_open = use_signal(|| true);
    let mut split_vert = use_signal(|| false);
    let mut selected_card = use_signal(|| "a");
    let mut demo_ambient = use_signal(|| true);
    let mut demo_backdrop = use_signal(|| BackdropStyle::Aurora);
    let mut demo_mouse = use_signal(|| MouseEffect::Trail);

    let split_btn_lbl = if pane_open() { "Hide Pane" } else { "Show Pane" };

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader { title: "Layout & Surfaces".to_string() }

            SampleGrid {
                ControlSampleCard {
                    full_span: true,
                    title: "AnimatedBackdrop".to_string(),
                    code: "AnimatedBackdrop {\n    settings: Some(BackdropSettings {\n        ambient_enabled: true,\n        style: BackdropStyle::Snow,\n        ..Default::default()\n    }),\n}".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        div {
                            class: "cw-row-between",
                            style: "gap:12px;flex-wrap:wrap;",
                            div {
                                class: "cw-preset-grid",
                                for preset in BackdropStyle::ALL {
                                    button {
                                        key: "{preset.as_id()}",
                                        r#type: "button",
                                        aria_pressed: "{demo_backdrop() == preset}",
                                        class: if demo_backdrop() == preset {
                                            "cw-btn-accent cw-text-xs"
                                        } else {
                                            "cw-btn-standard cw-text-xs"
                                        },
                                        style: "height:28px;padding:0 11px;border-radius:8px;font-weight:600;cursor:pointer;",
                                        onclick: move |_| demo_backdrop.set(preset),
                                        "{preset.label()}"
                                    }
                                }
                            }
                            ToggleSwitch {
                                small: true,
                                checked: demo_ambient(),
                                on_label: Some("Ambient".to_string()),
                                off_label: Some("Ambient".to_string()),
                                on_toggle: move |v| demo_ambient.set(v),
                            }
                        }
                        div {
                            class: "cw-preset-grid",
                            for fx in MouseEffect::ALL {
                                button {
                                    key: "{fx.as_id()}",
                                    r#type: "button",
                                    aria_pressed: "{demo_mouse() == fx}",
                                    class: if demo_mouse() == fx {
                                        "cw-btn-accent cw-text-xs"
                                    } else {
                                        "cw-btn-standard cw-text-xs"
                                    },
                                    style: "height:26px;padding:0 10px;border-radius:8px;font-weight:600;cursor:pointer;",
                                    onclick: move |_| demo_mouse.set(fx),
                                    "{fx.label()}"
                                }
                            }
                        }
                        div {
                            style: "position:relative;height:210px;border-radius:18px;overflow:hidden;\
                                    border:1px solid var(--cw-border);display:flex;align-items:center;\
                                    justify-content:center;padding:20px;",
                            AnimatedBackdrop {
                                settings: Some(BackdropSettings {
                                    ambient_enabled: demo_ambient(),
                                    style: demo_backdrop(),
                                    mouse_effect: demo_mouse(),
                                    intensity_pct: 84.0,
                                    speed_pct: 100.0,
                                    mouse_reactive: true,
                                    pause_on_blur: true,
                                }),
                            }
                            Panel {
                                style: "padding:14px 22px;border-radius:14px;".to_string(),
                                span {
                                    class: "cw-text-sm cw-text-fg",
                                    style: "font-weight:700;",
                                    "{demo_backdrop().label()} · {demo_mouse().label()}"
                                }
                            }
                        }
                    }
                }

                ControlSampleCard {
                    title: "Panel & Card".to_string(),
                    code: "Panel { \"Elevated Panel\" }\nCard { interactive: true, active: selected, \"Interactive Card\" }".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        Panel {
                            style: "padding:16px;".to_string(),
                            span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Panel" }
                        }
                        div {
                            class: "cw-grid-2",
                            Card {
                                interactive: true,
                                active: selected_card() == "a",
                                style: "padding:16px;".to_string(),
                                onclick: move |_| selected_card.set("a"),
                                div { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Card A" }
                            }
                            Card {
                                interactive: true,
                                active: selected_card() == "b",
                                style: "padding:16px;".to_string(),
                                onclick: move |_| selected_card.set("b"),
                                div { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Card B" }
                            }
                        }
                    }
                }

                ControlSampleCard {
                    title: "Expander & Accordion".to_string(),
                    code: "Expander {\n    title: \"Details\",\n    default_expanded: true,\n    \"Expanded content\"\n}".to_string(),
                    div {
                        class: "cw-stack-sm cw-w-full",
                        Expander {
                            title: "Surface Options".to_string(),
                            icon: Some(IconName::Sparkles),
                            default_expanded: true,
                            "Scoped CSS custom properties adapt across dark and light modes."
                        }
                        Accordion {
                            items: vec![
                                AccordionItem::new("sec", "Transport Security", "TLS 1.3 enabled across endpoints.")
                                    .with_icon(IconName::Shield),
                                AccordionItem::new("lay", "Responsive Grid", "Scales from portrait screens to ultrawide monitors.")
                                    .with_icon(IconName::Layers),
                            ],
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "SplitView & Divider".to_string(),
                    code: "SplitView {\n    pane_open: pane_open(),\n    pane: rsx! { SidePane {} },\n    MainContent {}\n}".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        div {
                            Button {
                                variant: ButtonVariant::Standard,
                                left_icon: Some(IconName::PanelLeft),
                                onclick: move |_| pane_open.set(!pane_open()),
                                "{split_btn_lbl}"
                            }
                        }
                        SplitView {
                            pane_open: pane_open(),
                            pane: rsx! {
                                div {
                                    class: "cw-stack-sm cw-text-xs",
                                    div { class: "cw-text-fg", style: "font-weight:700;", "Explorer" }
                                    Divider {}
                                    Card { style: "padding:10px;border-radius:12px;".to_string(), "Crate A" }
                                    Card { style: "padding:10px;border-radius:12px;".to_string(), "Crate B" }
                                }
                            },
                            div {
                                class: "cw-stack-sm cw-text-sm cw-text-muted",
                                div { class: "cw-text-fg", style: "font-weight:700;", "Content Region" }
                                Divider { label: Some("Section".to_string()) }
                                span { class: "cw-text-xs", "Main workspace pane." }
                            }
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "ResizableSplitPane".to_string(),
                    code: "ResizableSplitPane {\n    direction: SplitDirection::Horizontal,\n    default_ratio: 0.38,\n    first: rsx! { LeftPane {} },\n    second: rsx! { RightPane {} },\n}".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        ToggleSwitch {
                            small: true,
                            checked: split_vert(),
                            on_toggle: move |v| split_vert.set(v),
                            on_label: Some("Vertical".to_string()),
                            off_label: Some("Horizontal".to_string()),
                        }
                        ResizableSplitPane {
                            direction: if split_vert() { SplitDirection::Vertical } else { SplitDirection::Horizontal },
                            default_ratio: 0.38,
                            min_height_px: 200,
                            first: rsx! {
                                div { class: "cw-text-xs cw-text-fg", style: "font-weight:700;", "Primary Pane" }
                            },
                            second: rsx! {
                                div { class: "cw-text-xs cw-text-fg", style: "font-weight:700;", "Secondary Pane" }
                            },
                        }
                    }
                }

                LayoutBentoSection {}
            }
        }
    }
}
