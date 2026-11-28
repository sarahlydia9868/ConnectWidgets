use dioxus::prelude::*;

use crate::icons::IconName;
use crate::inputs::{Button, ButtonVariant, Checkbox, ControlSize};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TransferItem {
    pub id: String,
    pub label: String,
}

impl TransferItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// Moves items matching `selected_ids` between `available` and `assigned`.
pub fn transfer_selected_ids(
    available: &mut Vec<TransferItem>,
    assigned: &mut Vec<TransferItem>,
    selected_ids: &[String],
    to_assigned: bool,
) {
    if to_assigned {
        let mut moving = Vec::new();
        available.retain(|item| {
            if selected_ids.iter().any(|s| s == &item.id) {
                moving.push(item.clone());
                false
            } else {
                true
            }
        });
        assigned.extend(moving);
    } else {
        let mut moving = Vec::new();
        assigned.retain(|item| {
            if selected_ids.iter().any(|s| s == &item.id) {
                moving.push(item.clone());
                false
            } else {
                true
            }
        });
        available.extend(moving);
    }
}

#[component]
pub fn TransferList(
    #[props(default = "Available".to_string())] left_title: String,
    #[props(default = "Assigned".to_string())] right_title: String,
    available: Vec<TransferItem>,
    assigned: Vec<TransferItem>,
    on_change: EventHandler<(Vec<TransferItem>, Vec<TransferItem>)>,
) -> Element {
    let mut checked_ids: Signal<Vec<String>> = use_signal(Vec::new);

    let avail_snap = available.clone();
    let assign_snap = assigned.clone();
    let avail_all = available.clone();
    let assign_all = assigned.clone();
    let avail_back = available.clone();
    let assign_back = assigned.clone();
    let avail_clear = available.clone();
    let assign_clear = assigned.clone();

    rsx! {
        div {
            class: "cw-transfer-grid",
            div {
                class: "cw-transfer-col",
                div {
                    class: "cw-row-between",
                    style: "padding:8px 12px;border-bottom:1px solid var(--cw-border);",
                    span { class: "cw-text-xs cw-text-fg", style: "font-weight:700;", "{left_title}" }
                    span { class: "cw-mono cw-text-xs cw-text-muted", "{available.len()}" }
                }
                div {
                    class: "cw-transfer-list",
                    for item in available.iter() {
                        {
                            let (iid, key_id) = (item.id.clone(), item.id.clone());
                            let is_chk = checked_ids.read().iter().any(|x| x == &iid);
                            rsx! {
                                div {
                                    key: "av-{key_id}",
                                    class: "cw-transfer-row",
                                    Checkbox {
                                        checked: is_chk,
                                        label: Some(item.label.clone()),
                                        on_change: move |next: bool| {
                                            let mut list = checked_ids.write();
                                            if next && !list.iter().any(|x| x == &iid) {
                                                list.push(iid.clone());
                                            } else if !next {
                                                list.retain(|x| x != &iid);
                                            }
                                        },
                                    }
                                }
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-transfer-actions",
                Button {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Accent,
                    left_icon: Some(IconName::ChevronRight),
                    onclick: move |_| {
                        let mut av = avail_snap.clone();
                        let mut asg = assign_snap.clone();
                        let sel = checked_ids.read().clone();
                        transfer_selected_ids(&mut av, &mut asg, &sel, true);
                        checked_ids.set(Vec::new());
                        on_change.call((av, asg));
                    },
                    "Add"
                }
                Button {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Standard,
                    onclick: move |_| {
                        let mut av = avail_all.clone();
                        let mut asg = assign_all.clone();
                        asg.append(&mut av);
                        checked_ids.set(Vec::new());
                        on_change.call((av, asg));
                    },
                    "All »"
                }
                Button {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Standard,
                    left_icon: Some(IconName::ChevronLeft),
                    onclick: move |_| {
                        let mut av = avail_back.clone();
                        let mut asg = assign_back.clone();
                        let sel = checked_ids.read().clone();
                        transfer_selected_ids(&mut av, &mut asg, &sel, false);
                        checked_ids.set(Vec::new());
                        on_change.call((av, asg));
                    },
                    "Remove"
                }
                Button {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Subtle,
                    onclick: move |_| {
                        let mut av = avail_clear.clone();
                        let mut asg = assign_clear.clone();
                        av.append(&mut asg);
                        checked_ids.set(Vec::new());
                        on_change.call((av, asg));
                    },
                    "« None"
                }
            }

            div {
                class: "cw-transfer-col",
                div {
                    class: "cw-row-between",
                    style: "padding:8px 12px;border-bottom:1px solid var(--cw-border);",
                    span { class: "cw-text-xs cw-text-fg", style: "font-weight:700;", "{right_title}" }
                    span { class: "cw-mono cw-text-xs cw-text-accent", "{assigned.len()}" }
                }
                div {
                    class: "cw-transfer-list",
                    for item in assigned.iter() {
                        {
                            let (iid, key_id) = (item.id.clone(), item.id.clone());
                            let is_chk = checked_ids.read().iter().any(|x| x == &iid);
                            rsx! {
                                div {
                                    key: "as-{key_id}",
                                    class: "cw-transfer-row",
                                    Checkbox {
                                        checked: is_chk,
                                        label: Some(item.label.clone()),
                                        on_change: move |next: bool| {
                                            let mut list = checked_ids.write();
                                            if next && !list.iter().any(|x| x == &iid) {
                                                list.push(iid.clone());
                                            } else if !next {
                                                list.retain(|x| x != &iid);
                                            }
                                        },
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
