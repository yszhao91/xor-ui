//! 复用原responsive Runtime与真实字体缓存；没有替代Chip或Tooltip实现。
use super::*;
use crate::core::EditCommand;
use crate::{ComponentId, ImeEvent, Point, UiEvent, UiRuntime};

const CONTEXT_NAME: &str = "园区设备👩‍🔬e\u{301}模型上下文";

fn prepare(width: f32) -> (UiRuntime, UIRenderContext, String, Rect) {
    let (mut runtime, ctx) = fixture(width, 600.0);
    let mut entities = root(&mut runtime).read_state(|state| state.entities.clone());
    let selected = root(&mut runtime).selected_entity_id();
    let entity = entities
        .iter_mut()
        .find(|entity| entity.id == selected)
        .expect("原已注册选择实体");
    entity.label = CONTEXT_NAME.into();
    assert!(root(&mut runtime).update_entities(entities));
    let panel = bounds_for(&mut runtime, "ai_assistant");
    let composer = geometry::composer_rect(panel);
    // 当前原两格规则，不能为了Before成立扩大Chip；本切片After同样保留。
    let chip = Rect::new(
        composer.x,
        composer.y + 7.0,
        ((composer.width - 8.0) / 2.0).max(0.0),
        geometry::context_height(panel) - 4.0,
    );
    let title = format!(
        "{}: {CONTEXT_NAME}",
        crate::core::t("editor.ai_context_scene")
    );
    (runtime, ctx, title, chip)
}

#[derive(Debug, PartialEq)]
struct Original {
    input: ComponentId,
    transcript: ComponentId,
    draft: String,
    generation: u64,
    selection: Option<(usize, usize)>,
    undo: bool,
    ime: bool,
    body_selection: Option<String>,
    entity: String,
    entities: Vec<String>,
    asset: Option<String>,
}

fn original(runtime: &mut UiRuntime) -> Original {
    root(runtime).read_state(|state| Original {
        input: state.ai_input.id(),
        transcript: state.ai_transcript.edit_target_id(),
        draft: state.ai_input.value().into(),
        generation: state.ai_input.content_generation(),
        selection: state.ai_input.selection(),
        undo: state.ai_input.can_undo_text(),
        ime: state.ai_input.has_ime_preedit(),
        body_selection: state.ai_transcript.selected_text(),
        entity: state.selected_entity_id.clone(),
        entities: state.selected_entity_ids.clone(),
        asset: state.selected_asset_id.clone(),
    })
}

#[test]
fn ai_context_chip_narrow_uses_whole_graphemes_and_visible_ellipsis() {
    for width in [720.0, 140.0] {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            for theme in [crate::editor_light_theme(), crate::editor_dark_theme()] {
                let (mut runtime, _, title, chip) = prepare(width);
                let before = original(&mut runtime);
                let mut ctx =
                    UIRenderContext::new_headless_with_scale_factor(1200, 900, scale, theme);
                let available = (chip.width - 8.0).max(0.0);
                let fitted = crate::core::text_fit::fit_text(&ctx, &title, available, SIZE);
                let truncated = ctx.measure_text(&title, SIZE) > available;
                assert_eq!(truncated, width == 140.0, "原字体宽窄准入");
                seed_glyphs(&mut ctx, &title);
                seed_glyphs(&mut ctx, &fitted);
                runtime.render(&mut ctx);
                let glyphs = ctx
                    .text_renderer
                    .data
                    .vertices
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|quad| {
                        chip.contains(Point::new(
                            (quad[0].position[0] + quad[2].position[0]) * 0.5,
                            (quad[0].position[1] + quad[2].position[1]) * 0.5,
                        ))
                    })
                    .collect::<Vec<_>>();
                assert!(!glyphs.is_empty(), "必须实际绘制原上下文文字");
                assert_eq!(
                    glyphs.iter().filter(|quad| quad[0].uv[0] >= 0.49).count(),
                    usize::from(truncated),
                    "原窄Chip必须画省略号，不能只靠scissor截字：width={width} scale={scale}"
                );
                for quad in glyphs {
                    assert!(
                        (quad[1].uv[0] - quad[0].uv[0] - GLYPH_UV_WIDTH).abs() < 0.0001,
                        "Chip末尾必须保完整原字体栅格，不能切半个汉字/字素"
                    );
                    assert!(quad.iter().all(|vertex| {
                        vertex.position[0] >= chip.x - 0.01
                            && vertex.position[0] <= chip.right() + 0.01
                    }));
                }
                assert_eq!(original(&mut runtime), before);
                assert!(root(&mut runtime).take_host_commands().is_empty());
            }
        }
    }
}

