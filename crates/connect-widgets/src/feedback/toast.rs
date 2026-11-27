use dioxus::prelude::*;

use super::status::StatusSeverity;
use crate::icons::{Icon, IconName};

pub const MAX_VISIBLE_TOASTS: usize = 3;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ToastMessage {
    pub id: u64,
    pub title: String,
    pub description: Option<String>,
    pub severity: StatusSeverity,
    pub action_label: Option<String>,
    pub exiting: bool,
}

pub fn cap_active_toasts(entries: &mut Vec<ToastMessage>, max_visible: usize) {
    let cap = max_visible.max(1);
    while entries.iter().filter(|t| !t.exiting).count() >= cap {
        if let Some(oldest_active) = entries.iter_mut().find(|t| !t.exiting) {
            oldest_active.exiting = true;
        } else {
            break;
        }
    }
    while entries.len() >= cap + 3 {
        if let Some(pos) = entries.iter().position(|t| t.exiting) {
            entries.remove(pos);
        } else {
            entries.remove(0);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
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
        self.push_with_action(title, description, severity, None)
    }

    pub fn push_with_action(
        &mut self,
        title: impl Into<String>,
        description: Option<String>,
        severity: StatusSeverity,
        action_label: Option<String>,
    ) -> u64 {
        let id = (self.next_id)() + 1;
        self.next_id.set(id);
        let mut list = self.entries.write();
        cap_active_toasts(&mut list, MAX_VISIBLE_TOASTS);
        list.push(ToastMessage {
            id,
            title: title.into(),
            description,
            severity,
            action_label,
            exiting: false,
        });
        id
    }

    pub fn dismiss(&mut self, id: u64) {
        if let Some(entry) = self.entries.write().iter_mut().find(|t| t.id == id) {
            entry.exiting = true;
        }
    }

    pub fn clear_all(&mut self) {
        for entry in self.entries.write().iter_mut() {
            entry.exiting = true;
        }
    }

    fn remove_immediately(&mut self, id: u64) {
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
    let ctx = ToastContext { entries, next_id };
    use_context_provider(|| ctx);

    rsx! {
        {children}
        ToastViewport {}
    }
}

#[component]
fn ToastViewport() -> Element {
    let mut ctx = use_toast();
    let list = ctx.entries.read().clone();

    rsx! {
        div {
            aria_live: "polite",
            class: "cw-toast-stack",
            for item in list.iter() {
                {
                    let toast_id = item.id;
                    let title = item.title.clone();
                    let desc = item.description.clone();
                    let act = item.action_label.clone();
                    let is_exiting = item.exiting;
                    let slot_cls = if is_exiting {
                        "cw-toast-slot cw-toast-slot-out"
                    } else {
                        "cw-toast-slot cw-toast-slot-in"
                    };
                    let anim_cls = if is_exiting {
                        "cw-flyout cw-toast-item cw-toast-out cw-row-between"
                    } else {
                        "cw-flyout cw-toast-item cw-toast-in cw-row-between"
                    };
                    let (stripe_color, icon_name) = match item.severity {
                        StatusSeverity::Informational => ("#38bdf8", IconName::Info),
                        StatusSeverity::Success => ("#34d399", IconName::CheckCircle),
                        StatusSeverity::Warning => ("#fbbf24", IconName::AlertTriangle),
                        StatusSeverity::Error => ("#fb7185", IconName::AlertTriangle),
                    };
                    rsx! {
                        div {
                            key: "{toast_id}",
                            "data-exiting": "{is_exiting}",
                            class: "{slot_cls}",
                            onanimationend: move |_| {
                                if is_exiting {
                                    ctx.remove_immediately(toast_id);
                                }
                            },
                            div {
                                class: "cw-toast-slot-inner",
                                div {
                                    class: "cw-toast-pad",
                                    div {
                                        role: "status",
                                        class: "{anim_cls}",
                                        onanimationend: move |evt| evt.stop_propagation(),
                                        span {
                                            style: "position:absolute;left:0;top:0;bottom:0;width:4px;background:{stripe_color};",
                                        }
                                        if !is_exiting {
                                            span {
                                                aria_hidden: "true",
                                                class: "cw-toast-timer",
                                                style: "position:absolute;left:4px;right:0;bottom:0;height:2px;background:{stripe_color};opacity:0.55;",
                                                onanimationend: move |evt| {
                                                    evt.stop_propagation();
                                                    ctx.dismiss(toast_id);
                                                },
                                            }
                                        }
                                        div {
                                            class: "cw-row cw-flex-1",
                                            style: "align-items:flex-start;",
                                            span {
                                                style: "color:{stripe_color};display:flex;margin-top:2px;flex-shrink:0;",
                                                Icon { name: icon_name, size: 16 }
                                            }
                                            div {
                                                class: "cw-stack-xs cw-flex-1",
                                                div { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                                                if let Some(d) = desc {
                                                    p { class: "cw-text-xs cw-text-muted", "{d}" }
                                                }
                                                if let Some(act_lbl) = act {
                                                    div {
                                                        style: "padding-top:2px;",
                                                        button {
                                                            r#type: "button",
                                                            class: "cw-btn-subtle cw-text-xs cw-text-accent",
                                                            style: "padding:3px 9px;border-radius:8px;font-weight:700;cursor:pointer;\
                                                                    border:1px solid rgba(var(--cw-accent-border-rgb),0.4);",
                                                            onclick: move |_| ctx.dismiss(toast_id),
                                                            "{act_lbl}"
                                                        }
                                                    }
                                                }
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
    }
}
