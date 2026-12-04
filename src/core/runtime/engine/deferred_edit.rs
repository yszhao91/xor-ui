//! 模态关闭后的单次编辑请求，只读取原焦点陷阱，不存第二份焦点或执行器。
use super::*;
use crate::core::EditCommand;

impl UiRuntime {
    pub(super) fn take_overlay_edit(
        &self,
        ctx: &mut EventCtx,
    ) -> Option<(OverlayId, Option<ComponentId>, EditCommand)> {
        let (id, command) = ctx.overlay_edit.take()?;
        if !ctx.overlays_to_close.contains(&id)
            || !self
                .overlays
                .iter()
                .any(|overlay| overlay.id == id && overlay.modal)
        {
            return None;
        }
        self.focus
            .restoration_target(id)
            .map(|target| (id, target, command))
    }
}

#[cfg(test)]
mod tests;
