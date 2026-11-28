use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
pub use crate::inputs::Kbd;

#[component]
pub fn CodeBlock(
    code: String,
    #[props(default = "rust".to_string())] language: String,
) -> Element {
    let mut copied = use_signal(|| false);

    rsx! {
        div {
            class: "cw-card cw-w-full",
            style: "border-radius:16px;overflow:hidden;background:var(--cw-bg-input);",
            div {
                class: "cw-row-between",
                style: "padding:8px 14px;border-bottom:1px solid var(--cw-border);background:var(--cw-bg-subtle);",
                span {
                    class: "cw-mono cw-label-caps",
                    "{language}"
                }
                button {
                    r#type: "button",
                    class: "cw-btn-subtle cw-row cw-text-xs cw-text-muted",
                    style: "padding:3px 8px;border-radius:8px;cursor:pointer;gap:5px;",
                    onclick: move |_| copied.set(true),
                    Icon {
                        name: if copied() { IconName::Check } else { IconName::Copy },
                        size: 13,
                        class: if copied() { "cw-text-accent".to_string() } else { String::new() },
                    }
                    span { if copied() { "Copied" } else { "Copy" } }
                }
            }
            pre {
                class: "cw-mono cw-text-xs cw-text-fg",
                style: "margin:0;padding:14px 16px;overflow-x:auto;line-height:1.6;",
                code { "{code}" }
            }
        }
    }
}
