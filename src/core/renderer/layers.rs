//! UI 逻辑渲染层。
//!
//! 形状、图片和文字分别使用不同 GPU 管线；如果整帧先画完所有形状再画
//! 所有文字，底层文字就会穿透后绘制的弹窗背景。本模块记录每次层级切换
//! 的三类索引范围，后端按 z-index 逐层执行三种管线，恢复符合 UI 直觉的
//! 遮挡顺序。

use std::ops::Range;

use super::{Rect, UIRenderContext};

/// 稳定的逻辑渲染层。数值只用于排序，不泄漏具体 GPU 深度实现。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct RenderLayer(i32);

impl RenderLayer {
    pub const BASE: Self = Self(0);
    pub const POPOVER: Self = Self(100);
    pub const MODAL: Self = Self(1_000);
    pub const TOOLTIP: Self = Self(1_100);

    pub const fn new(z_index: i32) -> Self {
        Self(z_index)
    }

    pub const fn z_index(self) -> i32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct RenderCursor {
    shape: u32,
    image: u32,
    text: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RenderSegment {
    pub z_index: i32,
    pub order: u32,
    pub shape: Range<u32>,
    pub image: Range<u32>,
    pub text: Range<u32>,
    /// 三种管线共享绘制时的世界裁剪，不随后续弹栈改变。
    pub clip: Option<Rect>,
}

impl UIRenderContext {
    /// 在独立逻辑层内收集绘制命令，离开闭包后恢复此前层级。
    ///
    /// 该接口允许弹窗中继续打开 Select、菜单或 Tooltip 等嵌套覆盖层，
    /// 同时保证调用方不会因遗漏手工 pop 而污染后续组件。
    pub fn with_render_layer<R>(
        &mut self,
        layer: RenderLayer,
        render: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.finish_render_segment();
        let previous = self.active_render_layer;
        self.active_render_layer = layer;
        let result = render(self);
        self.finish_render_segment();
        self.active_render_layer = previous;
        result
    }

    /// 在当前层之上创建相对覆盖层。
    ///
    /// 相对层用于 Select、菜单和 Tooltip 等可嵌套覆盖物。例如弹窗中的
    /// Select 必须位于弹窗之上，而不能退回到全局基础层的固定 z-index。
    pub fn with_elevated_render_layer<R>(
        &mut self,
        elevation: i32,
        render: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let layer = RenderLayer::new(
            self.active_render_layer
                .z_index()
                .saturating_add(elevation.max(1)),
        );
        self.with_render_layer(layer, render)
    }

    /// 在当前层叠上下文中应用可正可负的相对 z-index。
    pub fn with_relative_render_layer<R>(
        &mut self,
        z_index: i32,
        render: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let layer = RenderLayer::new(self.active_render_layer.z_index().saturating_add(z_index));
        self.with_render_layer(layer, render)
    }

    pub(crate) fn ordered_render_segments(&self) -> Vec<RenderSegment> {
        let mut segments = self.render_segments.clone();
        let end = self.current_render_cursor();
        if end != self.render_segment_cursor {
            segments.push(RenderSegment {
                z_index: self.active_render_layer.z_index(),
                order: self.next_render_segment_order,
                shape: self.render_segment_cursor.shape..end.shape,
                image: self.render_segment_cursor.image..end.image,
                text: self.render_segment_cursor.text..end.text,
                clip: self.current_clip(),
            });
        }
        segments.sort_by_key(|segment| (segment.z_index, segment.order));
        segments
    }

    #[cfg(test)]
    pub(crate) fn has_render_layer(&self, layer: RenderLayer) -> bool {
        self.ordered_render_segments()
            .iter()
            .any(|segment| segment.z_index == layer.z_index())
    }

    pub(super) fn reset_render_layers(&mut self) {
        self.render_segments.clear();
        self.render_segment_cursor = RenderCursor::default();
        self.active_render_layer = RenderLayer::BASE;
        self.next_render_segment_order = 0;
    }

    pub(super) fn finish_render_segment(&mut self) {
        let end = self.current_render_cursor();
        if end != self.render_segment_cursor {
            self.render_segments.push(RenderSegment {
                z_index: self.active_render_layer.z_index(),
                order: self.next_render_segment_order,
                shape: self.render_segment_cursor.shape..end.shape,
                image: self.render_segment_cursor.image..end.image,
                text: self.render_segment_cursor.text..end.text,
                clip: self.current_clip(),
            });
            self.next_render_segment_order = self.next_render_segment_order.wrapping_add(1);
        }
        self.render_segment_cursor = end;
    }

    fn current_render_cursor(&self) -> RenderCursor {
        RenderCursor {
            shape: self.shape_renderer.indices.len() as u32,
            image: self.image_renderer.data.indices.len() as u32,
            text: self.text_renderer.data.indices.len() as u32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Point, Rect, TextAlign, TextBaseline, Theme};

    #[test]
    fn nested_layers_sort_complete_shape_image_and_text_segments_by_z_index() {
        let mut ctx = UIRenderContext::new_headless(160, 100, Theme::light());
        ctx.fill_rounded_rect(
            Rect::new(0.0, 0.0, 20.0, 20.0),
            20.0,
            20.0,
            0.0,
            [0.0, 0.0, 0.0, 1.0],
        );
        ctx.with_render_layer(RenderLayer::MODAL, |ctx| {
            ctx.fill_rounded_rect(
                Rect::new(10.0, 10.0, 80.0, 60.0),
                80.0,
                60.0,
                0.0,
                [1.0, 1.0, 1.0, 1.0],
            );
            ctx.draw_text(
                "modal",
                Point::new(18.0, 18.0),
                TextAlign::Left,
                TextBaseline::Top,
                [0.0, 0.0, 0.0, 1.0],
                12.0,
            );
            ctx.with_elevated_render_layer(RenderLayer::POPOVER.z_index(), |ctx| {
                ctx.fill_rounded_rect(
                    Rect::new(30.0, 30.0, 40.0, 24.0),
                    40.0,
                    24.0,
                    2.0,
                    [0.8, 0.8, 0.8, 1.0],
                );
            });
        });
        ctx.fill_rounded_rect(
            Rect::new(30.0, 30.0, 20.0, 20.0),
            20.0,
            20.0,
            0.0,
            [0.2, 0.2, 0.2, 1.0],
        );

        let segments = ctx.ordered_render_segments();
        assert_eq!(segments.len(), 4);
        assert_eq!(segments[0].z_index, RenderLayer::BASE.z_index());
        assert_eq!(segments[1].z_index, RenderLayer::BASE.z_index());
        assert_eq!(segments[2].z_index, RenderLayer::MODAL.z_index());
        assert_eq!(
            segments[3].z_index,
            RenderLayer::MODAL.z_index() + RenderLayer::POPOVER.z_index()
        );
        assert!(!segments[2].shape.is_empty());
        assert!(!segments[3].shape.is_empty());
    }
}
