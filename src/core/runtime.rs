//! 应用级 UI 运行时。
//!
//! 具体职责按事件上下文、覆盖层、运行时引擎和平台事件适配拆分，公共入口保持
//! 稳定，避免应用宿主依赖内部文件布局。

mod context;
mod dispatch;
mod engine;
mod overlay;
mod winit_adapter;

pub use context::{
    ApplicationAction, ClipboardCommand, CursorIcon, EventCtx, ImeCandidateArea, RuntimeOutcome,
};
pub use engine::UiRuntime;
pub use overlay::{OverlayController, OverlayId, OverlaySpec, OverlayTransition};
pub use winit_adapter::WinitEventAdapter;
