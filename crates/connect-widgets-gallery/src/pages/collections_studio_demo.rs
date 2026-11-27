use connect_widgets::{
    matches_filter_criteria, BadgeSeverity, FilterCriterion, FilterFieldDef, FilterOperator,
    FilterPillBar, IconName, MasterDetailView, MasterItem, PropertyEntry, PropertyList,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[derive(Clone)]
struct ServiceRecord {
    id: &'static str,
    name: &'static str,
    platform: &'static str,
    status: &'static str,
    latency: &'static str,
    severity: BadgeSeverity,
}

#[component]
pub fn CollectionsStudioDemoSection() -> Element {
    let services = [
        ServiceRecord { id: "svc-win", name: "WinRT Accent Watcher", platform: "Windows", status: "Active", latency: "0.3 ms", severity: BadgeSeverity::Success },
        ServiceRecord { id: "svc-and", name: "Material You Bridge", platform: "Android", status: "Active", latency: "0.6 ms", severity: BadgeSeverity::Success },
        ServiceRecord { id: "svc-wasm", name: "WebGL Glass Compositor", platform: "Web", status: "Staging", latency: "1.4 ms", severity: BadgeSeverity::Caution },
        ServiceRecord { id: "svc-ios", name: "CoreAnimation Layer", platform: "iOS", status: "Active", latency: "0.5 ms", severity: BadgeSeverity::Accent },
    ];

    let mut criteria = use_signal(|| {
        vec![FilterCriterion::new(
            "f1",
            "status",
            "Status",
            FilterOperator::Equals,
            "Active",
        )]
    });
    let mut selected_id = use_signal(|| Some("svc-win".to_string()));

    let active_criteria = criteria();
    let filtered_records: Vec<&ServiceRecord> = services
        .iter()
        .filter(|rec| {
            matches_filter_criteria(&active_criteria, |fid| match fid {
                "platform" => rec.platform.to_string(),
                "status" => rec.status.to_string(),
                _ => rec.name.to_string(),
            })
        })
        .collect();

    let master_items: Vec<MasterItem> = filtered_records
        .iter()
        .map(|rec| {
            MasterItem::new(rec.id, rec.name)
                .with_subtitle(format!("{} · {}", rec.platform, rec.latency))
                .with_badge(rec.status, rec.severity)
                .with_icon(IconName::Layers)
        })
        .collect();

    let detail = selected_id()
        .and_then(|sid| filtered_records.iter().find(|r| r.id == sid).copied())
        .or_else(|| filtered_records.first().copied());

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "FilterPillBar & MasterDetailView (Structured Query Pills + Split Inspector)".to_string(),
            description: "Build multi-clause query pills via the anchored + Add Filter popover and inspect matching records inside a keyboard-navigable MasterDetailView.".to_string(),
            code: "FilterPillBar { fields, criteria: criteria(), on_change: move |next| criteria.set(next) }\nMasterDetailView { items: master_items, selected_id: selected_id(), on_select: move |id| selected_id.set(Some(id)), DetailPane {} }".to_string(),
            div {
                class: "cw-stack-md cw-w-full",
                FilterPillBar {
                    fields: vec![
                        FilterFieldDef::new("status", "Status").with_suggestions(vec!["Active", "Staging"]),
                        FilterFieldDef::new("platform", "Platform").with_suggestions(vec!["Windows", "Android", "Web", "iOS"]),
                        FilterFieldDef::new("name", "Service Name"),
                    ],
                    criteria: criteria(),
                    on_change: move |next| criteria.set(next),
                }

                MasterDetailView {
                    items: master_items,
                    selected_id: selected_id(),
                    on_select: move |id| selected_id.set(Some(id)),
                    if let Some(rec) = detail {
                        PropertyList {
                            title: Some(rec.name.to_string()),
                            entries: vec![
                                PropertyEntry::new("id", "Service ID", rec.id).mono().copyable(),
                                PropertyEntry::new("plat", "Target Platform", rec.platform),
                                PropertyEntry::new("lat", "Frame Budget", rec.latency).mono(),
                                PropertyEntry::new("st", "Health Channel", rec.status).with_badge(rec.severity),
                            ],
                        }
                    } else {
                        div {
                            class: "cw-text-xs cw-text-muted",
                            "Clear or adjust filters to inspect service records."
                        }
                    }
                }
            }
        }
    }
}
