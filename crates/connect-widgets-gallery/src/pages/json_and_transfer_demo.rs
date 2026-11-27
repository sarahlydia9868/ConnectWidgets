use connect_widgets::{JsonTreeInspector, TransferItem, TransferList};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn JsonAndTransferDemoSection() -> Element {
    let json_payload = r#"{
  "studio": "ConnectWidgets",
  "version": "0.32.0",
  "liquidGlass": {
    "blurPx": 30,
    "autoSystemAccent": true,
    "targets": ["Windows", "Android", "WebAssembly", "iOS"]
  }
}"#
    .to_string();

    let mut available = use_signal(|| {
        vec![
            TransferItem::new("linux-arm", "Linux ARM64 Bundle"),
            TransferItem::new("macos-dmg", "macOS Universal .dmg"),
            TransferItem::new("ios-ipa", "iOS Simulator Archive"),
        ]
    });
    let mut assigned = use_signal(|| {
        vec![
            TransferItem::new("win-exe", "Windows WinRT Desktop"),
            TransferItem::new("and-apk", "Android Material You .apk"),
            TransferItem::new("wasm-pkg", "WebAssembly Bundle"),
        ]
    });

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "JsonTreeInspector & TransferList (Recursive JSON Tree & Shuttle Selector)".to_string(),
            description: "Zero-dependency syntax-colored JSON state tree paired with a dual-column Available ↔ Assigned shuttle selector.".to_string(),
            code: "JsonTreeInspector { title: \"Manifest\".into(), json_source }\nTransferList { available: avail(), assigned: asg(), on_change: move |(a, b)| { avail.set(a); asg.set(b); } }".to_string(),
            div {
                class: "cw-stack-md cw-w-full",
                JsonTreeInspector {
                    title: "Live Theme & Target Manifest".to_string(),
                    json_source: json_payload,
                }
                TransferList {
                    left_title: "Available Build Targets".to_string(),
                    right_title: "Enabled CI Pipeline Targets".to_string(),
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
