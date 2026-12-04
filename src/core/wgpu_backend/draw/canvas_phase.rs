//! Canvas 分隔点只切基础形状；弹层按逻辑层延后，不能按收集索引提前画掉。
use crate::core::renderer::{RenderLayer, RenderSegment};
use std::ops::Range;

#[derive(Clone, Copy)]
pub(in crate::core::wgpu_backend) enum UiShapePhase {
    BeforeCanvas(u32),
    AfterCanvas(u32),
}

impl UiShapePhase {
    pub(super) fn range(self, segment: &RenderSegment) -> Range<u32> {
        let elevated = segment.z_index > RenderLayer::BASE.z_index();
        match self {
            Self::BeforeCanvas(_) if elevated => segment.shape.start..segment.shape.start,
            Self::BeforeCanvas(boundary) => segment.shape.start..segment.shape.end.min(boundary),
            Self::AfterCanvas(_) if elevated => segment.shape.clone(),
            Self::AfterCanvas(boundary) => segment.shape.start.max(boundary)..segment.shape.end,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn segment(z_index: i32, shape: Range<u32>) -> RenderSegment {
        RenderSegment {
            z_index,
            shape,
            order: 0,
            image: 0..0,
            text: 0..0,
            clip: None,
        }
    }

    #[test]
    fn early_collected_popover_modal_and_tooltip_are_drawn_only_after_canvas() {
        for layer in [
            RenderLayer::POPOVER,
            RenderLayer::MODAL,
            RenderLayer::TOOLTIP,
        ] {
            let overlay = segment(layer.z_index(), 0..6);
            assert!(UiShapePhase::BeforeCanvas(30).range(&overlay).is_empty());
            assert_eq!(UiShapePhase::AfterCanvas(30).range(&overlay), 0..6);
        }
    }

    #[test]
    fn base_shapes_on_both_sides_of_canvas_partition_without_loss_or_duplicate() {
        for shape in [0..6, 12..24, 30..36] {
            let base = segment(0, shape.clone());
            let before = UiShapePhase::BeforeCanvas(18).range(&base);
            let after = UiShapePhase::AfterCanvas(18).range(&base);
            let encoded = before.chain(after).collect::<Vec<_>>();
            assert_eq!(encoded, shape.collect::<Vec<_>>());
        }
    }
}
