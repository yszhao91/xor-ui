//! 原Workbench/目录发布/Runtime与字体观察器；不写私有hover或访问磁盘。
use super::*;
use crate::core::renderer::GlyphInfo;
use crate::{Theme, UiRuntime};

pub(super) const FILE: &str = "part.xmt";
pub(super) const PROJECT: &str = if cfg!(windows) { "D:/P" } else { "/P" };
pub(super) fn root(rt: &mut UiRuntime) -> &mut EditorWorkbench {
    rt.root_mut().as_any_mut().downcast_mut().unwrap()
}
pub(super) fn fixture(project: &str) -> UiRuntime {
    let mut wb = EditorWorkbench::new(1200., 800.);
    assert!(wb.replace_asset_model(EditorAssetModel::new(project, vec![])));
    wb.enable_project_browser("真实文件提示");
    wb.publish_project_directory(page());
    wb.update_transform(&Transform2D::identity());
    wb.layout();
    wb.take_host_commands();
    let mut rt = UiRuntime::new(wb);
    paint(&mut rt, "", crate::editor_light_theme(), 1.);
    rt
}
pub(super) fn page() -> EditorProjectDirectoryPage {
    EditorProjectDirectoryPage {
        path: "".into(),
        offset: 0,
        total: 48,
        next_offset: None,
        entries: (0..48)
            .map(|i| {
                let path = if i == 0 {
                    FILE.into()
                } else {
                    format!("file{i}.xem")
                };
                EditorProjectEntry {
                    name: path.clone(),
                    path,
                    directory: false,
                    byte_len: 1,
                }
            })
            .collect(),
    }
}
pub(super) fn row(rt: &mut UiRuntime, key: &str) -> (Rect, Rect) {
    let wb = root(rt);
    let local = wb
        .read_state(|s| s.project_browser.explorer.row_rect_for_key(key))
        .unwrap();
    assert!(local.width > 20. && local.height > 10.);
    (local, wb.transform.local_rect_to_world(local))
}
pub(super) fn move_to(rt: &mut UiRuntime, key: &str) -> Rect {
    let (_, world) = row(rt, key);
    rt.dispatch_event(&UiEvent::pointer_move(Point::new(
        world.x + 40.,
        world.y + 11.,
    )));
    world
}
pub(super) fn caption(project: &str, key: &str) -> String {
    let path = if project == "未打开项目" {
        key.into()
    } else {
        format!("{project}/{key}")
    };
    format!(
        "{} · {}",
        path,
        xor_document::kind_for_path(std::path::Path::new(key))
            .unwrap()
            .info()
            .title
    )
}
fn seed(ctx: &mut UIRenderContext, title: &str) {
    let fonts = ctx.text_renderer.font_system.clone().expect("原字体可用");
    for (i, glyph) in fonts
        .shape_text_at_scale(title, 13., ctx.scale_factor)
        .glyphs
        .iter()
        .enumerate()
    {
        if let Some(raster) = fonts.rasterize(glyph) {
            if raster.width == 0 || raster.height == 0 {
                continue;
            }
            // UV只是CPU可辨的字形标签，尺寸/offset仍取真实原字体栅格，不冒称GPU图像。
            ctx.text_renderer.glyph_cache.insert(
                glyph.cache_key,
                GlyphInfo {
                    uv: [0.5 + i as f32 / 4096., 0., 0.0001, 0.25],
                    offset_x: raster.offset_x as f32,
                    offset_y: raster.offset_y as f32,
                    width: raster.width as f32,
                    height: raster.height as f32,
                    is_color: raster.is_color,
                },
            );
        }
    }
}
pub(super) fn paint(rt: &mut UiRuntime, title: &str, theme: Theme, scale: f32) -> UIRenderContext {
    let mut ctx = UIRenderContext::new_headless_with_scale_factor(1200, 800, scale, theme);
    seed(&mut ctx, title);
    rt.render(&mut ctx);
    ctx
}
fn glyphs(ctx: &UIRenderContext) -> Vec<([f32; 2], [f32; 2])> {
    ctx.ordered_render_segments()
        .into_iter()
        .filter(|segment| segment.z_index >= crate::RenderLayer::TOOLTIP.z_index())
        .flat_map(|segment| {
            ctx.text_renderer.data.indices[segment.text.start as usize..segment.text.end as usize]
                .iter()
        })
        .map(|index| {
            let v = ctx.text_renderer.data.vertices[*index as usize];
            (v.position, v.uv)
        })
        .collect()
}
pub(super) fn absent(rt: &mut UiRuntime) {
    let ctx = paint(rt, "", crate::editor_light_theme(), 1.);
    assert!(
        ctx.ordered_render_segments()
            .iter()
            .all(|s| s.z_index < crate::RenderLayer::TOOLTIP.z_index()),
        "撤资格后原Tooltip层不应画旧文件提示"
    );
}
pub(super) fn visible(rt: &mut UiRuntime, title: &str, theme: Theme, scale: f32) {
    visible_for(rt, FILE, title, theme, scale);
}

