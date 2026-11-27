use connect_widgets::IkChainPreview;
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn IkRigDemoSection() -> Element {
    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "IkChainPreview (Analytical 2D Two-Bone Inverse Kinematics Solver)".to_string(),
            description: "Drag anywhere on the stage to move the IK effector target, inspect real-time Law-of-Cosines shoulder/elbow angles (θ₁, θ₂), or toggle pole bend direction.".to_string(),
            code: "IkChainPreview {\n    bone_lengths: (118.0, 96.0),\n    default_target: (330.0, 126.0),\n}".to_string(),
            IkChainPreview {
                bone_lengths: (118.0, 96.0),
                default_target: (330.0, 126.0),
            }
        }
    }
}
