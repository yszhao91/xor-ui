//! 原所有者的icons职责；复用同一模型和执行合同。
use super::*;

pub(super) fn message_semantic_icon(semantic_type: SemanticType, loading: bool) -> SemanticIcon {
    if loading {
        return SemanticIcon::Loading;
    }

    match semantic_type {
        SemanticType::Success => SemanticIcon::Success,
        SemanticType::Info => SemanticIcon::Info,
        SemanticType::Warning => SemanticIcon::Warning,
        SemanticType::Error => SemanticIcon::Failure,
        _ => SemanticIcon::Info,
    }
}

pub(super) fn draw_message_icon(
    ctx: &mut UIRenderContext,
    custom_icon: Option<&str>,
    semantic_icon: SemanticIcon,
    x: f32,
    center_y: f32,
    size: f32,
    color: [f32; 4],
) {
    if let Some(icon) = custom_icon {
        ctx.draw_text(
            icon,
            Point { x, y: center_y },
            TextAlign::Left,
            TextBaseline::Middle,
            color,
            size,
        );
    } else {
        let _ = ctx.draw_semantic_icon(
            semantic_icon,
            Point {
                x,
                y: center_y - size / 2.0,
            },
            size,
            color,
        );
    }
}
