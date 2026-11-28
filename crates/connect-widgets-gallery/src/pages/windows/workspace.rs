use connect_widgets::{DockPanelTab, DockZone, DockableWorkspace, IconName};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn DockableWorkspaceSection() -> Element {
    let mut tabs = use_signal(|| {
        vec![
            DockPanelTab::new("scene-tree", "Hierarchy", DockZone::Left, "Scene node tree.")
                .with_icon(IconName::FolderTree),
            DockPanelTab::new("assets", "Assets", DockZone::Left, "Project assets.")
                .with_icon(IconName::Layers),
            DockPanelTab::new("viewport", "Stage", DockZone::Center, "Drag tabs to dock or pop out.")
                .with_icon(IconName::Sparkles),
            DockPanelTab::new("inspector", "Inspector", DockZone::Right, "Selection properties.")
                .with_icon(IconName::Sliders),
            DockPanelTab::new("console", "Output", DockZone::Bottom, "Build diagnostics.")
                .with_icon(IconName::Terminal),
        ]
    });

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "DockableWorkspace".to_string(),
            code: "DockableWorkspace {\n    tabs: tabs(),\n    on_change: Some(EventHandler::new(move |next| tabs.set(next))),\n}".to_string(),
            DockableWorkspace {
                tabs: tabs(),
                on_change: Some(EventHandler::new(move |next| tabs.set(next))),
            }
        }
    }
}
