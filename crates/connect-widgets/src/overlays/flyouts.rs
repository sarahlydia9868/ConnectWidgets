use std::rc::Rc;

use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::input::{Button, ButtonVariant, ControlSize};

#[component]
pub fn Popover(
    label: String,
    #[props(default = ButtonVariant::Standard)] variant: ButtonVariant,
    #[props(default)] icon: Option<IconName>,
    #[props(default = false)] align_end: bool,
    children: Element,
) -> Element {
    let mut open = use_signal(|| false);
    let mut flip_up = use_signal(|| false);
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);

    let is_open = open();
    let flip_attr = if flip_up() { "top" } else { "bottom" };
    let align_attr = if align_end { "end" } else { "start" };

    rsx! {
        div {
            class: if is_open { "cw-anchor-wrap cw-flyout-open" } else { "cw-anchor-wrap" },
            onmounted: move |evt| anchor_data.set(Some(evt.data())),
            Button {
                variant: variant,
                left_icon: icon,
                onclick: move |_| {
                    let next = !open();
                    open.set(next);
                    if next {
                        spawn(async move {
                            if let Some(el) = anchor_data() {
                                if let Ok(rect) = el.get_client_rect().await {
                                    flip_up.set(rect.origin.y > 440.0);
                                }
                            }
                        });
                    }
                },
                "{label}"
            }
            if is_open {
                div { class: "cw-backdrop-dismiss", onclick: move |_| open.set(false) }
                div {
                    role: "dialog",
                    "data-align": "{align_attr}",
                    "data-flip": "{flip_attr}",
                    class: "cw-flyout cw-anim-flyout cw-dropdown-panel",
                    style: "min-width:240px;padding:16px;",
                    {children}
                }
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FlyoutMenuItem {
    pub id: String,
    pub label: String,
    pub icon: Option<IconName>,
    pub shortcut: Option<String>,
    pub danger: bool,
    pub divider_before: bool,
    pub disabled: bool,
}

impl FlyoutMenuItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            danger: false,
            divider_before: false,
            disabled: false,
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn danger_with_divider(mut self) -> Self {
        self.danger = true;
        self.divider_before = true;
        self
    }
}

#[component]
pub fn MenuFlyout(
    label: String,
    #[props(default = ButtonVariant::Standard)] variant: ButtonVariant,
    #[props(default)] icon: Option<IconName>,
    #[props(default = false)] align_end: bool,
    items: Vec<FlyoutMenuItem>,
    on_select: EventHandler<String>,
) -> Element {
    let mut open = use_signal(|| false);
    let mut flip_up = use_signal(|| false);
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);

    let is_open = open();
    let flip_attr = if flip_up() { "top" } else { "bottom" };
    let align_attr = if align_end { "end" } else { "start" };

    rsx! {
        div {
            class: if is_open { "cw-anchor-wrap cw-flyout-open" } else { "cw-anchor-wrap" },
            onmounted: move |evt| anchor_data.set(Some(evt.data())),
            Button {
                variant: variant,
                left_icon: icon,
                right_icon: Some(if is_open { IconName::ChevronUp } else { IconName::ChevronDown }),
                onclick: move |_| {
                    let next = !open();
                    open.set(next);
                    if next {
                        spawn(async move {
                            if let Some(el) = anchor_data() {
                                if let Ok(rect) = el.get_client_rect().await {
                                    flip_up.set(rect.origin.y > 440.0);
                                }
                            }
                        });
                    }
                },
                "{label}"
            }

            if is_open {
                div { class: "cw-backdrop-dismiss", onclick: move |_| open.set(false) }
                div {
                    role: "menu",
                    "data-align": "{align_attr}",
                    "data-flip": "{flip_attr}",
                    class: "cw-flyout cw-anim-flyout cw-dropdown-panel",
                    style: "min-width:210px;",
                    for item in items.iter() {
                        {
                            let id = item.id.clone();
                            let lbl = item.label.clone();
                            let ic = item.icon;
                            let sc = item.shortcut.clone();
                            let danger = item.danger;
                            let div_before = item.divider_before;
                            let disabled = item.disabled;
                            rsx! {
                                div {
                                    key: "{id}",
                                    if div_before {
                                        div { style: "height:1px;background:var(--cw-border);margin:4px 0;" }
                                    }
                                    button {
                                        r#type: "button",
                                        role: "menuitem",
                                        disabled: disabled,
                                        "data-danger": "{danger}",
                                        class: "cw-menu-item",
                                        onclick: move |_| {
                                            if !disabled {
                                                open.set(false);
                                                on_select.call(id.clone());
                                            }
                                        },
                                        span {
                                            class: "cw-row",
                                            if let Some(icon_name) = ic {
                                                Icon { name: icon_name, size: 14 }
                                            }
                                            span { "{lbl}" }
                                        }
                                        if let Some(shortcut) = sc {
                                            span { class: "cw-mono cw-text-xs cw-text-subtle", "{shortcut}" }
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

#[component]
pub fn Tooltip(
    text: String,
    children: Element,
) -> Element {
    let mut visible = use_signal(|| false);
    let is_vis = visible();

    rsx! {
        span {
            class: if is_vis { "cw-anchor-wrap cw-flyout-open" } else { "cw-anchor-wrap" },
            onmouseenter: move |_| visible.set(true),
            onmouseleave: move |_| visible.set(false),
            {children}
            if is_vis {
                span {
                    role: "tooltip",
                    class: "cw-flyout cw-anim-pop cw-text-xs",
                    style: "position:absolute;left:50%;bottom:calc(100% + 8px);transform:translateX(-50%);\
                            z-index:85;padding:6px 11px;border-radius:10px;white-space:nowrap;pointer-events:none;font-weight:600;",
                    "{text}"
                }
            }
        }
    }
}

#[component]
pub fn TeachingTip(
    is_open: bool,
    on_close: EventHandler<MouseEvent>,
    title: String,
    subtitle: String,
    #[props(default)] icon: Option<IconName>,
    #[props(default)] action_label: Option<String>,
    #[props(default)] on_action: Option<EventHandler<MouseEvent>>,
) -> Element {
    if !is_open {
        return rsx! {};
    }

    rsx! {
        div {
            role: "region",
            aria_label: "{title}",
            class: "cw-flyout cw-anim-pop cw-stack-sm",
            style: "border-radius:18px;padding:16px;max-width:400px;border-color:rgba(var(--cw-accent-border-rgb),0.5);",
            div {
                class: "cw-row-between",
                style: "align-items:flex-start;",
                div {
                    class: "cw-row",
                    style: "align-items:flex-start;",
                    if let Some(ic) = icon {
                        span {
                            style: "width:32px;height:32px;border-radius:10px;background:rgba(var(--cw-accent-rgb),0.2);\
                                    display:flex;align-items:center;justify-content:center;flex-shrink:0;",
                            Icon { name: ic, size: 16, class: "cw-text-accent".to_string() }
                        }
                    }
                    div {
                        class: "cw-stack-xs",
                        h4 { class: "cw-text-sm cw-text-fg", style: "font-weight:700;margin:0;", "{title}" }
                        p { class: "cw-text-xs cw-text-muted", "{subtitle}" }
                    }
                }
                button {
                    r#type: "button",
                    aria_label: "Dismiss tip",
                    class: "cw-text-subtle",
                    style: "cursor:pointer;display:flex;padding:2px;",
                    onclick: move |evt| on_close.call(evt),
                    Icon { name: IconName::X, size: 14 }
                }
            }
            if let Some(act_lbl) = action_label {
                div {
                    style: "display:flex;justify-content:flex-end;",
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Accent,
                        onclick: move |evt: MouseEvent| {
                            if let Some(act) = &on_action {
                                act.call(evt.clone());
                            }
                            on_close.call(evt);
                        },
                        "{act_lbl}"
                    }
                }
            }
        }
    }
}
