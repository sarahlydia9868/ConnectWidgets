use dioxus::prelude::*;

use crate::feedback::{BadgeSeverity, InfoBadge};
use crate::icons::{Icon, IconName};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PropertyEntry {
    pub key: String,
    pub label: String,
    pub value: String,
    pub mono: bool,
    pub copyable: bool,
    pub badge: Option<BadgeSeverity>,
}

impl PropertyEntry {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            value: value.into(),
            mono: false,
            copyable: false,
            badge: None,
        }
    }

    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    pub fn copyable(mut self) -> Self {
        self.copyable = true;
        self
    }

    pub fn with_badge(mut self, severity: BadgeSeverity) -> Self {
        self.badge = Some(severity);
        self
    }
}

#[component]
pub fn PropertyList(
    #[props(default)] title: Option<String>,
    entries: Vec<PropertyEntry>,
    #[props(default)] on_copy: Option<EventHandler<PropertyEntry>>,
) -> Element {
    let mut copied_key: Signal<Option<String>> = use_signal(|| None);

    rsx! {
        div {
            class: "cw-card cw-w-full",
            style: "border-radius:18px;overflow:hidden;",
            if let Some(hdr) = title {
                div {
                    class: "cw-label-caps",
                    style: "padding:11px 16px;background:var(--cw-bg-subtle);border-bottom:1px solid var(--cw-border);",
                    "{hdr}"
                }
            }
            dl {
                style: "margin:0;display:flex;flex-direction:column;",
                for (idx, entry) in entries.iter().enumerate() {
                    {
                        let border_style = if idx + 1 < entries.len() {
                            "border-bottom:1px solid var(--cw-border);"
                        } else {
                            ""
                        };
                        let entry_clone = entry.clone();
                        let row_key = entry.key.clone();
                        let copy_id = entry.key.clone();
                        let label = entry.label.clone();
                        let val = entry.value.clone();
                        let val_for_clip = entry.value.clone();
                        let is_copied = copied_key().as_deref() == Some(row_key.as_str());
                        let val_cls = if entry.mono {
                            "cw-mono cw-text-xs cw-text-fg"
                        } else {
                            "cw-text-sm cw-text-fg"
                        };
                        rsx! {
                            div {
                                key: "{row_key}",
                                class: "cw-row-between",
                                style: "padding:10px 16px;{border_style}",
                                dt {
                                    class: "cw-text-xs cw-text-muted",
                                    style: "font-weight:600;",
                                    "{label}"
                                }
                                dd {
                                    class: "cw-row",
                                    style: "margin:0;gap:8px;",
                                    if let Some(sev) = entry.badge {
                                        InfoBadge { value: val, severity: sev }
                                    } else {
                                        span {
                                            class: "{val_cls}",
                                            style: "font-weight:600;",
                                            "{val}"
                                        }
                                    }
                                    if entry.copyable {
                                        button {
                                            r#type: "button",
                                            aria_label: "Copy {label}",
                                            class: "cw-btn-subtle cw-row cw-text-xs cw-text-muted",
                                            style: "padding:3px 7px;border-radius:8px;cursor:pointer;gap:4px;",
                                            onclick: move |_| {
                                                copied_key.set(Some(copy_id.clone()));
                                                let js_str = format!("{val_for_clip:?}");
                                                let _ = document::eval(&format!(
                                                    "if (navigator.clipboard && navigator.clipboard.writeText) {{ navigator.clipboard.writeText({js_str}).catch(() => {{}}); }}"
                                                ));
                                                if let Some(cb) = &on_copy {
                                                    cb.call(entry_clone.clone());
                                                }
                                            },
                                            Icon {
                                                name: if is_copied { IconName::Check } else { IconName::Copy },
                                                size: 12,
                                                class: if is_copied { "cw-text-accent".to_string() } else { String::new() },
                                            }
                                            span { if is_copied { "Copied" } else { "Copy" } }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
