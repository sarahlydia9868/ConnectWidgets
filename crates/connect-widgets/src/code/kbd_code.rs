use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
pub use crate::inputs::Kbd;

#[component]
pub fn CodeBlock(
    code: String,
    #[props(default = "rust".to_string())] language: String,
) -> Element {
    let mut copied = use_signal(|| false);
    let mut copy_gen = use_signal(|| 0_u64);
    let is_copied = copied();
    let code_for_copy = code.clone();

    rsx! {
        div {
            class: "cw-card cw-w-full",
            style: "border-radius:var(--cw-radius-lg,16px);overflow:hidden;background:var(--cw-bg-input);",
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
                    onclick: move |_| {
                        let next = *copy_gen.peek() + 1;
                        copy_gen.set(next);
                        copied.set(true);
                        let js_str = format!("{:?}", code_for_copy);
                        let _ = document::eval(&format!(
                            "if (navigator.clipboard && navigator.clipboard.writeText) {{ navigator.clipboard.writeText({js_str}).catch(() => {{}}); }}"
                        ));
                        spawn(async move {
                            let mut t = document::eval("setTimeout(() => { try { dioxus.send(true); } catch (_) {} }, 1500);");
                            let _ = t.recv::<bool>().await;
                            if *copy_gen.peek() == next {
                                copied.set(false);
                            }
                        });
                    },
                    span {
                        key: "{is_copied}",
                        class: "cw-row cw-anim-pop",
                        style: "gap:5px;",
                        Icon {
                            name: if is_copied { IconName::Check } else { IconName::Copy },
                            size: 13,
                            class: if is_copied { "cw-text-accent".to_string() } else { String::new() },
                        }
                        span {
                            style: if is_copied { "color:var(--cw-status-success);font-weight:600;" } else { "" },
                            if is_copied { "Copied" } else { "Copy" }
                        }
                    }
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