fn seed_tooltip_title(ctx: &mut UIRenderContext, title: &str) -> usize {
    let fonts = ctx.text_renderer.font_system.clone().unwrap();
    let mut count = 0;
    for glyph in &fonts
        .shape_text_at_scale(title, 13.0, ctx.scale_factor)
        .glyphs
    {
        if let Some(raster) = fonts.rasterize(glyph) {
            if raster.width == 0 || raster.height == 0 {
                continue;
            }
            count += 1;
            ctx.text_renderer.glyph_cache.insert(
                glyph.cache_key,
                GlyphInfo {
                    uv: [0.75, 0.0, 0.125, 0.25],
                    offset_x: raster.offset_x as f32,
                    offset_y: raster.offset_y as f32,
                    width: raster.width as f32,
                    height: raster.height as f32,
                    is_color: raster.is_color,
                },
            );
        }
    }
    count
}

#[test]
fn ai_context_chip_hover_reveals_original_title_without_edit_or_focus_change() {
    for theme in [crate::editor_light_theme(), crate::editor_dark_theme()] {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let (mut runtime, _, title, chip) = prepare(140.0);
            let panel = bounds_for(&mut runtime, "ai_assistant");
            click(&mut runtime, geometry::input_rect(panel));
            root(&mut runtime).with_state(|state| {
                let end = state.ai_input.caret_grapheme_index();
                state
                    .ai_input
                    .replace_grapheme_range(end, end, "🧩")
                    .unwrap();
            });
            runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
            runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Enabled));
            runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Preedit("pin".into(), Some(3))));
            let before = original(&mut runtime);
            assert!(before.undo && before.ime && before.selection.is_some());
            let focus = runtime.focused();
            assert_eq!(focus, Some(before.input), "必须实际聚焦原Input");
            let mut ctx =
                UIRenderContext::new_headless_with_scale_factor(1200, 900, scale, theme.clone());
            assert!(
                ctx.measure_text(&title, 13.0) < 280.0,
                "完整标题适用原Tooltip宽度"
            );
            let expected = seed_tooltip_title(&mut ctx, &title);
            runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
                chip.x + 10.0,
                chip.y + 8.0,
            )));
            runtime.render(&mut ctx);
            assert_eq!(original(&mut runtime), before, "hover不能编辑/清IME/改选择");
            assert_eq!(runtime.focused(), focus);
            assert!(root(&mut runtime).take_host_commands().is_empty());
            let mut actual = 0;
            for segment in ctx
                .ordered_render_segments()
                .into_iter()
                .filter(|segment| segment.z_index >= crate::RenderLayer::TOOLTIP.z_index())
            {
                actual += ctx.text_renderer.data.indices
                    [segment.text.start as usize..segment.text.end as usize]
                    .as_chunks::<6>()
                    .0
                    .iter()
                    .filter(|quad| ctx.text_renderer.data.vertices[quad[0] as usize].uv[0] >= 0.74)
                    .count();
            }
            assert!(expected > 4);
            assert_eq!(actual, expected, "必须通过原Tooltip绘出完整context标题");
            ctx.clear();
            runtime.dispatch_event(&UiEvent::pointer_leave());
            runtime.render(&mut ctx);
            assert!(
                ctx.ordered_render_segments()
                    .into_iter()
                    .all(|segment| { segment.z_index < crate::RenderLayer::TOOLTIP.z_index() }),
                "原Leave必须撤销提示"
            );
            assert_eq!(original(&mut runtime), before);
        }
    }
}

#[path = "context_chips/visual.rs"]
mod visual;

#[path = "context_chips/source_cases.rs"]
mod source_cases;
