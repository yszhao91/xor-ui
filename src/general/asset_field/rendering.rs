//! 共用资源字段外观、类型徽标、原生缩略图及按钮；布局和命中共享几何。
use super::*;
use crate::{TextAlign, TextBaseline};
impl AssetField {
    pub(super) fn render_field(&self, ctx: &mut UIRenderContext) {
        let c = ctx.theme.colors.clone();
        let r = self.local_bounds();
        ctx.push_clip(r);
        ctx.fill_rounded_rect(r, r.width, r.height, 4.0, c.bg_container);
        ctx.stroke_rounded_rect(r, 4.0, 1.0, c.border, None);
        let right = r.width - self.action_count() as f32 * 24.0;
        let badge_width = if self.preview.is_some() {
            (r.height - 8.0).max(1.0)
        } else {
            (ctx.measure_text(&self.reference.asset_type, 9.0) + 12.0).min((right * 0.4).max(0.0))
        };
        let badge = Rect::new(5.0, 4.0, badge_width, (r.height - 8.0).max(1.0));
        ctx.fill_rounded_rect(badge, badge.width, badge.height, 3.0, c.component);
        let kind = crate::core::text_fit::fit_text(
            ctx,
            &self.reference.asset_type,
            (badge.width - 10.0).max(0.0),
            9.0,
        );
        if self.preview.is_some() {
            let mut preview =
                crate::AssetPreviewView::new(crate::AssetType::Image, self.preview.clone())
                    .position(badge.x, badge.y)
                    .size(badge.width, badge.height)
                    .checkerboard(true);
            Component::render(&mut preview, ctx);
        } else {
            ctx.draw_text(
                &kind,
                Point::new(badge.x + 5.0, r.height / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                c.text_secondary,
                9.0,
            );
        }
        let name = if self.reference.is_empty() {
            crate::t("asset.field.empty")
        } else {
            self.reference.display_name.clone()
        };
        let x = badge.right() + 7.0;
        let fitted = crate::core::text_fit::fit_text(ctx, &name, (right - x - 4.0).max(0.0), 11.0);
        ctx.draw_text(
            &fitted,
            Point::new(x, r.height / 2.0),
            TextAlign::Left,
            TextBaseline::Middle,
            if self.disabled {
                c.text_disabled
            } else if self.reference.is_empty() {
                c.text_tertiary
            } else {
                c.text_primary
            },
            11.0,
        );
        for (i, icon) in [
            SemanticIcon::Search,
            SemanticIcon::Close,
            SemanticIcon::Folder,
        ]
        .into_iter()
        .enumerate()
        .take(self.action_count())
        {
            let r = self.button_rect(i);
            let _ = ctx.draw_semantic_icon(
                icon,
                Point::new(r.x + 5.0, r.y + (r.height - 12.0) / 2.0),
                12.0,
                if self.disabled {
                    c.text_disabled
                } else {
                    c.text_secondary
                },
            );
        }
        ctx.pop_clip();
    }
}
