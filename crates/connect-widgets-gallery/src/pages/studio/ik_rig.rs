use connect_widgets::IkChainPreview;
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn IkRigDemoSection() -> Element {
    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "IkChainPreview".to_string(),
            code: "IkChainPreview {\n    bone_lengths: (118.0, 96.0),\n    default_target: (330.0, 126.0),\n}".to_string(),
            IkChainPreview {
                bone_lengths: (118.0, 96.0),
                default_target: (330.0, 126.0),
            }
        }
    }
}
