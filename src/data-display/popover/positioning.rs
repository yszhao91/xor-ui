//! 原所有者的positioning职责；复用同一模型和执行合同。
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PopoverPlacement {
    Top,
    Left,
    Right,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    LeftTop,
    LeftBottom,
    RightTop,
    RightBottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PopconfirmPlacement {
    Top,
    Left,
    Right,
    Bottom,
}

pub(super) fn union_rect(left: Rect, right: Rect) -> Rect {
    let x = left.x.min(right.x);
    let y = left.y.min(right.y);
    let right_edge = left.right().max(right.right());
    let bottom = left.bottom().max(right.bottom());
    Rect::new(x, y, right_edge - x, bottom - y)
}

pub(super) fn popup_rect_for(trigger: Rect, size: (f32, f32), placement: PopoverPlacement) -> Rect {
    let (width, height) = size;
    match placement {
        PopoverPlacement::Top => Rect::new(
            trigger.x + (trigger.width - width) / 2.0,
            trigger.y - height - POPUP_GAP,
            width,
            height,
        ),
        PopoverPlacement::Bottom => Rect::new(
            trigger.x + (trigger.width - width) / 2.0,
            trigger.bottom() + POPUP_GAP,
            width,
            height,
        ),
        PopoverPlacement::Left => Rect::new(
            trigger.x - width - POPUP_GAP,
            trigger.y + (trigger.height - height) / 2.0,
            width,
            height,
        ),
        PopoverPlacement::Right => Rect::new(
            trigger.right() + POPUP_GAP,
            trigger.y + (trigger.height - height) / 2.0,
            width,
            height,
        ),
        PopoverPlacement::TopLeft => {
            Rect::new(trigger.x, trigger.y - height - POPUP_GAP, width, height)
        }
        PopoverPlacement::TopRight => Rect::new(
            trigger.right() - width,
            trigger.y - height - POPUP_GAP,
            width,
            height,
        ),
        PopoverPlacement::BottomLeft => {
            Rect::new(trigger.x, trigger.bottom() + POPUP_GAP, width, height)
        }
        PopoverPlacement::BottomRight => Rect::new(
            trigger.right() - width,
            trigger.bottom() + POPUP_GAP,
            width,
            height,
        ),
        PopoverPlacement::LeftTop => {
            Rect::new(trigger.x - width - POPUP_GAP, trigger.y, width, height)
        }
        PopoverPlacement::LeftBottom => Rect::new(
            trigger.x - width - POPUP_GAP,
            trigger.bottom() - height,
            width,
            height,
        ),
        PopoverPlacement::RightTop => {
            Rect::new(trigger.right() + POPUP_GAP, trigger.y, width, height)
        }
        PopoverPlacement::RightBottom => Rect::new(
            trigger.right() + POPUP_GAP,
            trigger.bottom() - height,
            width,
            height,
        ),
    }
}

pub(super) fn arrow_rect_for(trigger: Rect, popup: Rect, placement: PopoverPlacement) -> Rect {
    match placement {
        PopoverPlacement::Top | PopoverPlacement::TopLeft | PopoverPlacement::TopRight => {
            Rect::new(
                trigger.x + trigger.width / 2.0 - ARROW_SIZE / 2.0,
                popup.bottom() - 1.0,
                ARROW_SIZE,
                ARROW_SIZE,
            )
        }
        PopoverPlacement::Bottom | PopoverPlacement::BottomLeft | PopoverPlacement::BottomRight => {
            Rect::new(
                trigger.x + trigger.width / 2.0 - ARROW_SIZE / 2.0,
                popup.y - ARROW_SIZE + 1.0,
                ARROW_SIZE,
                ARROW_SIZE,
            )
        }
        PopoverPlacement::Left | PopoverPlacement::LeftTop | PopoverPlacement::LeftBottom => {
            Rect::new(
                popup.right() - 1.0,
                trigger.y + trigger.height / 2.0 - ARROW_SIZE / 2.0,
                ARROW_SIZE,
                ARROW_SIZE,
            )
        }
        PopoverPlacement::Right | PopoverPlacement::RightTop | PopoverPlacement::RightBottom => {
            Rect::new(
                popup.x - ARROW_SIZE + 1.0,
                trigger.y + trigger.height / 2.0 - ARROW_SIZE / 2.0,
                ARROW_SIZE,
                ARROW_SIZE,
            )
        }
    }
}
