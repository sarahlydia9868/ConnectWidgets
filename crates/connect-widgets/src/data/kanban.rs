use dioxus::prelude::*;

use crate::feedback::{Avatar, BadgeSeverity, InfoBadge};
use crate::theme::compute_accent_palette;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct KanbanCard {
    pub id: String,
    pub title: String,
    pub tag: String,
    pub severity: BadgeSeverity,
    pub assignee: String,
}

impl KanbanCard {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        tag: impl Into<String>,
        severity: BadgeSeverity,
        assignee: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            tag: tag.into(),
            severity,
            assignee: assignee.into(),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct KanbanColumn {
    pub id: String,
    pub title: String,
    pub accent_hex: String,
    pub cards: Vec<KanbanCard>,
}

impl KanbanColumn {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        accent_hex: impl Into<String>,
        cards: Vec<KanbanCard>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            accent_hex: accent_hex.into(),
            cards,
        }
    }
}

pub fn move_kanban_card(
    columns: &[KanbanColumn],
    card_id: &str,
    target_col_id: &str,
    target_idx: Option<usize>,
) -> Vec<KanbanColumn> {
    let mut next = columns.to_vec();
    let mut extracted: Option<KanbanCard> = None;
    for col in &mut next {
        if let Some(pos) = col.cards.iter().position(|c| c.id == card_id) {
            extracted = Some(col.cards.remove(pos));
            break;
        }
    }
    if let Some(card) = extracted {
        if let Some(dest) = next.iter_mut().find(|c| c.id == target_col_id) {
            let insert_at = target_idx.unwrap_or(dest.cards.len()).min(dest.cards.len());
            dest.cards.insert(insert_at, card);
        }
    }
    next
}

#[component]
pub fn KanbanBoard(
    columns: Vec<KanbanColumn>,
    #[props(default)] on_change: Option<EventHandler<Vec<KanbanColumn>>>,
) -> Element {
    let mut prev_prop = use_signal(|| columns.clone());
    let mut live_cols = use_signal(|| columns.clone());
    let mut dragging_card: Signal<Option<String>> = use_signal(|| None);
    let mut hover_target: Signal<Option<(String, Option<usize>)>> = use_signal(|| None);

    if *prev_prop.peek() != columns {
        prev_prop.set(columns.clone());
        live_cols.set(columns);
    }

    let cur_drag = dragging_card();
    let cur_hover = hover_target();
    let cols = live_cols.read().clone();

    rsx! {
        div {
            aria_label: "Interactive Kanban board",
            class: "cw-kanban-board",
            onmouseup: move |_| {
                if let (Some(cid), Some((col_id, idx))) = (dragging_card(), hover_target()) {
                    let next = move_kanban_card(&live_cols.read(), &cid, &col_id, idx);
                    live_cols.set(next.clone());
                    if let Some(cb) = &on_change {
                        cb.call(next);
                    }
                }
                dragging_card.set(None);
                hover_target.set(None);
            },

            for col in cols {
                {
                    let col_id = col.id.clone();
                    let col_hover_id = col.id.clone();
                    let rgb = compute_accent_palette(&col.accent_hex).rgb;
                    let is_col_targeted = cur_drag.is_some()
                        && cur_hover.as_ref().map(|(c, _)| c == &col.id).unwrap_or(false);

                    rsx! {
                        div {
                            key: "{col.id}",
                            "data-drop-target": "{is_col_targeted}",
                            class: "cw-kanban-col",
                            onmouseenter: move |_| {
                                if dragging_card().is_some() {
                                    hover_target.set(Some((col_hover_id.clone(), None)));
                                }
                            },
                            div {
                                class: "cw-row-between",
                                style: "padding-bottom:6px;border-bottom:1px solid rgba({rgb},0.35);",
                                span {
                                    class: "cw-row",
                                    style: "gap:7px;",
                                    span {
                                        style: "width:9px;height:9px;border-radius:999px;background:rgb({rgb});",
                                    }
                                    span { class: "cw-text-xs cw-text-fg", style: "font-weight:700;", "{col.title}" }
                                }
                                InfoBadge {
                                    value: col.cards.len().to_string(),
                                    severity: BadgeSeverity::Neutral,
                                }
                            }

                            div {
                                class: "cw-kanban-cards",
                                for (c_idx, card) in col.cards.iter().enumerate() {
                                    {
                                        let cid = card.id.clone();
                                        let col_enter = col_id.clone();
                                        let is_being_dragged = cur_drag.as_deref() == Some(card.id.as_str());
                                        let show_slot_above = cur_drag.is_some()
                                            && !is_being_dragged
                                            && cur_hover.as_ref() == Some(&(col_id.clone(), Some(c_idx)));
                                        rsx! {
                                            if show_slot_above {
                                                div { key: "slot-{card.id}", class: "cw-kanban-placeholder" }
                                            }
                                            div {
                                                key: "{card.id}",
                                                "data-dragging": "{is_being_dragged}",
                                                class: "cw-kanban-card",
                                                onmousedown: move |evt| {
                                                    evt.prevent_default();
                                                    dragging_card.set(Some(cid.clone()));
                                                },
                                                onmouseenter: move |evt| {
                                                    evt.stop_propagation();
                                                    if dragging_card().is_some() {
                                                        hover_target.set(Some((col_enter.clone(), Some(c_idx))));
                                                    }
                                                },
                                                div {
                                                    class: "cw-text-xs cw-text-fg",
                                                    style: "font-weight:600;",
                                                    "{card.title}"
                                                }
                                                div {
                                                    class: "cw-row-between",
                                                    style: "margin-top:6px;",
                                                    InfoBadge {
                                                        value: card.tag.clone(),
                                                        severity: card.severity,
                                                    }
                                                    Avatar {
                                                        name: card.assignee.clone(),
                                                        size_px: 22,
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                if is_col_targeted
                                    && cur_hover.as_ref().and_then(|(_, idx)| *idx).is_none()
                                {
                                    div { class: "cw-kanban-placeholder" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
