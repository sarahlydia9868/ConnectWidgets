use connect_widgets::{
    Button, ButtonVariant, CommandPalette, CommandPaletteItem, ContentDialog, ContextMenuArea,
    FlyoutMenuItem, Icon, IconName, MenuFlyout, PieSliceItem, Popover, RadialPieMenu,
    RadialPieMenuArea, SectionHeader, ShortcutBinding, ShortcutGroup, ShortcutSheetModal,
    TeachingTip, Tooltip, TourSpotlightCard, TourStep,
};
use dioxus::prelude::*;

use crate::sample_card::{ControlSampleCard, SampleGrid};

#[component]
pub fn OverlaysPage() -> Element {
    let mut dialog_open = use_signal(|| false);
    let mut palette_open = use_signal(|| false);
    let mut shortcuts_open = use_signal(|| false);
    let mut tip_open = use_signal(|| true);
    let mut menu_result = use_signal(|| "None".to_string());
    let mut ctx_result = use_signal(|| "Right-click area below".to_string());
    let mut radial_center: Signal<Option<(f64, f64)>> = use_signal(|| None);
    let mut radial_result = use_signal(|| "Right-click area below".to_string());
    let mut tour_open = use_signal(|| true);
    let mut tour_step = use_signal(|| 0_usize);

    let pie_slices = vec![
        PieSliceItem::new("Duplicate", "Duplicate")
            .with_icon(IconName::Copy)
            .with_shortcut("Ctrl+D"),
        PieSliceItem::new("Keyframe", "Keyframe")
            .with_icon(IconName::Diamond)
            .with_shortcut("K"),
        PieSliceItem::new("Split", "Split")
            .with_icon(IconName::Scissors)
            .with_shortcut("Ctrl+K"),
        PieSliceItem::new("Inspect", "Inspect")
            .with_icon(IconName::Sliders)
            .with_shortcut("I"),
        PieSliceItem::new("Lock", "Lock")
            .with_icon(IconName::Lock)
            .with_shortcut("L"),
        PieSliceItem::new("Delete", "Delete")
            .with_icon(IconName::Trash)
            .with_shortcut("Del")
            .danger(),
    ];

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader { title: "Overlays & Menus".to_string() }

            SampleGrid {
                ControlSampleCard {
                    title: "ContentDialog, ModalDialog & ShortcutSheetModal".to_string(),
                    code: "ContentDialog {\n    is_open: open(),\n    on_close: move |_| open.set(false),\n    title: \"Publish Release?\",\n    primary_button_text: Some(\"Publish\".into()),\n    \"Checks passed.\"\n}".to_string(),
                    Button {
                        variant: ButtonVariant::Accent,
                        onclick: move |_| dialog_open.set(true),
                        "Open ContentDialog"
                    }
                    Button {
                        variant: ButtonVariant::Standard,
                        left_icon: Some(IconName::Terminal),
                        onclick: move |_| shortcuts_open.set(true),
                        "Open ShortcutSheetModal"
                    }
                }

                ControlSampleCard {
                    title: "CommandPalette & ContextMenuArea".to_string(),
                    code: "CommandPalette { is_open: open(), on_close: move |_| open.set(false), items, on_select: move |id| {} }\nContextMenuArea { items: ctx_items, on_select: move |id| {}, Target {} }".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        div {
                            class: "cw-row-wrap",
                            Button {
                                variant: ButtonVariant::Accent,
                                left_icon: Some(IconName::Search),
                                onclick: move |_| palette_open.set(true),
                                "Open CommandPalette"
                            }
                            span { class: "cw-mono cw-text-xs cw-text-muted", "{ctx_result}" }
                        }
                        ContextMenuArea {
                            items: vec![
                                FlyoutMenuItem::new("Inspect", "Inspect")
                                    .with_icon(IconName::Code)
                                    .with_shortcut("Ctrl+Shift+I"),
                                FlyoutMenuItem::new("Copy", "Copy")
                                    .with_icon(IconName::Copy)
                                    .with_shortcut("Ctrl+C"),
                                FlyoutMenuItem::new("Reset", "Reset")
                                    .with_icon(IconName::Trash)
                                    .danger_with_divider(),
                            ],
                            on_select: move |action| ctx_result.set(action),
                            div {
                                class: "cw-card cw-row",
                                style: "border-radius:16px;padding:18px 20px;border-style:dashed;justify-content:center;gap:8px;user-select:none;",
                                Icon { name: IconName::MousePointer, size: 15, class: "cw-text-accent".to_string() }
                                span { class: "cw-text-xs cw-text-muted", "Right-click target" }
                            }
                        }
                    }
                }

                ControlSampleCard {
                    title: "Popover, MenuFlyout, Tooltip & TeachingTip".to_string(),
                    code: "Popover { label: \"Popover\", Content {} }\nMenuFlyout { label: \"Menu\", items, on_select: move |id| {} }\nTooltip { text: \"Ctrl+S\", Button { \"Hover\" } }".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        div {
                            class: "cw-row-wrap",
                            Popover {
                                label: "Popover".to_string(),
                                div {
                                    class: "cw-stack-xs cw-text-xs",
                                    div { class: "cw-text-fg", style: "font-weight:700;", "Quick Filter" }
                                    p { class: "cw-text-muted", "Viewport-anchored container." }
                                }
                            }

                            MenuFlyout {
                                label: "MenuFlyout".to_string(),
                                items: vec![
                                    FlyoutMenuItem::new("Rename", "Rename").with_icon(IconName::Edit).with_shortcut("F2"),
                                    FlyoutMenuItem::new("Duplicate", "Duplicate").with_icon(IconName::Copy).with_shortcut("Ctrl+D"),
                                    FlyoutMenuItem::new("Delete", "Delete").with_icon(IconName::Trash).danger_with_divider(),
                                ],
                                on_select: move |id| menu_result.set(id),
                            }

                            Tooltip {
                                text: "Shortcut: Ctrl+S".to_string(),
                                Button { variant: ButtonVariant::Outline, "Hover Tooltip" }
                            }

                            if !tip_open() {
                                Button {
                                    variant: ButtonVariant::Subtle,
                                    onclick: move |_| tip_open.set(true),
                                    "Show TeachingTip"
                                }
                            }

                            span { class: "cw-mono cw-text-xs cw-text-muted", "{menu_result}" }
                        }

                        TeachingTip {
                            is_open: tip_open(),
                            on_close: move |_| tip_open.set(false),
                            icon: Some(IconName::Lightbulb),
                            title: "Smart Collision Flip".to_string(),
                            subtitle: "Menus flip upward automatically near viewport edges.".to_string(),
                            action_label: Some("Got it".to_string()),
                            on_action: Some(EventHandler::new(move |_| menu_result.set("Dismissed".into()))),
                        }
                    }
                }

                ControlSampleCard {
                    title: "RadialPieMenu & RadialPieMenuArea".to_string(),
                    code: "RadialPieMenuArea {\n    slices: pie_slices,\n    on_select: move |id| {},\n    Target {}\n}".to_string(),
                    div {
                        class: "cw-stack-sm cw-w-full",
                        div {
                            class: "cw-row-wrap",
                            Button {
                                variant: ButtonVariant::Accent,
                                left_icon: Some(IconName::Compass),
                                onclick: move |evt: MouseEvent| {
                                    let c = evt.data().client_coordinates();
                                    radial_center.set(Some((c.x, c.y)));
                                },
                                "Open RadialPieMenu"
                            }
                            span { class: "cw-mono cw-text-xs cw-text-muted", "{radial_result}" }
                        }
                        RadialPieMenuArea {
                            slices: pie_slices.clone(),
                            on_select: move |id| radial_result.set(id),
                            div {
                                class: "cw-card cw-row",
                                style: "border-radius:16px;padding:18px 20px;border-style:dashed;justify-content:center;gap:8px;user-select:none;",
                                Icon { name: IconName::Compass, size: 15, class: "cw-text-accent".to_string() }
                                span { class: "cw-text-xs cw-text-muted", "Right-click target" }
                            }
                        }
                        RadialPieMenu {
                            is_open: radial_center().is_some(),
                            center: radial_center().unwrap_or((180.0, 280.0)),
                            slices: pie_slices,
                            on_select: move |id| radial_result.set(id),
                            on_close: move |_| radial_center.set(None),
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "TourSpotlightCard".to_string(),
                    code: "TourSpotlightCard {\n    is_open: tour_open(),\n    steps,\n    active_step: tour_step(),\n}".to_string(),
                    div {
                        class: "cw-stack-sm cw-w-full",
                        if !tour_open() {
                            Button {
                                variant: ButtonVariant::Accent,
                                left_icon: Some(IconName::Sparkles),
                                onclick: move |_| {
                                    tour_step.set(0);
                                    tour_open.set(true);
                                },
                                "Restart Tour"
                            }
                        }
                        TourSpotlightCard {
                            is_open: tour_open(),
                            active_step: tour_step(),
                            on_step_change: Some(EventHandler::new(move |i| tour_step.set(i))),
                            on_finish: Some(EventHandler::new(move |_| tour_open.set(false))),
                            steps: vec![
                                TourStep::new("s1", "Appearance Settings", "Adjust surface opacity, blur, and density from the top bar.")
                                    .with_icon(IconName::Sliders)
                                    .with_badge("1 / 3"),
                                TourStep::new("s2", "System Accent", "Sync Windows and Android accent palettes automatically.")
                                    .with_icon(IconName::Palette)
                                    .with_badge("2 / 3"),
                                TourStep::new("s3", "Quick Search", "Press Ctrl+K anywhere to jump directly to any component.")
                                    .with_icon(IconName::Search)
                                    .with_badge("3 / 3"),
                            ],
                        }
                    }
                }
            }

            CommandPalette {
                is_open: palette_open(),
                on_close: move |_| palette_open.set(false),
                items: vec![
                    CommandPaletteItem::new("Build Release", "Build Release")
                        .with_group("Workspace")
                        .with_icon(IconName::Rocket)
                        .with_shortcut("Ctrl+B"),
                    CommandPaletteItem::new("Run Tests", "Run Workspace Tests")
                        .with_group("Workspace")
                        .with_icon(IconName::Terminal)
                        .with_shortcut("Ctrl+T"),
                ],
                on_select: move |id| ctx_result.set(id),
            }

            ShortcutSheetModal {
                is_open: shortcuts_open(),
                on_close: move |_| shortcuts_open.set(false),
                groups: vec![ShortcutGroup::new(
                    "Workspace",
                    vec![
                        ShortcutBinding::new(vec!["Ctrl", "K"], "Command Palette"),
                        ShortcutBinding::new(vec!["Esc"], "Close Dialog"),
                    ],
                )],
            }

            ContentDialog {
                is_open: dialog_open(),
                on_close: move |_| dialog_open.set(false),
                on_dismiss: Some(EventHandler::new(move |_| dialog_open.set(false))),
                icon: Some(IconName::Rocket),
                title: "Publish Release?".to_string(),
                primary_button_text: Some("Publish".to_string()),
                secondary_button_text: Some("Save Draft".to_string()),
                on_primary_click: Some(EventHandler::new(move |_| dialog_open.set(false))),
                on_secondary_click: Some(EventHandler::new(move |_| dialog_open.set(false))),
                "All workspace verification checks passed."
            }
        }
    }
}
