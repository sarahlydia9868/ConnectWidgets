use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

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
    let mut open_menu: Signal<Option<String>> = use_signal(|| None);
    let mut open_sub: Signal<Option<String>> = use_signal(|| None);

    let cur_open = open_menu();
    let cur_sub = open_sub();

    rsx! {
        if cur_open.is_some() {
            div {
                class: "cw-backdrop-dismiss",
                onclick: move |_| {
                    open_menu.set(None);
                    open_sub.set(None);
                },
            }
        }

        nav {
            role: "menubar",
            aria_label: "Application menu bar",
            class: "cw-menubar",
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
                    let mid_hover = menu.id.clone();
                    let is_open = cur_open.as_deref() == Some(menu.id.as_str());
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
                                onclick: move |_| {
                                    if open_menu().as_deref() == Some(mid.as_str()) {
                                        open_menu.set(None);
                                    } else {
                                        open_menu.set(Some(mid.clone()));
                                    }
                                    open_sub.set(None);
                                },
                                onmouseenter: move |_| {
                                    if open_menu().is_some() {
                                        open_menu.set(Some(mid_hover.clone()));
                                        open_sub.set(None);
                                    }
                                },
                                "{menu.label}"
                            }

                            if is_open {
                                div {
                                    role: "menu",
                                    class: "cw-flyout cw-menubar-popup cw-anim-flyout",
                                    for (ei, entry) in menu.items.into_iter().enumerate() {
                                        match entry {
                                            AppMenuEntry::Separator => rsx! {
                                                div { key: "sep-{ei}", class: "cw-menubar-sep" }
                                            },
                                            AppMenuEntry::Action { id, label, shortcut, checked, icon } => {
                                                let act_id = id.clone();
                                                rsx! {
                                                    button {
                                                        key: "{id}",
                                                        r#type: "button",
                                                        role: "menuitem",
                                                        class: "cw-menu-item",
                                                        onmouseenter: move |_| open_sub.set(None),
                                                        onclick: move |_| {
                                                            open_menu.set(None);
                                                            open_sub.set(None);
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
                                                            span { "{label}" }
                                                            Icon { name: IconName::ChevronRight, size: 13, class: "cw-text-muted".to_string() }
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
