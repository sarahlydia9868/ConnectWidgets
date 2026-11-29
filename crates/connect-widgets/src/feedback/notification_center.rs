use std::rc::Rc;

use dioxus::prelude::*;

use super::status::{BadgeSeverity, InfoBadge, StatusSeverity};
use super::toast::{use_toast, ToastHistoryEntry};
use crate::icons::{Icon, IconName};
use crate::overlays::AnchoredFlyout;

#[component]
pub fn NotificationCenterPopover() -> Element {
    let mut open = use_signal(|| false);
    let mut alerts_only = use_signal(|| false);
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut toast = use_toast();

    let is_open = open();
    let unread = (toast.unread_count)();
    let history: Vec<ToastHistoryEntry> = toast.history.read().clone();
    let filtered: Vec<ToastHistoryEntry> = history
        .into_iter()
        .rev()
        .filter(|h| {
            !alerts_only()
                || matches!(
                    h.severity,
                    StatusSeverity::Warning | StatusSeverity::Error
                )
        })
        .collect();

    rsx! {
        div {
            class: if is_open { "cw-anchor-wrap cw-flyout-open" } else { "cw-anchor-wrap" },
            style: "position:relative;display:inline-flex;",
            onmounted: move |evt| anchor_data.set(Some(evt.data())),
            onkeydown: move |evt| {
                if is_open && evt.key() == Key::Escape {
                    evt.prevent_default();
                    open.set(false);
                }
            },
            button {
                r#type: "button",
                title: "Notification Center",
                aria_label: "Notification center",
                aria_expanded: "{is_open}",
                class: "cw-icon-btn cw-icon-btn-sm cw-btn-standard",
                onclick: move |_| {
                    let next = !is_open;
                    open.set(next);
                    if next {
                        toast.mark_all_read();
                    }
                },
                Icon { name: IconName::Bell, size: 15 }
            }
            if unread > 0 {
                span {
                    aria_label: "{unread} unread notifications",
                    style: "position:absolute;top:-5px;right:-5px;z-index:6;pointer-events:none;\
                            min-width:17px;height:17px;padding:0 4px;border-radius:999px;\
                            background:var(--cw-accent-primary);color:var(--cw-on-accent);\
                            border:1.5px solid var(--cw-bg-app);font-size:10px;font-weight:800;\
                            display:flex;align-items:center;justify-content:center;\
                            box-shadow:0 2px 6px rgba(0,0,0,0.36);",
                    "{unread.min(99)}"
                }
            }

            AnchoredFlyout {
                open: is_open,
                anchor: anchor_data,
                align_end: true,
                min_width: 312.0,
                estimated_height: 360.0,
                role: "dialog".to_string(),
                extra_style: "width:min(320px,calc(100vw - 24px));padding:12px;gap:10px;".to_string(),
                on_close: move |_| open.set(false),
                div {
                    class: "cw-row-between",
                    div {
                        class: "cw-row",
                        style: "gap:6px;",
                        span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Notifications" }
                        InfoBadge {
                            value: filtered.len().to_string(),
                            severity: BadgeSeverity::Neutral,
                        }
                    }
                    div {
                        class: "cw-row",
                        style: "gap:4px;",
                        button {
                            r#type: "button",
                            class: if alerts_only() {
                                "cw-btn-accent cw-text-xs"
                            } else {
                                "cw-btn-standard cw-text-xs"
                            },
                            style: "height:24px;padding:0 8px;border-radius:7px;font-weight:600;cursor:pointer;",
                            onclick: move |_| alerts_only.set(!alerts_only()),
                            "Alerts"
                        }
                        if !filtered.is_empty() {
                            button {
                                r#type: "button",
                                class: "cw-btn-subtle cw-text-xs cw-text-muted",
                                style: "height:24px;padding:0 7px;border-radius:7px;cursor:pointer;",
                                onclick: move |_| toast.clear_history(),
                                "Clear"
                            }
                        }
                    }
                }

                if filtered.is_empty() {
                    div {
                        class: "cw-stack-xs",
                        style: "padding:22px 12px;align-items:center;text-align:center;",
                        Icon { name: IconName::Inbox, size: 22, class: "cw-text-subtle".to_string() }
                        span { class: "cw-text-xs cw-text-muted", "No notifications recorded yet." }
                    }
                } else {
                    div {
                        class: "cw-stack-xs",
                        style: "overflow-y:auto;max-height:290px;padding-right:2px;",
                        for item in filtered {
                            {
                                let (dot_var, ic) = match item.severity {
                                    StatusSeverity::Informational => ("var(--cw-status-info)", IconName::Info),
                                    StatusSeverity::Success => ("var(--cw-status-success)", IconName::CheckCircle),
                                    StatusSeverity::Warning => ("var(--cw-status-warning)", IconName::AlertTriangle),
                                    StatusSeverity::Error => ("var(--cw-status-danger)", IconName::AlertTriangle),
                                };
                                rsx! {
                                    div {
                                        key: "hist-{item.id}",
                                        class: "cw-card cw-row",
                                        style: "padding:9px 11px;border-radius:12px;align-items:flex-start;gap:9px;",
                                        span {
                                            style: "color:{dot_var};display:flex;margin-top:2px;flex-shrink:0;",
                                            Icon { name: ic, size: 15 }
                                        }
                                        div {
                                            class: "cw-stack-xs cw-flex-1",
                                            div {
                                                class: "cw-row-between",
                                                span { class: "cw-text-xs cw-text-fg", style: "font-weight:700;", "{item.title}" }
                                                span { class: "cw-mono cw-text-subtle", style: "font-size:10px;", "#{item.id}" }
                                            }
                                            if let Some(d) = item.description {
                                                p { class: "cw-text-xs cw-text-muted", "{d}" }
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
}
