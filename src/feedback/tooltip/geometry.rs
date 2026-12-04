//! 触发区域、气泡放置与弹层命中统一几何。
use super::*;

impl Tooltip {
    pub(super) fn trigger_rect(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    pub(super) fn tooltip_size(&self) -> (f32, f32) {
        if self.multiline.is_some() {
            return self
                .multiline_layout
                .as_ref()
                .map_or((0., 0.), |layout| layout.size);
        }
        // 事件命中、弹层注册与绘制使用同一字体所有者推导宽度，不能按字符数猜测。
        let text_width = self
            .fonts
            .as_ref()
            .map(|fonts| {
                fonts
                    .shape_text(&self.config.title, TOOLTIP_FONT_SIZE)
                    .width
            })
            .unwrap_or_else(|| self.config.title.chars().count() as f32 * TOOLTIP_FONT_SIZE);
        (
            (text_width + TOOLTIP_PADDING_X * 2.0).clamp(44.0, TOOLTIP_MAX_WIDTH),
            TOOLTIP_HEIGHT,
        )
    }

    pub(super) fn arrow_rect(&self, tooltip: Rect) -> Rect {
        let trigger = self.trigger_rect();
        let size = 8.0_f32.min(tooltip.width).min(tooltip.height);
        let center_x = (trigger.x + trigger.width / 2.0 - size / 2.0)
            .clamp(tooltip.x, (tooltip.right() - size).max(tooltip.x));
        let center_y = (trigger.y + trigger.height / 2.0 - size / 2.0)
            .clamp(tooltip.y, (tooltip.bottom() - size).max(tooltip.y));
        match self.resolved_popup().1 {
            TooltipPlacement::Top | TooltipPlacement::TopLeft | TooltipPlacement::TopRight => {
                Rect::new(center_x, tooltip.bottom() - 1.0, size, size)
            }
            TooltipPlacement::Bottom
            | TooltipPlacement::BottomLeft
            | TooltipPlacement::BottomRight => {
                Rect::new(center_x, tooltip.y - size + 1.0, size, size)
            }
            TooltipPlacement::Left | TooltipPlacement::LeftTop | TooltipPlacement::LeftBottom => {
                Rect::new(tooltip.right() - 1.0, center_y, size, size)
            }
            TooltipPlacement::Right
            | TooltipPlacement::RightTop
            | TooltipPlacement::RightBottom => {
                Rect::new(tooltip.x - size + 1.0, center_y, size, size)
            }
        }
    }

    /// 复用原箭头AABB和最终放置方向，只把既有方块外观投影为三点。
    /// 基边保留原来进入正文的1像素；不改变弹层范围、窗口避让或命中规则。
    pub(super) fn arrow_triangle(
        &self,
        popup: Rect,
        placement: TooltipPlacement,
    ) -> Option<[Point; 3]> {
        let arrow = self.arrow_rect(popup);
        if arrow.width <= 0.0 || arrow.height <= 0.0 {
            return None;
        }
        let middle_x = arrow.x + arrow.width / 2.0;
        let middle_y = arrow.y + arrow.height / 2.0;
        use TooltipPlacement::*;
        Some(match placement {
            Right | RightTop | RightBottom => [
                Point::new(arrow.x, middle_y),
                Point::new(arrow.right(), arrow.y),
                Point::new(arrow.right(), arrow.bottom()),
            ],
            Left | LeftTop | LeftBottom => [
                Point::new(arrow.right(), middle_y),
                Point::new(arrow.x, arrow.bottom()),
                Point::new(arrow.x, arrow.y),
            ],
            Top | TopLeft | TopRight => [
                Point::new(middle_x, arrow.bottom()),
                Point::new(arrow.x, arrow.y),
                Point::new(arrow.right(), arrow.y),
            ],
            Bottom | BottomLeft | BottomRight => [
                Point::new(middle_x, arrow.y),
                Point::new(arrow.right(), arrow.bottom()),
                Point::new(arrow.x, arrow.bottom()),
            ],
        })
    }

    pub(super) fn overlay_bounds(&self) -> Rect {
        self.transform.local_rect_to_world(union_rect(
            self.trigger_rect(),
            union_rect(self.tooltip_rect(), self.arrow_rect(self.tooltip_rect())),
        ))
    }
}

fn union_rect(left: Rect, right: Rect) -> Rect {
    let x = left.x.min(right.x);
    let y = left.y.min(right.y);
    let right_edge = left.right().max(right.right());
    let bottom = (left.y + left.height).max(right.y + right.height);
    Rect::new(x, y, right_edge - x, bottom - y)
}
