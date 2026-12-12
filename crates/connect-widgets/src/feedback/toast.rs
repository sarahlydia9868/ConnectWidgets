use dioxus::prelude::*;

use super::status::StatusSeverity;
use crate::icons::{Icon, IconName};

pub const MAX_VISIBLE_TOASTS: usize = 3;
pub const MAX_TOAST_HISTORY: usize = 40;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ToastPlacement {
    #[default]
    BottomRight,
    BottomCenter,
    TopCenter,
}

impl ToastPlacement {
    pub const fn as_attr(self) -> &'static str {
        match self {
            Self::BottomRight => "bottom-right",
            Self::BottomCenter => "bottom-center",
            Self::TopCenter => "top-center",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ToastVariant {
    #[default]
    Detailed,
    Compact,
}

impl ToastVariant {
    pub const fn as_attr(self) -> &'static str {
        match self {
            Self::Detailed => "detailed",
            Self::Compact => "compact",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ToastHistoryEntry {
    pub id: u64,
    pub title: String,
    pub description: Option<String>,
    pub severity: StatusSeverity,
}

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
    pub history: Signal<Vec<ToastHistoryEntry>>,
    pub unread_count: Signal<usize>,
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
        let title_str = title.into();
        {
            let mut hist = self.history.write();
            hist.push(ToastHistoryEntry {
                id,
                title: title_str.clone(),
                description: description.clone(),
                severity,
            });
            if hist.len() > MAX_TOAST_HISTORY {
                let drop_n = hist.len() - MAX_TOAST_HISTORY;
                hist.drain(0..drop_n);
            }
        }
        self.unread_count.set((self.unread_count)() + 1);

        let mut list = self.entries.write();
        cap_active_toasts(&mut list, MAX_VISIBLE_TOASTS);
        list.push(ToastMessage {
            id,
            title: title_str,
            description,
            severity,
            action_label,
            exiting: false,
        });
        id
    }

    pub fn mark_all_read(&mut self) {
        self.unread_count.set(0);
    }

    pub fn clear_history(&mut self) {
        self.history.write().clear();
        self.unread_count.set(0);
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

    pub(crate) fn remove_immediately(&mut self, id: u64) {
        self.entries.write().retain(|t| t.id != id);
    }
}

pub fn use_toast() -> ToastContext {
    use_context::<ToastContext>()
}

#[cfg(test)]
#[derive(Clone)]
struct MountLog(std::rc::Rc<std::cell::RefCell<Vec<u64>>>);

#[component]
pub fn ToastProvider(
    #[props(default)] placement: ToastPlacement,
    #[props(default)] variant: ToastVariant,
    #[props(default)] bottom_offset_px: Option<u32>,
    children: Element,
) -> Element {
    let entries = use_signal(Vec::<ToastMessage>::new);
    let next_id = use_signal(|| 0_u64);
    let history = use_signal(Vec::<ToastHistoryEntry>::new);
    let unread_count = use_signal(|| 0_usize);
    let ctx = ToastContext {
        entries,
        next_id,
        history,
        unread_count,
    };
    use_context_provider(|| ctx);

    rsx! {
        {children}
        ToastViewport { placement, variant, bottom_offset_px }
    }
}

/// Centered compact toast host using translucent capsule styling and gentle fade-slide motion.
#[component]
pub fn Toaster(
    #[props(default = ToastPlacement::BottomCenter)] placement: ToastPlacement,
    #[props(default = ToastVariant::Compact)] variant: ToastVariant,
    #[props(default)] bottom_offset_px: Option<u32>,
    children: Element,
) -> Element {
    rsx! {
        ToastProvider {
            placement,
            variant,
            bottom_offset_px,
            {children}
        }
    }
}

#[component]
fn ToastViewport(
    placement: ToastPlacement,
    variant: ToastVariant,
    bottom_offset_px: Option<u32>,
) -> Element {
    let ctx = use_toast();
    let list = ctx.entries.read().clone();
    let stack_style = bottom_offset_px.map(|px| match placement {
        ToastPlacement::TopCenter => format!("top:calc({px}px + var(--cw-safe-top, 0px));"),
        ToastPlacement::BottomRight | ToastPlacement::BottomCenter => {
            format!("bottom:calc({px}px + var(--cw-safe-bottom, 0px));")
        }
    });

    rsx! {
        div {
            aria_live: "polite",
            class: "cw-toast-stack",
            "data-placement": placement.as_attr(),
            "data-variant": variant.as_attr(),
            style: stack_style.unwrap_or_default(),
            for item in list {
                ToastItemSlot {
                    key: "{item.id}",
                    item: item.clone(),
                    variant,
                }
            }
        }
    }
}

#[component]
fn ToastItemSlot(item: ToastMessage, variant: ToastVariant) -> Element {
    let mut ctx = use_toast();
    let mut entered = use_signal(|| false);

    #[cfg(test)]
    {
        let mount_log = try_use_context::<MountLog>();
        use_hook(move || {
            if let Some(log) = mount_log {
                log.0.borrow_mut().push(item.id);
            }
        });
    }

    let toast_id = item.id;
    let title = item.title;
    let desc = item.description;
    let act = item.action_label;
    let is_exiting = item.exiting;
    let is_entered = entered();

    let slot_cls = if is_exiting {
        "cw-toast-slot cw-toast-slot-out"
    } else if is_entered {
        "cw-toast-slot"
    } else {
        "cw-toast-slot cw-toast-slot-in"
    };
    let anim_cls = if is_exiting {
        "cw-flyout cw-toast-item cw-toast-out cw-row-between"
    } else if is_entered {
        "cw-flyout cw-toast-item cw-row-between"
    } else {
        "cw-flyout cw-toast-item cw-toast-in cw-row-between"
    };
    let (stripe_color, glow_rgb, icon_name) = match item.severity {
        StatusSeverity::Informational => ("var(--cw-status-info)", "56, 189, 248", IconName::Info),
        StatusSeverity::Success => ("var(--cw-status-success)", "52, 211, 153", IconName::CheckCircle),
        StatusSeverity::Warning => ("var(--cw-status-warning)", "251, 191, 36", IconName::AlertTriangle),
        StatusSeverity::Error => ("var(--cw-status-danger)", "251, 113, 133", IconName::AlertCircle),
    };
    let compact_cls = if is_exiting {
        "cw-flyout cw-toaster-item cw-toaster-out"
    } else if is_entered {
        "cw-flyout cw-toaster-item"
    } else {
        "cw-flyout cw-toaster-item cw-toaster-in"
    };

    rsx! {
        div {
            "data-toast-id": "{toast_id}",
            "data-exiting": "{is_exiting}",
            class: "{slot_cls}",
            onanimationend: move |_| {
                if is_exiting {
                    ctx.remove_immediately(toast_id);
                } else if !entered() {
                    entered.set(true);
                }
            },
            div {
                class: "cw-toast-slot-inner",
                div {
                    class: "cw-toast-pad",
                    if variant == ToastVariant::Compact {
                        div {
                            role: "status",
                            class: "{compact_cls}",
                            onanimationend: move |evt| evt.stop_propagation(),
                            onclick: move |_| ctx.dismiss(toast_id),
                            if !is_exiting {
                                span {
                                    aria_hidden: "true",
                                    class: "cw-toaster-timer",
                                    onanimationend: move |evt| {
                                        evt.stop_propagation();
                                        ctx.dismiss(toast_id);
                                    },
                                }
                            }
                            span {
                                class: "cw-toaster-icon",
                                style: "color:{stripe_color};",
                                Icon { name: icon_name, size: 18 }
                            }
                            div {
                                class: "cw-toaster-body",
                                if let Some(d) = desc {
                                    div { class: "cw-toaster-title", "{title}" }
                                    div { class: "cw-toaster-msg", "{d}" }
                                } else {
                                    div { class: "cw-toaster-msg cw-toaster-msg-only", "{title}" }
                                }
                            }
                            if let Some(act_lbl) = act {
                                button {
                                    r#type: "button",
                                    class: "cw-btn-subtle cw-text-accent cw-toaster-action",
                                    onclick: move |evt| {
                                        evt.stop_propagation();
                                        ctx.dismiss(toast_id);
                                    },
                                    "{act_lbl}"
                                }
                            }
                        }
                    } else {
                        div {
                            role: "status",
                            class: "{anim_cls}",
                            style: "box-shadow:var(--cw-shadow-window),0 10px 28px -8px rgba({glow_rgb},0.26),inset 1px 1px 0 0 var(--cw-specular);",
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

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::dioxus_core::{ElementId, Template, WriteMutations};

    use super::*;

    #[derive(Default)]
    struct DomMutationSpy {
        removed: usize,
        inserted_or_moved: usize,
        replaced: usize,
        templates_loaded: usize,
    }

    impl WriteMutations for DomMutationSpy {
        fn append_children(&mut self, _id: ElementId, _m: usize) {
            self.inserted_or_moved += 1;
        }
        fn assign_node_id(&mut self, _path: &'static [u8], _id: ElementId) {}
        fn create_placeholder(&mut self, _id: ElementId) {}
        fn create_text_node(&mut self, _value: &str, _id: ElementId) {}
        fn load_template(&mut self, _template: Template, _index: usize, _id: ElementId) {
            self.templates_loaded += 1;
        }
        fn replace_node_with(&mut self, _id: ElementId, _m: usize) {
            self.replaced += 1;
        }
        fn replace_placeholder_with_nodes(&mut self, _path: &'static [u8], _m: usize) {
            self.replaced += 1;
        }
        fn insert_nodes_after(&mut self, _id: ElementId, _m: usize) {
            self.inserted_or_moved += 1;
        }
        fn insert_nodes_before(&mut self, _id: ElementId, _m: usize) {
            self.inserted_or_moved += 1;
        }
        fn set_attribute(
            &mut self,
            _name: &'static str,
            _ns: Option<&'static str>,
            _value: &dioxus::dioxus_core::AttributeValue,
            _id: ElementId,
        ) {
        }
        fn set_node_text(&mut self, _value: &str, _id: ElementId) {}
        fn create_event_listener(&mut self, _name: &'static str, _id: ElementId) {}
        fn remove_event_listener(&mut self, _name: &'static str, _id: ElementId) {}
        fn remove_node(&mut self, _id: ElementId) {
            self.removed += 1;
        }
        fn push_root(&mut self, _id: ElementId) {}
    }

    #[component]
    fn ToastKeyedHarness(
        mounts: Rc<RefCell<Vec<u64>>>,
        handle_out: Rc<RefCell<Option<ToastContext>>>,
    ) -> Element {
        use_context_provider(|| MountLog(mounts));
        rsx! {
            ToastProvider {
                ToastContextCapture { handle_out }
            }
        }
    }

    #[component]
    fn ToastContextCapture(handle_out: Rc<RefCell<Option<ToastContext>>>) -> Element {
        let ctx = use_toast();
        *handle_out.borrow_mut() = Some(ctx);
        rsx! { span {} }
    }

    #[test]
    fn pushing_fourth_toast_and_removing_oldest_never_remounts_surviving_toasts() {
        let mounts = Rc::new(RefCell::new(Vec::new()));
        let ctx_slot: Rc<RefCell<Option<ToastContext>>> = Rc::new(RefCell::new(None));

        let mut vdom = VirtualDom::new_with_props(
            ToastKeyedHarness,
            ToastKeyedHarnessProps {
                mounts: mounts.clone(),
                handle_out: ctx_slot.clone(),
            },
        );
        vdom.rebuild_in_place();

        let mut ctx = ctx_slot.borrow().expect("toast context mounted");
        let id1 = ctx.push("First", None, StatusSeverity::Success);
        let id2 = ctx.push("Second", None, StatusSeverity::Success);
        let id3 = ctx.push("Third", None, StatusSeverity::Success);
        vdom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
        assert_eq!(*mounts.borrow(), vec![id1, id2, id3]);

        // Pushing 4th toast marks 1st exiting; surviving toasts 2 & 3 must NOT remount
        let id4 = ctx.push("Fourth", None, StatusSeverity::Success);
        vdom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
        assert_eq!(*mounts.borrow(), vec![id1, id2, id3, id4]);

        // Removing exited 1st toast from front of Vec must ONLY remove node #1,
        // without moving, replacing, or remounting surviving toasts 2, 3, or 4 in the DOM
        ctx.remove_immediately(id1);
        let mut spy = DomMutationSpy::default();
        vdom.render_immediate(&mut spy);
        assert_eq!(*mounts.borrow(), vec![id1, id2, id3, id4]);
        assert_eq!(spy.removed, 1);
        assert_eq!(spy.inserted_or_moved, 0);
        assert_eq!(spy.replaced, 0);
        assert_eq!(spy.templates_loaded, 0);
    }
}
