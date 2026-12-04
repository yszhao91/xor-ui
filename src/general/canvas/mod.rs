//! 可组合的 2D/3D/游戏/CAD Canvas。
//!
//! Canvas 同时提供两条互补路径：
//! - `Canvas2DContext` 录制 retained-mode 二维显示列表；
//! - `CanvasRenderRequest` 把物理视口交给宿主渲染引擎。
//!
//! 两条路径共享同一组件布局、DPI、裁剪、输入和 wgpu 帧，不创建第二个
//! Surface，也不让组件持有 GPU Device/Queue。

mod component;
mod game_hud;
pub use game_hud::GameHudModel;
mod context_2d;
mod display_list;
mod paint;
mod path;
mod tessellation;
mod types;
mod viewport;
mod wheel;

pub use component::{Canvas, CanvasSelectionMarqueeMode};
pub use context_2d::{Canvas2DContext, Canvas2DStats, CanvasLineCap, CanvasLineJoin};
pub use paint::{CanvasColorStop, CanvasGradient, CanvasPaint};
pub use path::{CanvasFillRule, CanvasPath, CanvasPathQueryError, CanvasSubpath};
pub use types::{
    CanvasConfig, CanvasDrawFn, CanvasEventFn, CanvasInteractionEvent, CanvasInteractionFn,
    CanvasPointerEvent, CanvasPointerPhase, CanvasRenderProfile, CanvasRenderRequest,
    CanvasViewport, CanvasViewportFn,
};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod leave_tests;
