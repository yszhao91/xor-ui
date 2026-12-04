//! 原Runtime与真实字体几何：分支按钮的完整标签不能越过自身命中矩形。
use super::*;
use crate::core::renderer::GlyphInfo;
use crate::{
    ComponentId, EditorWorkbenchLayoutProfile, EditorWorkbenchProfile, Theme, Transform2D,
    UIRenderContext, UiRuntime,
};

fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

fn frame(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(
        1440,
        900,
        Theme::light(),
    ));
}

fn layout(runtime: &mut UiRuntime) -> (Rect, ToolPanelLayout) {
    let root = wb(runtime);
    let content = root
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find_map(|(id, bounds)| {
            (id == "scm-fixture").then(|| EditorWorkbench::dock_content_rect(bounds))
        })
        .expect("原SCM页签必须实际可见");
    let layout = root.read_state(|state| {
        let session = &state.tool_panel_sessions["scm-fixture"];
        build(content, &session.model, session.scroll_y)
    });
    (content, layout)
}

fn click(runtime: &mut UiRuntime, rect: Rect) {
    let rect = wb(runtime).transform.local_rect_to_world(rect);
    let point = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
}

fn inputs(runtime: &mut UiRuntime) -> Vec<(ComponentId, String)> {
    wb(runtime).read_state(|state| {
        let session = &state.tool_panel_sessions["scm-fixture"];
        ["message", "branch"]
            .map(|key| {
                let input = &session.inputs[&EditorToolValueId::from(key)];
                (input.id(), input.value().to_owned())
            })
            .to_vec()
    })
}

