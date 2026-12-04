//! 原资产集合的筛选计数和选中路径；不持有第二份资产状态。
use super::*;
use xor_ui::TextBaseline;
use xor_ui::general::StyledText;

pub(super) fn summary(state: &EditorWorkbenchState) -> (String, Option<String>) {
    let count = xor_ui::t("workbench.assets.count")
        .replace("{visible}", &state.visible_asset_indices.len().to_string())
        .replace("{total}", &state.assets.len().to_string());
    let path = state
        .assets
        .iter()
        .find(|asset| state.selected_asset_id.as_deref() == Some(asset.id.as_str()))
        .map(|asset| {
            format!(
                "{}/{}",
                asset.path.trim_end_matches(['/', '\\']),
                asset.name
            )
        });
    (count, path)
}

pub(super) fn render_footer(ctx: &mut UIRenderContext, rect: Rect, state: &EditorWorkbenchState) {
    let colors = editor_colors(&ctx.theme);
    let (count, path) = summary(state);
    ctx.push_clip(rect);
    super::super::draw_rect(
        ctx,
        Rect::new(rect.x, rect.y, rect.width, 1.0),
        colors.border,
    );
    let count_width = (ctx.measure_text(&count, 12.0) + 8.0).min(rect.width);
    label(
        ctx,
        Rect::new(
            rect.x + 4.0,
            rect.y,
            (count_width - 4.0).max(0.0),
            rect.height,
        ),
        &count,
        colors.muted_text,
    );
    if let Some(path) = path {
        // 小窗口先保留计数；路径仍由当前选中资产提供，禁止覆盖计数和相邻面板。
        let path_rect = Rect::new(
            rect.x + count_width + 16.0,
            rect.y,
            (rect.width - count_width - 20.0).max(0.0),
            rect.height,
        );
        label(ctx, path_rect, &path, colors.subtle_text);
    }
    ctx.pop_clip();
}

fn label(ctx: &mut UIRenderContext, rect: Rect, value: &str, color: [f32; 4]) {
    let value = xor_ui::core::text_fit::fit_text(ctx, value, rect.width, 12.0);
    let mut text = StyledText::new(value)
        .position(rect.x, rect.y)
        .baseline(TextBaseline::Middle)
        .style(
            StyleProps::new()
                .size(rect.width, rect.height)
                .font_size(12.0)
                .color(color),
        );
    Component::render(&mut text, ctx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_summary_tracks_filter_and_actual_selection() {
        let mut state = EditorWorkbenchState {
            assets: vec![
                EditorAsset::new(
                    "a",
                    "岩石.glb",
                    crate::EditorAssetKind::Model,
                    "Assets/Meshes",
                ),
                EditorAsset::new(
                    "b",
                    "地表.png",
                    crate::EditorAssetKind::Texture,
                    "Assets/Textures",
                ),
            ],
            ..Default::default()
        };
        state.rebuild_asset_catalog_index();
        state.select_asset("b");
        assert_eq!(
            summary(&state),
            (
                "2 / 2 项资源".into(),
                Some("Assets/Textures/地表.png".into())
            )
        );
        state.apply_asset_filter(AssetFilter::Mesh);
        let (count, path) = summary(&state);
        assert_eq!(count, "1 / 2 项资源");
        assert_eq!(path.as_deref(), Some("Assets/Meshes/岩石.glb"));
    }
}
