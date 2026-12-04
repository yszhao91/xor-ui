//! 只用原工作台/Runtime的双宿主合同；Before不依赖候选新增API。
use super::*;
use crate::core::{
    ClipboardCommand, DockDirection, KeyboardEvent, KeyboardEventType, UiRuntime, WindowEvent,
};

#[path = "shared_view_lifecycle/fixture.rs"]
mod fixture;
#[path = "shared_view_lifecycle/hover.rs"]
mod hover;
#[path = "shared_view_lifecycle/log.rs"]
mod log;
#[path = "shared_view_lifecycle/tool.rs"]
mod tool;

mod document_first_frame;
mod host_hover;
mod hover_lifecycle;
mod tool_lifecycle;
