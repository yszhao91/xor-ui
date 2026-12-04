//! 全类型图标与选中态诊断，直接绘制真实资源卡片组件。
use super::UIRenderContext;
use crate::{AssetItem, AssetItemView, AssetType, Component, StyleProps};

pub(super) fn render(ctx: &mut UIRenderContext) {
    let kinds = [
        AssetType::Model,
        AssetType::Material,
        AssetType::Image,
        AssetType::Prefab,
        AssetType::Audio,
        AssetType::Script,
        AssetType::Animation,
        AssetType::Scene,
        AssetType::Data,
        AssetType::Video,
        AssetType::All,
    ];
    ctx.fill_rounded_rect(
        crate::Rect::new(0.0, 0.0, 960.0, 240.0),
        960.0,
        240.0,
        0.0,
        ctx.theme.colors.bg_container,
    );
    for (index, kind) in kinds.into_iter().enumerate() {
        let mut card = AssetItemView::new(AssetItem::new(
            format!("asset-{index}"),
            format!("{} · 类型图标与长名称诊断", kind.display_name()),
            "assets",
            kind,
        ))
        .compact(true)
        .selected(index == 5)
        .size(226.0, 60.0)
        .position(
            12.0 + (index % 4) as f32 * 236.0,
            12.0 + (index / 4) as f32 * 72.0,
        )
        .name_style(StyleProps::new().font_size(12.0));
        Component::render(&mut card, ctx);
    }
}
