use std::rc::Rc;

use dioxus::prelude::*;

use super::date_utils::{
    build_month_grid, parse_iso_parts, step_month, DateTimeParts, HOURS_12, MONTH_NAMES_LONG,
    MONTH_NAMES_SHORT, WEEKDAY_SHORT,
};
use crate::icons::{Icon, IconName};

#[component]
pub fn CalendarView(
    value_iso: String,
    on_change_iso: EventHandler<String>,
    #[props(default = "Done".to_string())] done_label: String,
    #[props(default)] on_done: Option<EventHandler<()>>,
) -> Element {
    let parts = parse_iso_parts(&value_iso);
    let mut view_year = use_signal(|| parts.year);
    let mut view_month = use_signal(|| parts.month);
    let mut show_months = use_signal(|| false);

    let y = view_year();
    let m = view_month().clamp(1, 12);
    let cells = build_month_grid(y, m);
    let month_title = format!("{} {}", MONTH_NAMES_LONG[(m - 1) as usize], y);

    rsx! {
        div {
            class: "cw-flyout",
            style: "display:inline-block;border-radius:22px;padding:14px;user-select:none;width:266px;",
            div {
                class: "cw-row-between",
                style: "margin-bottom: 10px;",
                button {
                    r#type: "button",
                    class: "cw-btn-subtle cw-row cw-text-sm cw-text-fg",
                    style: "padding:4px 8px;border-radius:10px;font-weight:700;cursor:pointer;gap:4px;",
                    onclick: move |_| show_months.set(!show_months()),
                    span { "{month_title}" }
                    Icon {
                        name: if show_months() { IconName::ChevronUp } else { IconName::ChevronDown },
                        size: 14,
                        class: "cw-text-muted".to_string(),
                    }
                }
                div {
                    class: "cw-row",
                    style: "gap: 4px;",
                    if show_months() {
                        button {
                            r#type: "button",
                            aria_label: "Previous year",
                            class: "cw-btn-subtle",
                            style: "width:28px;height:28px;border-radius:10px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                            onclick: move |_| view_year.set(y - 1),
                            Icon { name: IconName::ChevronLeft, size: 14 }
                        }
                        button {
                            r#type: "button",
                            aria_label: "Next year",
                            class: "cw-btn-subtle",
                            style: "width:28px;height:28px;border-radius:10px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                            onclick: move |_| view_year.set(y + 1),
                            Icon { name: IconName::ChevronRight, size: 14 }
                        }
                    } else {
                        button {
                            r#type: "button",
                            aria_label: "Previous month",
                            class: "cw-btn-subtle",
                            style: "width:28px;height:28px;border-radius:10px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                            onclick: move |_| {
                                let (ny, nm) = step_month(y, m, -1);
                                view_year.set(ny);
                                view_month.set(nm);
                            },
                            Icon { name: IconName::ChevronUp, size: 14 }
                        }
                        button {
                            r#type: "button",
                            aria_label: "Next month",
                            class: "cw-btn-subtle",
                            style: "width:28px;height:28px;border-radius:10px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                            onclick: move |_| {
                                let (ny, nm) = step_month(y, m, 1);
                                view_year.set(ny);
                                view_month.set(nm);
                            },
                            Icon { name: IconName::ChevronDown, size: 14 }
                        }
                    }
                }
            }

            if show_months() {
                div {
                    style: "display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:6px;padding:8px 0;",
                    for (idx, short_lbl) in MONTH_NAMES_SHORT.iter().enumerate() {
                        {
                            let m_num = (idx + 1) as u32;
                            let active = m_num == m;
                            rsx! {
                                button {
                                    key: "{m_num}",
                                    r#type: "button",
                                    class: if active { "cw-btn-accent cw-text-xs" } else { "cw-btn-subtle cw-text-xs cw-text-muted" },
                                    style: "padding:10px 0;border-radius:12px;font-weight:600;cursor:pointer;",
                                    onclick: move |_| {
                                        view_month.set(m_num);
                                        show_months.set(false);
                                    },
                                    "{short_lbl}"
                                }
                            }
                        }
                    }
                }
            } else {
                div {
                    style: "display:grid;grid-template-columns:repeat(7,minmax(0,1fr));text-align:center;margin-bottom:4px;",
                    for wd in WEEKDAY_SHORT.iter() {
                        span {
                            key: "{wd}",
                            class: "cw-text-xs cw-text-subtle",
                            style: "padding:4px 0;font-weight:600;",
                            "{wd}"
                        }
                    }
                }
                div {
                    class: "cw-tabular",
                    style: "display:grid;grid-template-columns:repeat(7,minmax(0,1fr));gap:2px;text-align:center;",
                    for cell in cells.iter() {
                        {
                            let c = *cell;
                            let selected = c.year == parts.year && c.month == parts.month && c.day == parts.day;
                            let cell_cls = if selected {
                                "cw-btn-accent cw-text-xs"
                            } else if !c.in_current_month {
                                "cw-btn-subtle cw-text-xs cw-text-subtle"
                            } else {
                                "cw-btn-subtle cw-text-xs cw-text-fg"
                            };
                            rsx! {
                                button {
                                    key: "{c.year}-{c.month}-{c.day}",
                                    r#type: "button",
                                    class: "{cell_cls}",
                                    style: "width:32px;height:32px;margin:0 auto;border-radius:12px;display:flex;align-items:center;justify-content:center;cursor:pointer;font-weight:600;",
                                    onclick: move |_| {
                                        let next = DateTimeParts {
                                            year: c.year,
                                            month: c.month,
                                            day: c.day,
                                            hour24: parts.hour24,
                                            minute: parts.minute,
                                        };
                                        view_year.set(c.year);
                                        view_month.set(c.month);
                                        on_change_iso.call(next.to_iso_string());
                                    },
                                    "{c.day}"
                                }
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-row-between",
                style: "margin-top:10px;padding-top:10px;border-top:1px solid var(--cw-border);",
                button {
                    r#type: "button",
                    class: "cw-btn-subtle cw-text-xs cw-text-accent",
                    style: "padding:4px 10px;border-radius:10px;font-weight:600;cursor:pointer;",
                    onclick: move |_| {
                        let def = DateTimeParts::default();
                        view_year.set(def.year);
                        view_month.set(def.month);
                        on_change_iso.call(def.to_iso_string());
                    },
                    "Today"
                }
                button {
                    r#type: "button",
                    class: "cw-text-xs cw-text-fg",
                    style: "padding:4px 12px;border-radius:10px;font-weight:600;cursor:pointer;\
                            background:rgba(var(--cw-accent-rgb),0.22);border:1px solid rgba(var(--cw-accent-border-rgb),0.45);",
                    onclick: move |_| {
                        if let Some(done) = &on_done {
                            done.call(());
                        }
                    },
                    "{done_label}"
                }
            }
        }
    }
}

#[component]
pub fn TimeScrollColumns(
    parts: DateTimeParts,
    on_change_parts: EventHandler<DateTimeParts>,
) -> Element {
    let curr_h12 = parts.hour12();
    let curr_min = parts.minute;
    let curr_period = parts.period();

    rsx! {
        div {
            style: "display:flex;gap:6px;height:252px;justify-content:center;",
            div {
                class: "cw-no-scrollbar",
                style: "width:48px;overflow-y:auto;display:flex;flex-direction:column;gap:4px;padding:2px 0;",
                for h in HOURS_12.iter() {
                    {
                        let hour_val = *h;
                        let active = hour_val == curr_h12;
                        rsx! {
                            button {
                                key: "h-{hour_val}",
                                r#type: "button",
                                aria_label: format!("Hour {:02}", hour_val),
                                class: if active { "cw-btn-accent cw-tabular cw-text-xs" } else { "cw-btn-subtle cw-tabular cw-text-xs cw-text-muted" },
                                style: "width:100%;padding:6px 0;border-radius:10px;font-weight:600;cursor:pointer;flex-shrink:0;",
                                onclick: move |_| on_change_parts.call(parts.with_12h(hour_val, curr_min, curr_period)),
                                "{hour_val:02}"
                            }
                        }
                    }
                }
            }
            div {
                class: "cw-no-scrollbar",
                style: "width:48px;overflow-y:auto;display:flex;flex-direction:column;gap:4px;padding:2px 0;",
                for m in (0..60u32).step_by(5) {
                    {
                        let min_val = m;
                        let active = min_val == curr_min;
                        rsx! {
                            button {
                                key: "m-{min_val}",
                                r#type: "button",
                                aria_label: format!("Minute {:02}", min_val),
                                class: if active { "cw-btn-accent cw-tabular cw-text-xs" } else { "cw-btn-subtle cw-tabular cw-text-xs cw-text-muted" },
                                style: "width:100%;padding:6px 0;border-radius:10px;font-weight:600;cursor:pointer;flex-shrink:0;",
                                onclick: move |_| on_change_parts.call(parts.with_12h(curr_h12, min_val, curr_period)),
                                "{min_val:02}"
                            }
                        }
                    }
                }
            }
            div {
                style: "width:48px;display:flex;flex-direction:column;gap:4px;padding:2px 0;",
                for p in ["AM", "PM"] {
                    {
                        let active = p == curr_period;
                        rsx! {
                            button {
                                key: "{p}",
                                r#type: "button",
                                class: if active { "cw-btn-accent cw-text-xs" } else { "cw-btn-subtle cw-text-xs cw-text-muted" },
                                style: "width:100%;padding:6px 0;border-radius:10px;font-weight:600;cursor:pointer;",
                                onclick: move |_| on_change_parts.call(parts.with_12h(curr_h12, curr_min, p)),
                                "{p}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn DatePicker(
    #[props(default)] label: Option<String>,
    value_iso: String,
    on_change_iso: EventHandler<String>,
    #[props(default = false)] disabled: bool,
) -> Element {
    let mut open = use_signal(|| false);
    let mut flip_up = use_signal(|| false);
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let parts = parse_iso_parts(&value_iso);
    let is_open = open();
    let flip_attr = if flip_up() { "top" } else { "bottom" };

    rsx! {
        div {
            class: if is_open { "cw-stack-xs cw-anchor-block cw-flyout-open" } else { "cw-stack-xs cw-anchor-block" },
            onmounted: move |evt| anchor_data.set(Some(evt.data())),
            if let Some(lbl) = &label {
                label { class: "cw-field-label", "{lbl}" }
            }
            button {
                r#type: "button",
                disabled: disabled,
                aria_expanded: "{is_open}",
                "data-open": "{is_open}",
                class: "cw-input-surface cw-input-wrap",
                style: "justify-content:space-between;cursor:pointer;",
                onclick: move |_| {
                    if !disabled {
                        let next = !open();
                        open.set(next);
                        if next {
                            spawn(async move {
                                if let Some(el) = anchor_data() {
                                    if let Ok(rect) = el.get_client_rect().await {
                                        flip_up.set(rect.origin.y > 400.0);
                                    }
                                }
                            });
                        }
                    }
                },
                span { class: "cw-tabular cw-text-fg", style: "font-weight:500;", "{parts.format_date_short()}" }
                Icon { name: IconName::Calendar, size: 15, class: "cw-text-muted".to_string() }
            }

            if is_open {
                div { class: "cw-backdrop-dismiss", onclick: move |_| open.set(false) }
                div {
                    "data-flip": "{flip_attr}",
                    class: "cw-anim-flyout cw-dropdown-panel",
                    style: "padding:0;min-width:auto;max-height:none;overflow:visible;",
                    CalendarView {
                        value_iso: value_iso,
                        on_change_iso: move |iso| {
                            on_change_iso.call(iso);
                            open.set(false);
                        },
                        on_done: move |_| open.set(false),
                    }
                }
            }
        }
    }
}

#[component]
pub fn TimePicker(
    #[props(default)] label: Option<String>,
    value_iso: String,
    on_change_iso: EventHandler<String>,
    #[props(default = false)] disabled: bool,
) -> Element {
    let mut open = use_signal(|| false);
    let mut flip_up = use_signal(|| false);
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let parts = parse_iso_parts(&value_iso);
    let is_open = open();
    let flip_attr = if flip_up() { "top" } else { "bottom" };

    rsx! {
        div {
            class: if is_open { "cw-stack-xs cw-anchor-block cw-flyout-open" } else { "cw-stack-xs cw-anchor-block" },
            onmounted: move |evt| anchor_data.set(Some(evt.data())),
            if let Some(lbl) = &label {
                label { class: "cw-field-label", "{lbl}" }
            }
            button {
                r#type: "button",
                disabled: disabled,
                aria_expanded: "{is_open}",
                "data-open": "{is_open}",
                class: "cw-input-surface cw-input-wrap",
                style: "justify-content:space-between;cursor:pointer;",
                onclick: move |_| {
                    if !disabled {
                        let next = !open();
                        open.set(next);
                        if next {
                            spawn(async move {
                                if let Some(el) = anchor_data() {
                                    if let Ok(rect) = el.get_client_rect().await {
                                        flip_up.set(rect.origin.y > 420.0);
                                    }
                                }
                            });
                        }
                    }
                },
                span { class: "cw-tabular cw-text-fg", style: "font-weight:500;", "{parts.format_time_12h()}" }
                Icon { name: IconName::Clock, size: 15, class: "cw-text-muted".to_string() }
            }

            if is_open {
                div { class: "cw-backdrop-dismiss", onclick: move |_| open.set(false) }
                div {
                    "data-flip": "{flip_attr}",
                    class: "cw-flyout cw-anim-flyout cw-dropdown-panel",
                    style: "min-width:auto;max-height:none;padding:12px;border-radius:22px;",
                    TimeScrollColumns {
                        parts: parts,
                        on_change_parts: move |next: DateTimeParts| on_change_iso.call(next.to_iso_string()),
                    }
                }
            }
        }
    }
}

#[component]
pub fn FloatingDateTimePicker(
    value_iso: String,
    on_change_iso: EventHandler<String>,
    #[props(default = "Select date and time".to_string())] aria_label: String,
) -> Element {
    let mut open = use_signal(|| false);
    let mut flip_up = use_signal(|| false);
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let parts = parse_iso_parts(&value_iso);
    let is_open = open();
    let flip_attr = if flip_up() { "top" } else { "bottom" };

    rsx! {
        div {
            class: if is_open { "cw-anchor-block cw-flyout-open" } else { "cw-anchor-block" },
            onmounted: move |evt| anchor_data.set(Some(evt.data())),
            button {
                r#type: "button",
                aria_label: "{aria_label}",
                aria_expanded: "{is_open}",
                "data-open": "{is_open}",
                class: "cw-input-surface cw-input-wrap",
                style: "justify-content:space-between;cursor:pointer;",
                onclick: move |_| {
                    let next = !open();
                    open.set(next);
                    if next {
                        spawn(async move {
                            if let Some(el) = anchor_data() {
                                if let Ok(rect) = el.get_client_rect().await {
                                    flip_up.set(rect.origin.y > 380.0);
                                }
                            }
                        });
                    }
                },
                span { class: "cw-tabular cw-truncate cw-text-fg", style: "font-weight:500;", "{parts.format_combined()}" }
                Icon { name: IconName::Calendar, size: 15, class: "cw-text-muted".to_string() }
            }

            if is_open {
                div { class: "cw-backdrop-dismiss", onclick: move |_| open.set(false) }
                div {
                    role: "dialog",
                    "data-flip": "{flip_attr}",
                    class: "cw-flyout cw-anim-pop cw-dropdown-panel",
                    style: "min-width:auto;max-height:none;padding:12px;border-radius:22px;flex-direction:row;gap:12px;",
                    CalendarView {
                        value_iso: value_iso.clone(),
                        on_change_iso: move |iso| on_change_iso.call(iso),
                        on_done: move |_| open.set(false),
                    }
                    div { style: "width:1px;align-self:stretch;background:var(--cw-border);" }
                    TimeScrollColumns {
                        parts: parts,
                        on_change_parts: move |next: DateTimeParts| on_change_iso.call(next.to_iso_string()),
                    }
                }
            }
        }
    }
}