pub(super) fn visible_for(rt: &mut UiRuntime, key: &str, title: &str, theme: Theme, scale: f32) {
    let (anchor, _) = row(rt, key);
    let world = root(rt).transform.world_transform;
    let mut expected =
        UIRenderContext::new_headless_with_scale_factor(1200, 800, scale, theme.clone());
    assert!(
        expected.measure_text(title, 13.) < 296.,
        "本合同明确不冒称超320px长路径完整"
    );
    seed(&mut expected, title);
    let mut tooltip = Tooltip::new("", title)
        .show_trigger(false)
        .placement(TooltipPlacement::Bottom)
        .position(anchor.x, anchor.y)
        .size(anchor.width, anchor.height);
    tooltip.update_transform(&world);
    tooltip.set_open(true);
    // 本夹具只准入identity/平移；参考绘制也须具有原WB父stack，world缓存不替代绘制stack。
    assert_eq!(
        [world.m11, world.m12, world.m21, world.m22],
        [1., 0., 0., 1.]
    );
    expected.push_transform(world.m13, world.m23);
    Component::render(&mut tooltip, &mut expected);
    expected.pop_transform();
    let actual = paint(rt, title, theme, scale);
    let popup = expected.shape_renderer.debug_fill_rects()[0].rect;
    assert_eq!(
        actual
            .shape_renderer
            .debug_fill_rects()
            .iter()
            .filter(|r| r.rect == popup
                && r.color == expected.shape_renderer.debug_fill_rects()[0].color)
            .count(),
        1,
        "真实Runtime文件行必须沿原Tooltip绘制实际锚点正文"
    );
    let expected_glyphs = glyphs(&expected);
    assert!(
        expected_glyphs.len() > 24,
        "必须读到原字体完整标题，不能空文字假绿"
    );
    assert_eq!(
        glyphs(&actual),
        expected_glyphs,
        "原Tooltip层须逐字形保路径/类型及位置/clip"
    );
    let positions = |ctx: &UIRenderContext| {
        ctx.ordered_render_segments()
            .into_iter()
            .filter(|s| s.z_index >= crate::RenderLayer::TOOLTIP.z_index())
            .flat_map(|s| ctx.shape_renderer.indexed_positions_for_test(s.shape))
            .collect::<Vec<_>>()
    };
    let expected_positions = positions(&expected);
    assert!(expected_positions.len() >= 15, "须有原正文和正面积箭头");
    assert_eq!(
        positions(&actual),
        expected_positions,
        "原锚点正文/箭头不可另造"
    );
    assert!(popup.x >= 0. && popup.y >= 0. && popup.right() <= 1200. && popup.bottom() <= 800.);
}
pub(super) fn click(rt: &mut UiRuntime, p: Point) {
    for event in [
        UiEvent::pointer_down(p),
        UiEvent::pointer_up(p),
        UiEvent::pointer_click(p),
    ] {
        rt.dispatch_event(&event);
    }
}
