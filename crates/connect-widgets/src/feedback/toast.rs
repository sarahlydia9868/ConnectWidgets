use dioxus::prelude::*;

use super::status::StatusSeverity;
use crate::icons::{Icon, IconName};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ToastMessage {
    pub id: u64,
    pub title: String,
    pub description: Option<String>,
    pub severity: StatusSeverity,
}

#[derive(Clone, Copy)]
pub struct ToastContext {
    entries: Signal<Vec<ToastMessage>>,
    next_id: Signal<u64>,
}

impl ToastContext {
    pub fn push(
        &mut self,
        title: impl Into<String>,
        description: Option<String>,
        severity: StatusSeverity,
    ) -> u64 {
        let id = (self.next_id)() + 1;
        self.next_id.set(id);
        let mut list = self.entries.write();
        if list.len() >= 4 {
            list.remove(0);
        }
        list.push(ToastMessage {
            id,
            title: title.into(),
            description,
            severity,
        });
        id
    }

    pub fn dismiss(&mut self, id: u64) {
        self.entries.write().retain(|t| t.id != id);
    }
}

pub fn use_toast() -> ToastContext {
    use_context::<ToastContext>()
}

#[component]
pub fn ToastProvider(children: Element) -> Element {
    let entries = use_signal(Vec::<ToastMessage>::new);
    let next_id = use_signal(|| 0_u64);
    let mut ctx = ToastContext { entries, next_id };
    use_context_provider(|| ctx);

    let list = entries.read().clone();

    rsx! {
        {children}
        if !list.is_empty() {
            div {
                aria_live: "polite",
                class: "cw-toast-stack",
                for item in list.iter() {
                    {
                        let toast_id = item.id;
                        let title = item.title.clone();
                        let desc = item.description.clone();
                        let stripe_color = match item.severity {
                            StatusSeverity::Informational => "#38bdf8",
                            StatusSeverity::Success => "#34d399",
                            StatusSeverity::Warning => "#fbbf24",
                            StatusSeverity::Error => "#fb7185",
                        };
                        rsx! {
                            div {
                                key: "{toast_id}",
                                role: "status",
                                class: "cw-flyout cw-anim-slide-up cw-row-between",
                                style: "pointer-events:auto;position:relative;overflow:hidden;border-radius:16px;padding:12px 12px 12px 16px;",
                                span {
                                    style: "position:absolute;left:0;top:0;bottom:0;width:4px;background:{stripe_color};",
                                }
                                div {
                                    class: "cw-stack-xs cw-flex-1",
                                    div { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                                    if let Some(d) = desc {
                                        p { class: "cw-text-xs cw-text-muted", "{d}" }
                                    }
                                }
                                button {
                                    r#type: "button",
                                    aria_label: "Dismiss notification",
                                    class: "cw-text-subtle",
                                    style: "cursor:pointer;display:flex;padding:4px;",
                                    onclick: move |_| ctx.dismiss(toast_id),
                                    Icon { name: IconName::X, size: 14 }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
