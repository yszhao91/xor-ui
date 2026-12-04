//! 弹出层生命周期与叶命令激活；分隔项和分支永不派发。
use super::*;
impl ContextMenu {
    pub(super) fn clear_transients(&mut self) {
        self.opening_release_button = None;
        self.selection_path.clear();
        self.focused_depth = 0;
        self.expanded_depth = 0;
    }
    pub(super) fn open_at_runtime(&mut self, ctx: &mut EventCtx, point: Point) {
        self.open_at(point);
        let bounds = self.overlay_bounds();
        self.overlay.reconcile(ctx, &mut self.open, bounds, false);
    }
    pub(super) fn close_popup(&mut self, ctx: &mut EventCtx) -> OverlayTransition {
        let outcome = self.overlay.close(ctx, &mut self.open);
        if outcome == OverlayTransition::Closed {
            self.clear_transients();
        }
        outcome
    }
    pub(super) fn synchronize_overlay(&mut self, ctx: &EventCtx) -> bool {
        if self.overlay.synchronize(ctx, &mut self.open) == OverlayTransition::Closed {
            self.clear_transients();
            true
        } else {
            false
        }
    }
    pub(super) fn activate_item(
        &mut self,
        ctx: &mut EventCtx,
        depth: usize,
        index: usize,
    ) -> EventPropagation {
        let command = self.selected_command(depth, index);
        self.select_item(depth, index);
        if let Some(command) = command {
            self.clicked_key = Some(command);
            self.close_popup(ctx);
        } else {
            let bounds = self.overlay_bounds();
            self.overlay.reconcile(ctx, &mut self.open, bounds, false);
        }
        EventPropagation::Stop
    }
    pub(super) fn update_hover(&mut self, point: Point) {
        if let Some((depth, index)) = self.item_at(point) {
            self.select_item(depth, index);
        }
    }
}
