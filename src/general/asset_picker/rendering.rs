//! 真实资源卡片、类型限定、路径信息及预览，不伪造模型/材质图像。
use super::*;
use crate::core::{TextAlign, TextBaseline};

fn text(ctx: &mut UIRenderContext, value: &str, rect: Rect, size: f32, color: [f32; 4]) {
    ctx.push_clip(rect);
    let value = crate::core::text_fit::fit_text(ctx, value, rect.width, size);
    ctx.draw_text(
        &value,
        Point::new(rect.x, rect.y + rect.height / 2.0),
        TextAlign::Left,
        TextBaseline::Middle,
        color,
        size,
    );
    ctx.pop_clip();
}

impl AssetPicker {
    pub(super) fn render_picker(&mut self, ctx: &mut UIRenderContext) {
        let colors = ctx.theme.colors.clone();
        let dialog = self.dialog_rect();
        ctx.fill_rounded_rect(
            self.local_bounds(),
            self.size.0,
            self.size.1,
            0.0,
            [0.02, 0.03, 0.05, 0.42],
        );
        ctx.fill_rounded_rect(
            dialog,
            dialog.width,
            dialog.height,
            10.0,
            colors.bg_container,
        );
        ctx.stroke_rounded_rect(dialog, 10.0, 1.0, colors.border_secondary, None);
        text(
            ctx,
            &self.title,
            Rect::new(dialog.x + 20.0, dialog.y + 15.0, dialog.width - 160.0, 24.0),
            17.0,
            colors.text_primary,
        );
        Component::render(&mut self.import, ctx);
        let count = t("asset.picker.count")
            .replace("{type}", &self.kind.display_name())
            .replace("{count}", &self.visible.len().to_string());
        text(
            ctx,
            &count,
            Rect::new(dialog.x + 20.0, dialog.y + 40.0, dialog.width - 40.0, 18.0),
            11.0,
            colors.text_secondary,
        );
        Component::render(&mut self.search, ctx);
        let grid = self.grid_rect();
        ctx.push_clip(grid);
        for (index, rect) in self.tile_rects() {
            let entry = &self.entries[index];
            let mut card = AssetItemView::new(entry.item.clone())
                .size(rect.width, rect.height)
                .position(rect.x, rect.y)
                .selected(self.selected.as_deref() == Some(&entry.item.id));
            Component::render(&mut card, ctx);
        }
        if self.visible.is_empty() {
            text(
                ctx,
                &t("asset.picker.empty"),
                Rect::new(
                    grid.x + 8.0,
                    grid.y + grid.height / 2.0,
                    grid.width - 24.0,
                    28.0,
                ),
                13.0,
                colors.text_secondary,
            );
        }
        if let Some(metrics) = self.scrollbar() {
            ctx.fill_rounded_rect(
                metrics.track,
                metrics.track.width,
                metrics.track.height,
                0.0,
                colors.bg_base,
            );
            let thumb = Rect::new(
                metrics.thumb.x + 3.0,
                metrics.thumb.y,
                6.0,
                metrics.thumb.height,
            );
            ctx.fill_rounded_rect(thumb, thumb.width, thumb.height, 3.0, colors.text_tertiary);
        }
        ctx.pop_clip();
        let path = self
            .selected_entry()
            .map(|entry| format!("{} / {}", entry.item.path, entry.item.name))
            .unwrap_or_else(|| t("asset.picker.no_selection"));
        text(
            ctx,
            &path,
            Rect::new(
                dialog.x + 20.0,
                dialog.bottom() - 72.0,
                dialog.width - 40.0,
                20.0,
            ),
            11.0,
            colors.text_secondary,
        );
        if dialog.width >= 680.0 {
            let rect = Rect::new(grid.right() + 20.0, grid.y, 208.0, grid.height);
            ctx.fill_rounded_rect(rect, rect.width, rect.height, 6.0, colors.bg_base);
            if let Some(entry) = self.selected_entry() {
                ctx.push_clip(rect);
                let extent = 184.0_f32.min((rect.height - 112.0).max(64.0));
                let mut preview =
                    crate::AssetPreviewView::new(entry.item.asset_type, entry.item.preview.clone())
                        .position(rect.x + 12.0 + (184.0 - extent) / 2.0, rect.y + 12.0)
                        .size(extent, extent)
                        .checkerboard(true);
                preview.fallback_icon_size = 48.0;
                Component::render(&mut preview, ctx);
                if entry.item.preview.is_none() {
                    let pending = entry
                        .item
                        .metadata
                        .get("status")
                        .is_some_and(|status| status == &t("asset.status.pending"));
                    text(
                        ctx,
                        &t(if pending {
                            "asset.preview.pending"
                        } else {
                            "asset.preview.unavailable"
                        }),
                        Rect::new(rect.x + 12.0, rect.y + extent - 14.0, 184.0, 24.0),
                        10.0,
                        colors.text_tertiary,
                    );
                }
                text(
                    ctx,
                    &entry.item.name,
                    Rect::new(rect.x + 12.0, rect.y + extent + 24.0, 184.0, 24.0),
                    13.0,
                    colors.text_primary,
                );
                let detail = entry.item.metadata.get("detail").map_or("", String::as_str);
                text(
                    ctx,
                    detail,
                    Rect::new(rect.x + 12.0, rect.y + extent + 52.0, 184.0, 20.0),
                    11.0,
                    colors.text_secondary,
                );
                text(
                    ctx,
                    &entry.item.path,
                    Rect::new(rect.x + 12.0, rect.y + extent + 78.0, 184.0, 20.0),
                    11.0,
                    colors.text_secondary,
                );
                if !entry.enabled {
                    text(
                        ctx,
                        &t("asset.picker.unavailable"),
                        Rect::new(rect.x + 12.0, rect.y + extent + 100.0, 184.0, 28.0),
                        11.0,
                        colors.error,
                    );
                }
                ctx.pop_clip();
            } else {
                text(
                    ctx,
                    &t("asset.picker.preview_hint"),
                    Rect::new(rect.x + 12.0, rect.y + 48.0, 184.0, 36.0),
                    12.0,
                    colors.text_tertiary,
                );
            }
        }
        self.confirm.config.disabled = !self.selected_entry().is_some_and(|entry| entry.enabled);
        Component::render(&mut self.clear, ctx);
        Component::render(&mut self.cancel, ctx);
        Component::render(&mut self.confirm, ctx);
        // 目录触发框留在模态内；Select自己的弹层使用相对层与窗口裁切。
        Component::render(&mut self.folder, ctx);
    }
}
