use std::rc::Rc;

use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::overlays::{boundary_enabled_menu_index, step_enabled_menu_index};
use crate::theme::use_connect_theme;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AppMenuEntry {
    Action {
        id: String,
        label: String,
        shortcut: Option<String>,
        checked: Option<bool>,
        icon: Option<IconName>,
    },
    Separator,
    Submenu {
        label: String,
        items: Vec<AppMenuEntry>,
    },
}

impl AppMenuEntry {
    pub fn action(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::Action {
            id: id.into(),
            label: label.into(),
            shortcut: None,
            checked: None,
            icon: None,
        }
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        if let Self::Action { shortcut: s, .. } = &mut self {
            *s = Some(shortcut.into());
        }
        self
    }

    pub fn with_checked(mut self, checked: bool) -> Self {
        if let Self::Action { checked: c, .. } = &mut self {
            *c = Some(checked);
        }
        self
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        if let Self::Action { icon: ic, .. } = &mut self {
            *ic = Some(icon);
        }
        self
    }

    pub fn submenu(label: impl Into<String>, items: Vec<AppMenuEntry>) -> Self {
        Self::Submenu {
            label: label.into(),
            items,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AppTopMenu {
    pub id: String,
    pub label: String,
    pub items: Vec<AppMenuEntry>,
}

impl AppTopMenu {
    pub fn new(id: impl Into<String>, label: impl Into<String>, items: Vec<AppMenuEntry>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items,
        }
    }
}

#[component]
pub fn AppMenuBar(
    menus: Vec<AppTopMenu>,
    #[props(default)] brand_label: Option<String>,
    #[props(default)] on_action: Option<EventHandler<String>>,
) -> Element {
    let theme = use_connect_theme();
    let mut open_menu: Signal<Option<String>> = use_signal(|| None);
    let mut open_sub: Signal<Option<String>> = use_signal(|| None);
    let mut highlight_idx: Signal<Option<usize>> = use_signal(|| None);
    let mut triggers: Signal<Vec<(String, Rc<MountedData>)>> = use_signal(Vec::new);
    let mut popup_geom = use_signal(|| (12.0_f64, 48.0_f64, false, false));

    use_effect(move || {
        if let Some(active_id) = open_menu() {
            let mounted = triggers
                .peek()
                .iter()
                .find(|(id, _)| *id == active_id)
                .map(|(_, rc)| rc.clone());
            spawn(async move {
                let (vw, _vh) = theme.viewport_size().await;
                if let Some(el) = mounted {
                    if let Ok(rect) = el.get_client_rect().await {
                        let pw = 224.0_f64.min((vw - 24.0).max(160.0));
                        let lx = rect.origin.x.clamp(12.0, (vw - pw - 12.0).max(12.0));
                        let ty = (rect.origin.y + rect.size.height + 5.0).max(12.0);
                        let flip_sub = lx + pw + 195.0 > vw - 12.0;
                        popup_geom.set((lx, ty, flip_sub, true));
                    }
                }
            });
        } else {
            popup_geom.set((12.0, 48.0, false, false));
        }
    });

    let cur_open = open_menu();
    let cur_sub = open_sub();
    let cur_hi = highlight_idx();
    let (pop_x, pop_y, flip_sub, pop_ready) = popup_geom();
    let menus_for_key = menus.clone();

    rsx! {
        if cur_open.is_some() {
            div {
                class: "cw-backdrop-dismiss",
                onclick: move |_| {
                    open_menu.set(None);
                    open_sub.set(None);
                    highlight_idx.set(None);
                },
            }
        }

        nav {
            role: "menubar",
            aria_label: "Application menu bar",
            class: "cw-menubar",
            onkeydown: move |evt| {
                if menus_for_key.is_empty() {
                    return;
                }
                let active_m_idx = open_menu()
                    .and_then(|id| menus_for_key.iter().position(|m| m.id == id));
                match evt.key() {
                    Key::Escape if active_m_idx.is_some() => {
                        evt.prevent_default();
                        open_menu.set(None);
                        open_sub.set(None);
                        highlight_idx.set(None);
                    }
                    Key::ArrowRight if active_m_idx.is_some() => {
                        evt.prevent_default();
                        let next_m = (active_m_idx.unwrap_or(0) + 1) % menus_for_key.len();
                        let flags: Vec<bool> = menus_for_key[next_m]
                            .items
                            .iter()
                            .map(|e| !matches!(e, AppMenuEntry::Separator))
                            .collect();
                        open_menu.set(Some(menus_for_key[next_m].id.clone()));
                        open_sub.set(None);
                        highlight_idx.set(boundary_enabled_menu_index(&flags, false));
                    }
                    Key::ArrowLeft if active_m_idx.is_some() => {
                        evt.prevent_default();
                        let cur_m = active_m_idx.unwrap_or(0);
                        let prev_m = if cur_m == 0 { menus_for_key.len() - 1 } else { cur_m - 1 };
                        let flags: Vec<bool> = menus_for_key[prev_m]
                            .items
                            .iter()
                            .map(|e| !matches!(e, AppMenuEntry::Separator))
                            .collect();
                        open_menu.set(Some(menus_for_key[prev_m].id.clone()));
                        open_sub.set(None);
                        highlight_idx.set(boundary_enabled_menu_index(&flags, false));
                    }
                    Key::ArrowDown if active_m_idx.is_some() => {
                        if let Some(mi) = active_m_idx {
                            evt.prevent_default();
                            let flags: Vec<bool> = menus_for_key[mi]
                                .items
                                .iter()
                                .map(|e| !matches!(e, AppMenuEntry::Separator))
                                .collect();
                            highlight_idx.set(step_enabled_menu_index(&flags, highlight_idx(), 1));
                        }
                    }
                    Key::ArrowUp if active_m_idx.is_some() => {
                        if let Some(mi) = active_m_idx {
                            evt.prevent_default();
                            let flags: Vec<bool> = menus_for_key[mi]
                                .items
                                .iter()
                                .map(|e| !matches!(e, AppMenuEntry::Separator))
                                .collect();
                            highlight_idx.set(step_enabled_menu_index(&flags, highlight_idx(), -1));
                        }
                    }
                    Key::Enter if active_m_idx.is_some() => {
                        if let (Some(mi), Some(ei)) = (active_m_idx, highlight_idx()) {
                            if let Some(entry) = menus_for_key[mi].items.get(ei) {
                                match entry {
                                    AppMenuEntry::Action { id, .. } => {
                                        evt.prevent_default();
                                        open_menu.set(None);
                                        open_sub.set(None);
                                        highlight_idx.set(None);
                                        if let Some(cb) = &on_action {
                                            cb.call(id.clone());
                                        }
                                    }
                                    AppMenuEntry::Submenu { label, .. } => {
                                        evt.prevent_default();
                                        open_sub.set(Some(label.clone()));
                                    }
                                    AppMenuEntry::Separator => {}
                                }
                            }
                        }
                    }
                    _ => {}
                }
            },
            if let Some(brand) = brand_label {
                span {
                    class: "cw-menubar-brand cw-row",
                    Icon { name: IconName::Sparkles, size: 14, class: "cw-text-accent".to_string() }
                    span { "{brand}" }
                }
            }

            for menu in menus {
                {
                    let mid = menu.id.clone();
                    let mid_mount = menu.id.clone();
                    let mid_hover = menu.id.clone();
                    let mid_key = menu.id.clone();
                    let open_flags: Vec<bool> = menu
                        .items
                        .iter()
                        .map(|e| !matches!(e, AppMenuEntry::Separator))
                        .collect();
                    let open_flags_key = open_flags.clone();
                    let is_open = cur_open.as_deref() == Some(menu.id.as_str());
                    let pop_vis = if pop_ready { "opacity:1;" } else { "opacity:0;pointer-events:none;" };
                    let pop_cls = if pop_ready {
                        "cw-flyout cw-menubar-popup cw-anim-flyout"
                    } else {
                        "cw-flyout cw-menubar-popup"
                    };
                    rsx! {
                        div {
                            key: "{menu.id}",
                            class: "cw-menubar-group",
                            button {
                                r#type: "button",
                                role: "menuitem",
                                aria_expanded: "{is_open}",
                                "data-open": "{is_open}",
                                class: "cw-menubar-trigger",
                                onmounted: move |evt| {
                                    let rc = evt.data();
                                    let mut list = triggers.write();
                                    if let Some(slot) = list.iter_mut().find(|(id, _)| *id == mid_mount) {
                                        slot.1 = rc;
                                    } else {
                                        list.push((mid_mount.clone(), rc));
                                    }
                                },
                                onkeydown: move |evt| {
                                    if matches!(evt.key(), Key::ArrowDown | Key::Enter) && open_menu().is_none() {
                                        evt.prevent_default();
                                        evt.stop_propagation();
                                        open_menu.set(Some(mid_key.clone()));
                                        open_sub.set(None);
                                        highlight_idx.set(boundary_enabled_menu_index(&open_flags_key, false));
                                    }
                                },
                                onclick: move |_| {
                                    if open_menu().as_deref() == Some(mid.as_str()) {
                                        open_menu.set(None);
                                        highlight_idx.set(None);
                                    } else {
                                        open_menu.set(Some(mid.clone()));
                                        highlight_idx.set(boundary_enabled_menu_index(&open_flags, false));
                                    }
                                    open_sub.set(None);
                                },
                                onmouseenter: move |_| {
                                    if open_menu().is_some() {
                                        open_menu.set(Some(mid_hover.clone()));
                                        open_sub.set(None);
                                        highlight_idx.set(None);
                                    }
                                },
                                "{menu.label}"
                            }

                            if is_open {
                                div {
                                    role: "menu",
                                    "data-flip-sub": "{flip_sub}",
                                    class: "{pop_cls}",
                                    style: "left:{pop_x:.1}px;top:{pop_y:.1}px;{pop_vis}",
                                    for (ei, entry) in menu.items.into_iter().enumerate() {
                                        match entry {
                                            AppMenuEntry::Separator => rsx! {
                                                div { key: "sep-{ei}", class: "cw-menubar-sep" }
                                            },
                                            AppMenuEntry::Action { id, label, shortcut, checked, icon } => {
                                                let act_id = id.clone();
                                                let is_hi = cur_hi == Some(ei);
                                                rsx! {
                                                    button {
                                                        key: "{id}",
                                                        r#type: "button",
                                                        role: "menuitem",
                                                        "data-highlighted": "{is_hi}",
                                                        class: "cw-menu-item",
                                                        onmouseenter: move |_| {
                                                            open_sub.set(None);
                                                            highlight_idx.set(Some(ei));
                                                        },
                                                        onmouseleave: move |_| {
                                                            if highlight_idx() == Some(ei) {
                                                                highlight_idx.set(None);
                                                            }
                                                        },
                                                        onclick: move |_| {
                                                            open_menu.set(None);
                                                            open_sub.set(None);
                                                            highlight_idx.set(None);
                                                            if let Some(cb) = &on_action {
                                                                cb.call(act_id.clone());
                                                            }
                                                        },
                                                        span {
                                                            class: "cw-row",
                                                            style: "gap:8px;",
                                                            if let Some(true) = checked {
                                                                Icon { name: IconName::Check, size: 13, class: "cw-text-accent".to_string() }
                                                            } else if let Some(ic) = icon {
                                                                Icon { name: ic, size: 14, class: "cw-text-muted".to_string() }
                                                            }
                                                            span { "{label}" }
                                                        }
                                                        if let Some(sc) = shortcut {
                                                            span { class: "cw-mono cw-text-subtle", style: "font-size:11px;", "{sc}" }
                                                        }
                                                    }
                                                }
                                            }
                                            AppMenuEntry::Submenu { label, items } => {
                                                let sub_key = label.clone();
                                                let sub_click = label.clone();
                                                let is_sub_open = cur_sub.as_deref() == Some(label.as_str());
                                                rsx! {
                                                    div {
                                                        key: "sub-{label}",
                                                        class: "cw-menubar-subwrap",
                                                        onmouseenter: move |_| open_sub.set(Some(sub_key.clone())),
                                                        button {
                                                            r#type: "button",
                                                            role: "menuitem",
                                                            aria_expanded: "{is_sub_open}",
                                                            class: "cw-menu-item",
                                                            onclick: move |evt| {
                                                                evt.stop_propagation();
                                                                if open_sub().as_deref() == Some(sub_click.as_str()) {
                                                                    open_sub.set(None);
                                                                } else {
                                                                    open_sub.set(Some(sub_click.clone()));
                                                                }
                                                            },
                                                            span { "{label}" }
                                                            Icon {
                                                                name: if is_sub_open { IconName::ChevronDown } else { IconName::ChevronRight },
                                                                size: 13,
                                                                class: "cw-text-muted".to_string(),
                                                            }
                                                        }
                                                        if is_sub_open {
                                                            div {
                                                                role: "menu",
                                                                class: "cw-flyout cw-menubar-subpopup cw-anim-flyout",
                                                                for sub_entry in items {
                                                                    if let AppMenuEntry::Action { id, label, shortcut, .. } = sub_entry {
                                                                        {
                                                                            let sub_act = id.clone();
                                                                            rsx! {
                                                                                button {
                                                                                    key: "{id}",
                                                                                    r#type: "button",
                                                                                    role: "menuitem",
                                                                                    class: "cw-menu-item",
                                                                                    onclick: move |_| {
                                                                                        open_menu.set(None);
                                                                                        open_sub.set(None);
                                                                                        if let Some(cb) = &on_action {
                                                                                            cb.call(sub_act.clone());
                                                                                        }
                                                                                    },
                                                                                    span { "{label}" }
                                                                                    if let Some(sc) = shortcut {
                                                                                        span { class: "cw-mono cw-text-subtle", style: "font-size:11px;", "{sc}" }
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

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct StatusSegment {
    pub id: String,
    pub label: String,
    pub icon: Option<IconName>,
    pub accent: bool,
}

impl StatusSegment {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            accent: false,
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn accent(mut self) -> Self {
        self.accent = true;
        self
    }
}

#[component]
pub fn StudioStatusBar(
    left_segments: Vec<StatusSegment>,
    #[props(default)] right_segments: Vec<StatusSegment>,
    #[props(default)] on_click_segment: Option<EventHandler<String>>,
) -> Element {
    rsx! {
        footer {
            role: "status",
            aria_label: "Studio status bar",
            class: "cw-statusbar",
            div {
                class: "cw-statusbar-side",
                for seg in left_segments {
                    {
                        let sid = seg.id.clone();
                        rsx! {
                            button {
                                key: "{seg.id}",
                                r#type: "button",
                                "data-accent": "{seg.accent}",
                                class: "cw-status-seg cw-mono",
                                onclick: move |_| {
                                    if let Some(cb) = &on_click_segment {
                                        cb.call(sid.clone());
                                    }
                                },
                                if let Some(ic) = seg.icon {
                                    Icon { name: ic, size: 12 }
                                }
                                span { "{seg.label}" }
                            }
                        }
                    }
                }
            }
            div {
                class: "cw-statusbar-side",
                for seg in right_segments {
                    {
                        let sid = seg.id.clone();
                        rsx! {
                            button {
                                key: "{seg.id}",
                                r#type: "button",
                                "data-accent": "{seg.accent}",
                                class: "cw-status-seg cw-mono",
                                onclick: move |_| {
                                    if let Some(cb) = &on_click_segment {
                                        cb.call(sid.clone());
                                    }
                                },
                                if let Some(ic) = seg.icon {
                                    Icon { name: ic, size: 12 }
                                }
                                span { "{seg.label}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
