pub mod bento_carousel;

use connect_widgets::{
    Accordion, AccordionItem, Card, Divider, DotBackdrop, Expander, IconName, Panel,
    ResizableSplitPane, SectionHeader, SplitDirection, ToggleSwitch,
};
use dioxus::prelude::*;

use crate::sample_card::{ControlSampleCard, SampleGrid};
use bento_carousel::LayoutBentoSection;

#[component]
pub fn LayoutPage() -> Element {
    let mut split_vert = use_signal(|| false);
    let mut selected_card = use_signal(|| "a");

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader { title: "Layout & Surfaces".to_string() }

            SampleGrid {
                ControlSampleCard {
                    title: "DotBackdrop, Panel & Card".to_string(),
                    code: "DotBackdrop {\n    Panel { \"Elevated Panel\" }\n    Card { interactive: true, active: selected, \"Interactive Card\" }\n}".to_string(),
                    DotBackdrop {
                        class: "cw-stack-md".to_string(),
                        Panel {
                            style: "padding:14px 16px;".to_string(),
                            span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Panel" }
                        }
                        div {
                            class: "cw-grid-2",
                            Card {
                                interactive: true,
                                active: selected_card() == "a",
                                style: "padding:14px 16px;".to_string(),
                                onclick: move |_| selected_card.set("a"),
                                div { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Card A" }
                            }
                            Card {
                                interactive: true,
                                active: selected_card() == "b",
                                style: "padding:14px 16px;".to_string(),
                                onclick: move |_| selected_card.set("b"),
                                div { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Card B" }
                            }
                        }
                    }
                }

                ControlSampleCard {
                    title: "Expander & Accordion".to_string(),
                    code: "Expander {\n    title: \"Surface Options\",\n    default_expanded: true,\n    \"Expanded content\"\n}".to_string(),
                    div {
                        class: "cw-stack-sm cw-w-full",
                        Expander {
                            title: "Surface Options".to_string(),
                            icon: Some(IconName::Sliders),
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
                    title: "ResizableSplitPane & Divider".to_string(),
                    code: "ResizableSplitPane {\n    direction: SplitDirection::Horizontal,\n    default_ratio: 0.36,\n    first: rsx! { LeftPane {} },\n    second: rsx! { RightPane {} },\n}".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        div {
                            class: "cw-row-between",
                            span { class: "cw-text-xs cw-text-muted", "Drag handle to resize" }
                            ToggleSwitch {
                                small: true,
                                checked: split_vert(),
                                on_toggle: move |v| split_vert.set(v),
                                on_label: Some("Vertical".to_string()),
                                off_label: Some("Horizontal".to_string()),
                            }
                        }
                        ResizableSplitPane {
                            direction: if split_vert() { SplitDirection::Vertical } else { SplitDirection::Horizontal },
                            default_ratio: 0.36,
                            min_height_px: 180,
                            first: rsx! {
                                div {
                                    class: "cw-stack-xs",
                                    div { class: "cw-text-xs cw-text-fg", style: "font-weight:700;", "Primary Pane" }
                                    Divider {}
                                    span { class: "cw-text-xs cw-text-muted", "Navigation or inspector list" }
                                }
                            },
                            second: rsx! {
                                div {
                                    class: "cw-stack-xs",
                                    div { class: "cw-text-xs cw-text-fg", style: "font-weight:700;", "Secondary Pane" }
                                    Divider { label: Some("Content".to_string()) }
                                    span { class: "cw-text-xs cw-text-muted", "Main document surface" }
                                }
                            },
                        }
                    }
                }

                LayoutBentoSection {}
            }
        }
    }
}
