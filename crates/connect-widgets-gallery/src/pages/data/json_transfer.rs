use connect_widgets::{JsonTreeInspector, TransferItem, TransferList};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn JsonAndTransferSection() -> Element {
    let json_payload = r#"{
  "library": "ConnectWidgets",
  "version": "0.49.0",
  "surface": {
    "blurPx": 30,
    "autoSystemAccent": true,
    "targets": ["Windows", "Android", "WebAssembly", "iOS"]
  }
}"#
    .to_string();

    let mut available = use_signal(|| {
        vec![
            TransferItem::new("linux-arm", "Linux ARM64"),
            TransferItem::new("macos-dmg", "macOS Universal"),
            TransferItem::new("ios-ipa", "iOS Simulator"),
        ]
    });
    let mut assigned = use_signal(|| {
        vec![
            TransferItem::new("win-exe", "Windows Desktop"),
            TransferItem::new("and-apk", "Android"),
            TransferItem::new("wasm-pkg", "WebAssembly"),
        ]
    });

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "JsonTreeInspector & TransferList".to_string(),
            code: "JsonTreeInspector { title: \"Manifest\".into(), json_source }\nTransferList { available: avail(), assigned: asg(), on_change: move |(a, b)| { avail.set(a); asg.set(b); } }".to_string(),
            div {
                class: "cw-stack-md cw-w-full",
                JsonTreeInspector {
                    title: "Target Manifest".to_string(),
                    json_source: json_payload,
                }
                TransferList {
                    left_title: "Available Targets".to_string(),
                    right_title: "Enabled Targets".to_string(),
                    available: available(),
                    assigned: assigned(),
                    on_change: move |(av, asg)| {
                        available.set(av);
                        assigned.set(asg);
                    },
                }
            }
        }
    }
}
