//! 气泡自然放置与真实窗口避让，绘制和交互共享最终几何。
use super::*;

impl Tooltip {
    fn placed_rect(&self, placement: TooltipPlacement, width: f32, height: f32) -> Rect {
        let trigger = self.trigger_rect();

        match placement {
            TooltipPlacement::Top => Rect::new(
                trigger.x + (trigger.width - width) / 2.0,
                trigger.y - height - TOOLTIP_GAP,
                width,
                height,
            ),
            TooltipPlacement::Bottom => Rect::new(
                trigger.x + (trigger.width - width) / 2.0,
                trigger.bottom() + TOOLTIP_GAP,
                width,
                height,
            ),
            TooltipPlacement::Left => Rect::new(
                trigger.x - width - TOOLTIP_GAP,
                trigger.y + (trigger.height - height) / 2.0,
                width,
                height,
            ),
            TooltipPlacement::Right => Rect::new(
                trigger.right() + TOOLTIP_GAP,
                trigger.y + (trigger.height - height) / 2.0,
                width,
                height,
            ),
            TooltipPlacement::TopLeft => {
                Rect::new(trigger.x, trigger.y - height - TOOLTIP_GAP, width, height)
            }
            TooltipPlacement::TopRight => Rect::new(
                trigger.right() - width,
                trigger.y - height - TOOLTIP_GAP,
                width,
                height,
            ),
            TooltipPlacement::BottomLeft => {
                Rect::new(trigger.x, trigger.bottom() + TOOLTIP_GAP, width, height)
            }
            TooltipPlacement::BottomRight => Rect::new(
                trigger.right() - width,
                trigger.bottom() + TOOLTIP_GAP,
                width,
                height,
            ),
            TooltipPlacement::LeftTop => {
                Rect::new(trigger.x - width - TOOLTIP_GAP, trigger.y, width, height)
            }
            TooltipPlacement::LeftBottom => Rect::new(
                trigger.x - width - TOOLTIP_GAP,
                trigger.bottom() - height,
                width,
                height,
            ),
            TooltipPlacement::RightTop => {
                Rect::new(trigger.right() + TOOLTIP_GAP, trigger.y, width, height)
            }
            TooltipPlacement::RightBottom => Rect::new(
                trigger.right() + TOOLTIP_GAP,
                trigger.bottom() - height,
                width,
                height,
            ),
        }
    }

    pub(super) fn resolved_popup(&self) -> (Rect, TooltipPlacement) {
        let placement = self.config.placement;
        let (mut width, mut height) = self.tooltip_size();
        let Some(viewport) = self.viewport else {
            return (self.placed_rect(placement, width, height), placement);
        };
        // 渲染context已是逻辑尺寸；DPI仅控制栅格，不能再次缩小可用窗口。
        let margin = 12.0_f32
            .min(viewport.width / 4.0)
            .min(viewport.height / 4.0);
        let available = Rect::new(
            viewport.x + margin,
            viewport.y + margin,
            (viewport.width - margin * 2.0).max(0.0),
            (viewport.height - margin * 2.0).max(0.0),
        );
        let extent = self
            .transform
            .local_rect_to_world(Rect::new(0.0, 0.0, width, height));
        let shrink = (available.width / extent.width.max(f32::EPSILON))
            .min(available.height / extent.height.max(f32::EPSILON))
            .min(1.0);
        width *= shrink;
        height *= shrink;
        let fits = |rect: Rect| {
            let world = self.transform.local_rect_to_world(rect);
            use TooltipPlacement::*;
            // 主轴决定是否翻转；交叉轴统一平移，不能因长正文而拒绝可用的另一侧。
            match placement {
                Top | Bottom | TopLeft | TopRight | BottomLeft | BottomRight => {
                    world.y >= available.y && world.bottom() <= available.bottom()
                }
                _ => world.x >= available.x && world.right() <= available.right(),
            }
        };
        let mut actual = placement;
        let mut rect = self.placed_rect(actual, width, height);
        let alternate = opposite(placement);
        let flipped = self.placed_rect(alternate, width, height);
        if !fits(rect) && fits(flipped) {
            actual = alternate;
            rect = flipped;
        }
        let world = self.transform.local_rect_to_world(rect);
        let x = world.x.clamp(
            available.x,
            (available.right() - world.width).max(available.x),
        );
        let y = world.y.clamp(
            available.y,
            (available.bottom() - world.height).max(available.y),
        );
        // 世界空间边界调整后，逆变换位移回原组件，保留嵌套平移/缩放/旋转。
        if let Some(inverse) = self.transform.world_transform.inverse() {
            let (zero_x, zero_y) = inverse.transform_point(0.0, 0.0);
            let (dx, dy) = inverse.transform_point(x - world.x, y - world.y);
            rect.x += dx - zero_x;
            rect.y += dy - zero_y;
        }
        (rect, actual)
    }

    pub(super) fn tooltip_rect(&self) -> Rect {
        self.resolved_popup().0
    }
}

fn opposite(placement: TooltipPlacement) -> TooltipPlacement {
    use TooltipPlacement::*;
    match placement {
        Top => Bottom,
        Bottom => Top,
        Left => Right,
        Right => Left,
        TopLeft => BottomLeft,
        TopRight => BottomRight,
        BottomLeft => TopLeft,
        BottomRight => TopRight,
        LeftTop => RightTop,
        LeftBottom => RightBottom,
        RightTop => LeftTop,
        RightBottom => LeftBottom,
    }
}
