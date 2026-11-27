pub mod dock_workspace;
pub mod expander_split;
pub mod resizable_split;
pub mod surfaces;

pub use dock_workspace::{relocate_dock_tab, DockPanelTab, DockZone, DockableWorkspace};
pub use expander_split::{Accordion, AccordionItem, Expander, SplitView};
pub use resizable_split::{compute_split_ratio, ResizableSplitPane, SplitDirection};
pub use surfaces::{Divider, GlassCard, GlassPanel, SectionHeader};
