use connect_widgets::{Card, CodeBlock, Expander, IconName};
use dioxus::prelude::*;

#[component]
pub fn SampleGrid(children: Element) -> Element {
    rsx! {
        div {
            class: "cw-sample-grid",
            {children}
        }
    }
}

#[component]
pub fn ControlSampleCard(
    title: String,
    #[props(default)] description: Option<String>,
    code: String,
    #[props(default = false)] full_span: bool,
    #[props(default)] options_slot: Option<Element>,
    children: Element,
) -> Element {
    let span_cls = if full_span { "cw-span-full" } else { "" };
    let has_props = options_slot.is_some();

    rsx! {
        section {
            class: "cw-sample-section cw-anim-fade {span_cls}",
            div {
                h3 {
                    class: "cw-text-base cw-text-fg",
                    style: "font-weight:700;letter-spacing:-0.01em;margin:0;",
                    "{title}"
                }
                if let Some(desc) = description.filter(|d| !d.is_empty()) {
                    p {
                        class: "cw-text-xs cw-text-muted",
                        style: "margin-top:2px;",
                        "{desc}"
                    }
                }
            }

            Card {
                style: "border-radius:24px;".to_string(),
                div {
                    "data-has-props": "{has_props}",
                    class: "cw-sample-split",
                    div {
                        class: "cw-sample-canvas",
                        {children}
                    }
                    if let Some(opts) = options_slot {
                        div {
                            class: "cw-sample-props",
                            div { class: "cw-label-caps", "Properties" }
                            {opts}
                        }
                    }
                }

                Expander {
                    title: "Source Code".to_string(),
                    icon: Some(IconName::Code),
                    style: "border-left:0;border-right:0;border-bottom:0;border-top-left-radius:0;border-top-right-radius:0;border-bottom-left-radius:24px;border-bottom-right-radius:24px;box-shadow:none;".to_string(),
                    CodeBlock {
                        code: code,
                        language: "rust".to_string(),
                    }
                }
            }
        }
    }
}
