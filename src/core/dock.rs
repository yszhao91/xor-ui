//! Docking system - 完整的面板停靠系统
//! 支持拖拽、合并、分割、浮动窗口

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::{ComponentId, Point, PointerPhase, Rect, RenderLayer, UIRenderContext, UiEvent};
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

/// 原生面板渲染器保持跨线程合同；浏览器GPU对象只在页面线程消费。
#[cfg(not(target_arch = "wasm32"))]
pub type DockPanelRenderer = Arc<dyn Fn(&str, Rect, &mut UIRenderContext) + Send + Sync>;
#[cfg(target_arch = "wasm32")]
pub type DockPanelRenderer = Arc<dyn Fn(&str, Rect, &mut UIRenderContext)>;

pub(crate) const DOCK_TAB_BAR_HEIGHT: f32 = 35.0;
const DOCK_CONTENT_INSET: f32 = 4.0;
const DOCK_TAB_GAP: f32 = 4.0;
const DOCK_TAB_CLOSE_SIZE: f32 = 14.0;
pub(crate) const DOCK_SPLIT_GAP: f32 = 4.0;
const DOCK_SPLIT_HANDLE_SIZE: f32 = 6.0;
const DOCK_MIN_PANE_SIZE: f32 = 96.0;
const DOCK_EDGE_DROP_MARGIN: f32 = 42.0;
const DOCK_ROOT_EDGE_TARGET: &str = "__dock_root_edge__";
const DOCK_TAB_DRAG_THRESHOLD: f32 = 6.0;

#[path = "dock/container.rs"]
mod container;
pub use container::{DockContainerIntent, DockContainerMetadata, DockEmptyBehavior, DockPanelRef};

#[path = "dock/model.rs"]
mod model;
pub use model::{
    DockDetachRequest, DockDirection, DockDragEvent, DockNode, DockZone, PanelTab, SplitDirection,
};

// ==========================================
// 停靠布局管理器
// ==========================================

#[path = "dock/state.rs"]
mod state;
pub use state::DockLayout;
use state::{
    DockTabLayout, DraggingPanel, ExternalDragPreview, HeaderPress, PendingTabDrag, ResizingSplit,
    SplitHandle,
};
#[path = "dock/behavior.rs"]
mod behavior;
#[path = "dock/component.rs"]
mod component;
#[path = "dock/construction.rs"]
mod construction;
#[path = "dock/cursor.rs"]
mod cursor;
#[cfg(test)]
#[path = "dock/cursor_tests.rs"]
mod cursor_tests;
#[path = "dock/drop_zones.rs"]
mod drop_zones;
#[path = "dock/external.rs"]
mod external;
#[path = "dock/interaction.rs"]
mod interaction;
#[path = "dock/layout.rs"]
mod layout;
mod merge_policy;
#[path = "dock/presentation_policy.rs"]
mod presentation_policy;
pub use presentation_policy::DockTabPresentation;
mod header_actions;
mod header_commands;
mod header_interaction;
#[cfg(test)]
mod header_interaction_tests;
pub use header_commands::{DockHeaderAction, DockHeaderCommand};
#[path = "dock/rendering.rs"]
mod rendering;
#[path = "dock/restoration.rs"]
mod restoration;
mod tab_reordering;
#[path = "dock/visibility.rs"]
mod visibility;

#[cfg(test)]
mod panel_header_tests;
#[cfg(test)]
#[path = "dock/tests.rs"]
mod tests;

#[cfg(test)]
mod header_tooltip_tests;

#[cfg(test)]
mod container_before;
#[cfg(test)]
mod container_contract_tests;

mod preview_container;

mod detach;

#[cfg(test)]
mod detach_before;
#[cfg(test)]
mod detach_tests;

mod tab_metadata;
pub use tab_metadata::DockTabMetadataUpdate;
#[cfg(test)]
mod tab_metadata_tests;
