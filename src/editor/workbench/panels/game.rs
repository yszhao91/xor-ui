//! 游戏Canvas只呈现外部场景，不叠加编辑器网格、选框或工具。
use super::*;
pub(super) fn render(ctx: &mut UIRenderContext, rect: Rect, canvas: &SharedSceneCanvas) {
    let mut canvas = canvas
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    super::scene::configure_scene_canvas(&mut canvas, rect);
    canvas.render(ctx);
}