fn ready(width: f32, target: &str) -> UiRuntime {
    let profile = EditorWorkbenchProfile {
        layout: EditorWorkbenchLayoutProfile {
            hierarchy_min_width: width,
            hierarchy_max_width: width,
            hierarchy_min_ratio: 0.,
            hierarchy_max_ratio: 0.9,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut root = EditorWorkbench::new_with_profile(1440., 900., profile);
    assert!(root.register_tool_panel(
        EditorPanelDescriptor {
            id: "scm-fixture".into(),
            label: "SCM".into(),
            category: "project".into(),
            allow_close: true,
            allow_detach: false,
        },
        "hierarchy",
        DockDirection::Center,
    ));
    let mut model = super::model();
    let mut branch = EditorToolSection::new("branches", "Branches");
    branch.collapsible = true;
    branch.items.push(EditorToolPanelItem::Field(
        EditorToolField::new(
            "branch",
            "Branch name",
            EditorToolFieldKind::Text(Default::default()),
        )
        .with_value(EditorToolValue::Text("feature/original".into())),
    ));
    model.sections.push(branch);
    for (id, label) in [("checkout", "Switch Branch"), ("create", "Create Branch")] {
        let mut action = EditorToolActionSpec::new(id, label);
        action.visible = id == target;
        model.actions.push(action);
    }
    assert!(root.set_tool_panel_model(model));
    root.update_transform(&Transform2D::identity());
    root.layout();
    let mut runtime = UiRuntime::new(root);
    runtime.synchronize();
    frame(&mut runtime);
    let (_, layout) = layout(&mut runtime);
    let message = layout
        .input_rects
        .iter()
        .find(|(id, _)| id.as_str() == "message")
        .unwrap()
        .1;
    click(&mut runtime, message);
    assert_eq!(runtime.focused(), Some(inputs(&mut runtime)[0].0));
    wb(&mut runtime).take_tool_panel_requests_for(&["scm-fixture"]);
    runtime
}

/// 沿原Footer合同只种入FontSystem实际栅格化尺寸；UV仅标记省略号，不画假字形。
fn seed(ctx: &mut UIRenderContext, text: &str) -> usize {
    let fonts = ctx
        .text_renderer
        .font_system
        .clone()
        .expect("原真实字体系统");
    let mut count = 0;
    for glyph in &fonts.shape_text_at_scale(text, 12., 1.).glyphs {
        if let Some(raster) = fonts.rasterize(glyph) {
            if raster.width == 0 || raster.height == 0 {
                continue;
            }
            count += 1;
            let ellipsis = text
                .get(glyph.source_range.clone())
                .is_some_and(|s| s.contains('…'));
            ctx.text_renderer.glyph_cache.insert(
                glyph.cache_key,
                GlyphInfo {
                    uv: [if ellipsis { 0.5 } else { 0.0 }, 0.0, 0.25, 0.25],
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

fn check(width: f32, narrow: bool) {
    for (target, label) in [("checkout", "Switch Branch"), ("create", "Create Branch")] {
        let mut runtime = ready(width, target);
        let original = inputs(&mut runtime);
        let (panel, layout) = layout(&mut runtime);
        let button = layout
            .actions
            .iter()
            .find(|(id, _)| id.as_str() == target)
            .unwrap()
            .1;
        assert!(
            button.y >= layout.content_clip.y && button.bottom() <= layout.content_clip.bottom()
        );
        let point = wb(&mut runtime).transform.local_rect_to_world(button);
        runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
            point.x + 8.,
            point.y + 8.,
        )));
        let mut ctx = UIRenderContext::new_headless(1440, 900, Theme::light());
        let full_width = ctx.measure_text(label, 12.);
        assert_eq!(full_width + 26. > button.width, narrow, "真实窄/宽字体前置");
        let full_count = seed(&mut ctx, label);
        let fitted =
            crate::core::text_fit::fit_text(&ctx, label, (button.width - 30.).max(0.), 12.);
        seed(&mut ctx, &fitted);
        runtime.render(&mut ctx);
        let glyphs: Vec<_> = ctx
            .text_renderer
            .data
            .vertices
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|quad| {
                let center = Point::new(
                    (quad[0].position[0] + quad[2].position[0]) * 0.5,
                    (quad[0].position[1] + quad[2].position[1]) * 0.5,
                );
                center.x >= panel.x
                    && center.x <= panel.right()
                    && center.y >= button.y
                    && center.y <= button.bottom()
            })
            .collect();
        assert!(
            full_count > 0 && !glyphs.is_empty(),
            "必须实际走原Runtime字形顶点"
        );
        let ellipses = glyphs.iter().filter(|quad| quad[0].uv[0] >= 0.5).count();
        let right = glyphs
            .iter()
            .map(|quad| quad[2].position[0])
            .fold(f32::NEG_INFINITY, f32::max);
        eprintln!(
            "SCM_ACTION_LABEL target={target} panel={} button={} full={full_width} right={right} bound={} ellipses={ellipses} original_input={}",
            panel.width,
            button.width,
            button.right(),
            inputs(&mut runtime) == original
        );
        assert_eq!(
            ellipses,
            usize::from(narrow),
            "窄栏必须有真实省略号；宽栏保原完整文字"
        );
        assert!(
            glyphs
                .iter()
                .all(|quad| quad[0].position[0] >= button.x - 0.01
                    && quad[2].position[0] <= button.right() + 0.01)
        );
        assert!(
            glyphs
                .iter()
                .all(|quad| (quad[1].uv[0] - quad[0].uv[0] - 0.25).abs() < 0.0001),
            "不能裁掉半个字形冒充收缩"
        );
        if !narrow {
            assert_eq!(glyphs.len(), full_count);
        }
        assert_eq!(inputs(&mut runtime), original);
        assert!(
            wb(&mut runtime)
                .take_tool_panel_requests_for(&["scm-fixture"])
                .is_empty()
        );
        click(&mut runtime, button);
        let requests = wb(&mut runtime).take_tool_panel_requests_for(&["scm-fixture"]);
        assert_eq!(requests.len(), 1, "原完整手势仍仅提交一次原动作");
        let EditorToolPanelRequest::Action(request) = &requests[0] else {
            panic!("原Action请求")
        };
        assert_eq!(request.action_id.as_str(), target);
        assert_eq!(request.revision, 7);
        assert_eq!(
            request.values[&EditorToolValueId::from("branch")],
            EditorToolValue::Text("feature/original".into())
        );
        assert_eq!(inputs(&mut runtime), original);
        assert!(wb(&mut runtime).take_host_commands().is_empty());
    }
}

#[test]
fn scm_narrow_branch_actions_keep_ellipsis_inside_original_button() {
    check(200., true);
}

#[test]
fn scm_wide_branch_actions_preserve_full_label_and_original_request() {
    check(560., false);
}
