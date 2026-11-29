use std::collections::HashMap;

use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::windows::{FloatingPosition, FloatingWindow};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DockZone {
    Left,
    Center,
    Right,
    Bottom,
    Floating,
}

impl DockZone {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Floating => "floating",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Center => "Center",
            Self::Right => "Right",
            Self::Bottom => "Bottom",
            Self::Floating => "Float",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DockPanelTab {
    pub id: String,
    pub title: String,
    pub zone: DockZone,
    pub icon: Option<IconName>,
    pub summary: String,
}

impl DockPanelTab {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        zone: DockZone,
        summary: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            zone,
            icon: None,
            summary: summary.into(),
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

pub fn relocate_dock_tab(
    tabs: &[DockPanelTab],
    tab_id: &str,
    target_zone: DockZone,
) -> Vec<DockPanelTab> {
    let mut next = tabs.to_vec();
    if let Some(pos) = next.iter().position(|t| t.id == tab_id) {
        let mut moved = next.remove(pos);
        moved.zone = target_zone;
        next.push(moved);
    }
    next
}

#[component]
fn DockZonePane(
    zone: DockZone,
    tabs: Vec<DockPanelTab>,
    active_tab_id: Option<String>,
    dragging_tab: Option<String>,
    hovered_zone: Option<DockZone>,
    on_select_tab: EventHandler<String>,
    on_start_drag_tab: EventHandler<String>,
    on_float_tab: EventHandler<String>,
) -> Element {
    let selected = active_tab_id
        .and_then(|aid| tabs.iter().find(|t| t.id == aid).cloned())
        .or_else(|| tabs.first().cloned());
    let is_drop_highlight = dragging_tab.is_some() && hovered_zone == Some(zone);

    let sel_id = selected.as_ref().map(|s| s.id.clone()).unwrap_or_default();
    let mut prev_sel = use_signal(|| sel_id.clone());
    let mut dock_dir = use_signal(|| "right");
    if *prev_sel.peek() != sel_id {
        let prev = prev_sel.peek().clone();
        let old_i = tabs.iter().position(|t| t.id == prev).unwrap_or(0);
        let new_i = tabs.iter().position(|t| t.id == sel_id).unwrap_or(0);
        dock_dir.set(if new_i < old_i { "left" } else { "right" });
        prev_sel.set(sel_id);
    }
    let cur_dock_dir = *dock_dir.peek();

    rsx! {
        div {
            "data-zone": "{zone.as_str()}",
            "data-drop-active": "{is_drop_highlight}",
            class: "cw-dock-pane",
            div {
                class: "cw-dock-tabstrip",
                for tab in tabs.iter() {
                    {
                        let tid_sel = tab.id.clone();
                        let tid_drag = tab.id.clone();
                        let tid_touch_sel = tab.id.clone();
                        let tid_touch_drag = tab.id.clone();
                        let tid_flt = tab.id.clone();
                        let is_active = selected.as_ref().map(|s| s.id == tab.id).unwrap_or(false);
                        rsx! {
                            div {
                                key: "{tab.id}",
                                "data-active": "{is_active}",
                                class: "cw-dock-tab cw-tab-chip",
                                title: "Drag tab to dock into another split zone",
                                onmousedown: move |evt| {
                                    evt.prevent_default();
                                    on_select_tab.call(tid_sel.clone());
                                    on_start_drag_tab.call(tid_drag.clone());
                                },
                                onclick: move |_| on_select_tab.call(tid_touch_sel.clone()),
                                oncontextmenu: move |evt| {
                                    evt.prevent_default();
                                    on_start_drag_tab.call(tid_touch_drag.clone());
                                },
                                if let Some(ic) = tab.icon {
                                    Icon { name: ic, size: 13 }
                                }
                                span { class: "cw-truncate", "{tab.title}" }
                                button {
                                    r#type: "button",
                                    title: "Detach tab into floating window",
                                    aria_label: "Float {tab.title}",
                                    class: "cw-dock-float-btn",
                                    onmousedown: move |evt| evt.stop_propagation(),
                                    onclick: move |evt| {
                                        evt.stop_propagation();
                                        on_float_tab.call(tid_flt.clone());
                                    },
                                    Icon { name: IconName::ExternalLink, size: 11 }
                                }
                            }
                        }
                    }
                }
            }
            div {
                class: "cw-dock-body",
                if let Some(cur) = selected {
                    div {
                        key: "{cur.id}",
                        "data-tab-dir": "{cur_dock_dir}",
                        class: "cw-tab-stage cw-stack-xs",
                        div {
                            class: "cw-row",
                            style: "gap:6px;",
                            if let Some(ic) = cur.icon {
                                Icon { name: ic, size: 15, class: "cw-text-accent".to_string() }
                            }
                            span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{cur.title}" }
                        }
                        p { class: "cw-text-xs cw-text-muted", style: "margin:0;", "{cur.summary}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn DockableWorkspace(
    tabs: Vec<DockPanelTab>,
    #[props(default)] on_change: Option<EventHandler<Vec<DockPanelTab>>>,
    #[props(default)] style: String,
) -> Element {
    let mut prev_prop = use_signal(|| tabs.clone());
    let mut live_tabs = use_signal(|| tabs.clone());
    let mut active_by_zone: Signal<HashMap<DockZone, String>> = use_signal(HashMap::new);
    let mut dragging_tab: Signal<Option<String>> = use_signal(|| None);
    let mut hovered_zone: Signal<Option<DockZone>> = use_signal(|| None);

    if *prev_prop.peek() != tabs {
        prev_prop.set(tabs.clone());
        live_tabs.set(tabs);
    }

    let apply_move = move |mut lt: Signal<Vec<DockPanelTab>>,
                           mut az: Signal<HashMap<DockZone, String>>,
                           tid: String,
                           zone: DockZone| {
        let next = relocate_dock_tab(&lt.read(), &tid, zone);
        az.write().insert(zone, tid);
        lt.set(next.clone());
        if let Some(cb) = &on_change {
            cb.call(next);
        }
    };

    let all = live_tabs.read().clone();
    let zone_tabs = |z: DockZone| -> Vec<DockPanelTab> {
        all.iter().filter(|t| t.zone == z).cloned().collect()
    };
    let left_tabs = zone_tabs(DockZone::Left);
    let center_tabs = zone_tabs(DockZone::Center);
    let right_tabs = zone_tabs(DockZone::Right);
    let bottom_tabs = zone_tabs(DockZone::Bottom);
    let floating_tabs = zone_tabs(DockZone::Floating);
    let cur_drag = dragging_tab();
    let cur_hover = hovered_zone();
    let act_map = active_by_zone.read().clone();

    rsx! {
        div {
            aria_label: "Dockable studio workspace",
            class: "cw-dock-workspace",
            style: "{style}",
            onmouseup: move |_| {
                if let (Some(tid), Some(z)) = (dragging_tab(), hovered_zone()) {
                    apply_move(live_tabs, active_by_zone, tid, z);
                }
                dragging_tab.set(None);
                hovered_zone.set(None);
            },

            div {
                class: "cw-dock-top-row",
                if !left_tabs.is_empty() {
                    DockZonePane {
                        zone: DockZone::Left,
                        tabs: left_tabs,
                        active_tab_id: act_map.get(&DockZone::Left).cloned(),
                        dragging_tab: cur_drag.clone(),
                        hovered_zone: cur_hover,
                        on_select_tab: move |id| {
                            active_by_zone.write().insert(DockZone::Left, id);
                        },
                        on_start_drag_tab: move |id| dragging_tab.set(Some(id)),
                        on_float_tab: move |id| apply_move(live_tabs, active_by_zone, id, DockZone::Floating),
                    }
                }
                DockZonePane {
                    zone: DockZone::Center,
                    tabs: center_tabs,
                    active_tab_id: act_map.get(&DockZone::Center).cloned(),
                    dragging_tab: cur_drag.clone(),
                    hovered_zone: cur_hover,
                    on_select_tab: move |id| {
                        active_by_zone.write().insert(DockZone::Center, id);
                    },
                    on_start_drag_tab: move |id| dragging_tab.set(Some(id)),
                    on_float_tab: move |id| apply_move(live_tabs, active_by_zone, id, DockZone::Floating),
                }
                if !right_tabs.is_empty() {
                    DockZonePane {
                        zone: DockZone::Right,
                        tabs: right_tabs,
                        active_tab_id: act_map.get(&DockZone::Right).cloned(),
                        dragging_tab: cur_drag.clone(),
                        hovered_zone: cur_hover,
                        on_select_tab: move |id| {
                            active_by_zone.write().insert(DockZone::Right, id);
                        },
                        on_start_drag_tab: move |id| dragging_tab.set(Some(id)),
                        on_float_tab: move |id| apply_move(live_tabs, active_by_zone, id, DockZone::Floating),
                    }
                }
            }

            if !bottom_tabs.is_empty() {
                DockZonePane {
                    zone: DockZone::Bottom,
                    tabs: bottom_tabs,
                    active_tab_id: act_map.get(&DockZone::Bottom).cloned(),
                    dragging_tab: cur_drag.clone(),
                    hovered_zone: cur_hover,
                    on_select_tab: move |id| {
                        active_by_zone.write().insert(DockZone::Bottom, id);
                    },
                    on_start_drag_tab: move |id| dragging_tab.set(Some(id)),
                    on_float_tab: move |id| apply_move(live_tabs, active_by_zone, id, DockZone::Floating),
                }
            }

            if cur_drag.is_some() {
                div {
                    class: "cw-dock-compass-scrim",
                    onclick: move |_| {
                        dragging_tab.set(None);
                        hovered_zone.set(None);
                    },
                    div {
                        class: "cw-dock-compass",
                        onclick: move |evt| evt.stop_propagation(),
                        for z in [
                            DockZone::Left,
                            DockZone::Center,
                            DockZone::Right,
                            DockZone::Bottom,
                            DockZone::Floating,
                        ] {
                            div {
                                key: "{z.as_str()}",
                                "data-zone": "{z.as_str()}",
                                "data-hovered": "{cur_hover == Some(z)}",
                                class: "cw-dock-compass-target",
                                onmouseenter: move |_| hovered_zone.set(Some(z)),
                                onmouseleave: move |_| {
                                    if hovered_zone() == Some(z) {
                                        hovered_zone.set(None);
                                    }
                                },
                                onclick: move |_| {
                                    if let Some(tid) = dragging_tab() {
                                        apply_move(live_tabs, active_by_zone, tid, z);
                                    }
                                    dragging_tab.set(None);
                                    hovered_zone.set(None);
                                },
                                "{z.label()}"
                            }
                        }
                    }
                }
            }

            for ftab in floating_tabs {
                {
                    let redock_id = ftab.id.clone();
                    let close_id = ftab.id.clone();
                    rsx! {
                        FloatingWindow {
                            key: "flt-{ftab.id}",
                            is_open: true,
                            position: FloatingPosition::Inline,
                            title: ftab.title.clone(),
                            icon: ftab.icon,
                            on_close: move |_| apply_move(live_tabs, active_by_zone, close_id.clone(), DockZone::Right),
                            div {
                                class: "cw-stack-sm",
                                p { class: "cw-text-xs cw-text-muted", style: "margin:0;", "{ftab.summary}" }
                                button {
                                    r#type: "button",
                                    class: "cw-btn-accent cw-text-xs",
                                    style: "height:28px;padding:0 10px;border-radius:8px;font-weight:700;cursor:pointer;align-self:flex-start;",
                                    onclick: move |_| apply_move(live_tabs, active_by_zone, redock_id.clone(), DockZone::Center),
                                    "Re-dock to Center"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
