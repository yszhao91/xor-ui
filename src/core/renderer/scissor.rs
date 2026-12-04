//! 把同一批次的逻辑裁剪转换为真实附件像素；普通形状与纹理统一使用。
use super::{UIRenderContext, layers::RenderSegment};

impl UIRenderContext {
    /// 空交集不编码draw；边界向内取整，任何片元都不能泄漏到相邻控件。
    pub(crate) fn segment_scissor(
        &self,
        segment: &RenderSegment,
        target: (u32, u32),
    ) -> Option<[u32; 4]> {
        let (target_width, target_height) = target;
        let Some(rect) = segment.clip else {
            return (target_width > 0 && target_height > 0).then_some([
                0,
                0,
                target_width,
                target_height,
            ]);
        };
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return None;
        }
        let scale = self.scale_factor;
        let x = (rect.x * scale).ceil().clamp(0.0, target_width as f32) as u32;
        let y = (rect.y * scale).ceil().clamp(0.0, target_height as f32) as u32;
        let right = (rect.right() * scale)
            .floor()
            .clamp(0.0, target_width as f32) as u32;
        let bottom = (rect.bottom() * scale)
            .floor()
            .clamp(0.0, target_height as f32) as u32;
        (right > x && bottom > y).then_some([
            x,
            y,
            right.saturating_sub(x),
            bottom.saturating_sub(y),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Rect, RenderLayer, Theme};

    fn fill(ctx: &mut UIRenderContext) {
        ctx.fill_rounded_rect(Rect::new(0.0, 0.0, 80.0, 80.0), 80.0, 80.0, 4.0, [1.0; 4]);
    }

    #[test]
    fn nested_scissors_survive_popup_layers_and_restore_for_following_controls() {
        for scale in [1.0, 1.5, 2.0] {
            let mut ctx = UIRenderContext::new_headless(200, 160, Theme::light());
            ctx.scale_factor = scale;
            ctx.push_transform(10.0, 12.0);
            ctx.push_clip(Rect::new(0.0, 0.0, 80.0, 60.0));
            fill(&mut ctx);
            ctx.push_clip(Rect::new(20.0, 5.0, 80.0, 70.0));
            fill(&mut ctx);
            ctx.with_elevated_render_layer(RenderLayer::POPOVER.z_index(), |ctx| {
                ctx.with_popup_clip(fill);
            });
            assert_eq!(ctx.current_clip(), Some(Rect::new(30.0, 17.0, 60.0, 55.0)));
            fill(&mut ctx);
            ctx.pop_clip();
            fill(&mut ctx);
            ctx.pop_clip();
            fill(&mut ctx);
            let segments = ctx.ordered_render_segments();
            let target = ((200.0 * scale) as u32, (160.0 * scale) as u32);
            let full = [0, 0, target.0, target.1];
            assert_eq!(segments.len(), 6);
            assert_eq!(segments[0].clip, Some(Rect::new(10.0, 12.0, 80.0, 60.0)));
            assert_eq!(segments[1].clip, segments[2].clip);
            assert_eq!(segments[3].clip, segments[0].clip);
            assert_eq!(segments[4].clip, None);
            assert_eq!(ctx.segment_scissor(&segments[4], target), Some(full));
            assert_eq!(ctx.segment_scissor(&segments[5], target), Some(full));
            assert!(segments[5].z_index > segments[4].z_index);
            let s = ctx.segment_scissor(&segments[1], target).unwrap();
            assert!(s[0] as f32 >= 30.0 * scale && s[1] as f32 >= 17.0 * scale);
        }
    }

    #[test]
    fn empty_or_offscreen_scissor_never_encodes_geometry_and_same_clip_keeps_batch() {
        let mut ctx = UIRenderContext::new_headless(100, 80, Theme::light());
        ctx.push_clip(Rect::new(10.0, 10.0, 60.0, 40.0));
        fill(&mut ctx);
        ctx.push_clip(Rect::new(0.0, 0.0, 90.0, 70.0));
        fill(&mut ctx);
        ctx.pop_clip();
        assert_eq!(ctx.ordered_render_segments().len(), 1);
        let mut segment = ctx.ordered_render_segments().remove(0);
        for rect in [
            Rect::new(20.0, 20.0, 0.0, 30.0),
            Rect::new(110.0, 90.0, 10.0, 10.0),
        ] {
            segment.clip = Some(rect);
            assert_eq!(ctx.segment_scissor(&segment, (100, 80)), None);
        }
    }
}
