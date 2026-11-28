use std::rc::Rc;

use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::inputs::{Button, ButtonVariant, ComboBox, ControlSize, SelectOption};
use crate::overlays::AnchoredFlyout;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FilterOperator {
    #[default]
    Contains,
    Equals,
    NotEquals,
    StartsWith,
}

impl FilterOperator {
    pub const ALL: [Self; 4] = [
        Self::Contains,
        Self::Equals,
        Self::NotEquals,
        Self::StartsWith,
    ];

    pub const fn as_id(self) -> &'static str {
        match self {
            Self::Contains => "contains",
            Self::Equals => "equals",
            Self::NotEquals => "not-equals",
            Self::StartsWith => "starts-with",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Contains => "contains",
            Self::Equals => "is",
            Self::NotEquals => "is not",
            Self::StartsWith => "starts with",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id {
            "equals" => Self::Equals,
            "not-equals" => Self::NotEquals,
            "starts-with" => Self::StartsWith,
            _ => Self::Contains,
        }
    }

    pub fn evaluate(self, candidate: &str, needle: &str) -> bool {
        let c = candidate.to_ascii_lowercase();
        let n = needle.trim().to_ascii_lowercase();
        match self {
            Self::Contains => c.contains(&n),
            Self::Equals => c == n,
            Self::NotEquals => c != n,
            Self::StartsWith => c.starts_with(&n),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FilterFieldDef {
    pub id: String,
    pub label: String,
    pub suggestions: Vec<String>,
}

impl FilterFieldDef {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            suggestions: Vec::new(),
        }
    }

    pub fn with_suggestions(mut self, suggestions: Vec<&str>) -> Self {
        self.suggestions = suggestions.into_iter().map(ToString::to_string).collect();
        self
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FilterCriterion {
    pub id: String,
    pub field_id: String,
    pub field_label: String,
    pub operator: FilterOperator,
    pub value: String,
}

impl FilterCriterion {
    pub fn new(
        id: impl Into<String>,
        field_id: impl Into<String>,
        field_label: impl Into<String>,
        operator: FilterOperator,
        value: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            field_id: field_id.into(),
            field_label: field_label.into(),
            operator,
            value: value.into(),
        }
    }
}

/// Evaluates whether an item's field values satisfy every active `FilterCriterion`.
pub fn matches_filter_criteria(
    criteria: &[FilterCriterion],
    field_lookup: impl Fn(&str) -> String,
) -> bool {
    criteria
        .iter()
        .all(|c| c.operator.evaluate(&field_lookup(&c.field_id), &c.value))
}

#[component]
pub fn FilterPillBar(
    fields: Vec<FilterFieldDef>,
    criteria: Vec<FilterCriterion>,
    on_change: EventHandler<Vec<FilterCriterion>>,
) -> Element {
    let mut open = use_signal(|| false);
    let mut anchor: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut sel_field = use_signal(|| {
        fields
            .first()
            .map(|f| f.id.clone())
            .unwrap_or_else(|| "name".to_string())
    });
    let mut sel_op = use_signal(FilterOperator::default);
    let mut draft_val = use_signal(String::new);
    let mut seq = use_signal(|| 20_u32);

    let field_opts: Vec<SelectOption> = fields
        .iter()
        .map(|f| SelectOption::new(&f.id, &f.label))
        .collect();
    let op_opts: Vec<SelectOption> = FilterOperator::ALL
        .iter()
        .map(|o| SelectOption::new(o.as_id(), o.label()))
        .collect();
    let active_field = fields.iter().find(|f| f.id == sel_field()).cloned();
    let is_open = open();

    rsx! {
        div {
            role: "region",
            aria_label: "Structured query filters",
            class: "cw-filter-bar",
            for crit in criteria.iter() {
                {
                    let (cid, key_id) = (crit.id.clone(), crit.id.clone());
                    let snapshot = criteria.clone();
                    rsx! {
                        div {
                            key: "{key_id}",
                            class: "cw-filter-pill cw-anim-pop",
                            span { class: "cw-text-muted", "{crit.field_label}" }
                            span { class: "cw-mono cw-text-accent", style: "font-size:10.5px;", "{crit.operator.label()}" }
                            span { class: "cw-text-fg", style: "font-weight:700;", "{crit.value}" }
                            button {
                                r#type: "button",
                                aria_label: "Remove filter {crit.field_label}",
                                class: "cw-filter-pill-rm",
                                onclick: move |_| {
                                    let mut next = snapshot.clone();
                                    next.retain(|x| x.id != cid);
                                    on_change.call(next);
                                },
                                Icon { name: IconName::X, size: 11 }
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-anchor-wrap",
                onmounted: move |evt| anchor.set(Some(evt.data())),
                Button {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Standard,
                    left_icon: Some(IconName::Plus),
                    onclick: move |_| open.set(!is_open),
                    "Add Filter"
                }

                AnchoredFlyout {
                    open: is_open,
                    anchor: anchor,
                    min_width: 280.0,
                    estimated_height: 290.0,
                    role: "dialog".to_string(),
                    extra_style: "padding:12px;gap:10px;".to_string(),
                    on_close: move |_| open.set(false),
                    div {
                        class: "cw-stack-sm",
                        ComboBox {
                            label: Some("Field".to_string()),
                            options: field_opts,
                            value: sel_field(),
                            on_change: move |v| sel_field.set(v),
                        }
                        ComboBox {
                            label: Some("Condition".to_string()),
                            options: op_opts,
                            value: sel_op().as_id().to_string(),
                            on_change: move |v: String| sel_op.set(FilterOperator::from_id(&v)),
                        }
                        input {
                            r#type: "text",
                            placeholder: "Filter value...",
                            aria_label: "Filter value",
                            value: "{draft_val()}",
                            class: "cw-input-surface cw-text-xs",
                            style: "height:32px;padding:0 10px;border-radius:10px;width:100%;",
                            oninput: move |evt| draft_val.set(evt.value()),
                        }
                        if let Some(fd) = &active_field {
                            if !fd.suggestions.is_empty() {
                                div {
                                    class: "cw-row-wrap",
                                    style: "gap:5px;",
                                    for sug in fd.suggestions.iter() {
                                        {
                                            let (s_val, key_val) = (sug.clone(), sug.clone());
                                            rsx! {
                                                button {
                                                    key: "{key_val}",
                                                    r#type: "button",
                                                    class: "cw-btn-standard cw-mono",
                                                    style: "height:22px;padding:0 8px;border-radius:999px;font-size:10.5px;cursor:pointer;",
                                                    onclick: move |_| draft_val.set(s_val.clone()),
                                                    "{sug}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        div {
                            class: "cw-row-between",
                            Button {
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Subtle,
                                onclick: move |_| open.set(false),
                                "Cancel"
                            }
                            {
                                let snap_add = criteria.clone();
                                let fields_snap = fields.clone();
                                rsx! {
                                    Button {
                                        size: ControlSize::Sm,
                                        variant: ButtonVariant::Accent,
                                        onclick: move |_| {
                                            let trimmed = draft_val().trim().to_string();
                                            if !trimmed.is_empty() {
                                                let n = seq() + 1;
                                                seq.set(n);
                                                let fid = sel_field();
                                                let flbl = fields_snap
                                                    .iter()
                                                    .find(|f| f.id == fid)
                                                    .map(|f| f.label.clone())
                                                    .unwrap_or_else(|| fid.clone());
                                                let mut next = snap_add.clone();
                                                next.push(FilterCriterion::new(
                                                    format!("fc-{n}"),
                                                    fid,
                                                    flbl,
                                                    sel_op(),
                                                    trimmed,
                                                ));
                                                draft_val.set(String::new());
                                                open.set(false);
                                                on_change.call(next);
                                            }
                                        },
                                        "Apply Filter"
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if !criteria.is_empty() {
                Button {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Subtle,
                    onclick: move |_| on_change.call(Vec::new()),
                    "Clear All"
                }
            }
        }
    }
}
