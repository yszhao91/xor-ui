//! 高DPI右下角长中文快捷键及窄Sidebar最右组提示沿原Tooltip避让。
use super::*;
use crate::{EventCtx, KeyCode, RenderLayer, Theme};
fn assert_popup(ctx: &UIRenderContext) {
    let mut vertices = 0;
    for segment in ctx
        .ordered_render_segments()
        .into_iter()
        .filter(|segment| segment.z_index == RenderLayer::TOOLTIP.z_index())
    {
        for index in
            &ctx.shape_renderer.indices[segment.shape.start as usize..segment.shape.end as usize]
        {
            let position = ctx.shape_renderer.vertices[*index as usize].position;
            assert!(
                position[0] >= -0.01
                    && position[0] <= 600.01
                    && position[1] >= -0.01
                    && position[1] <= 560.01,
                "气泡必须留在真实逻辑窗口内：{position:?}"
            );
            vertices += 1;
        }
    }
    assert!(vertices > 0, "原Tooltip层必须有真实GPU几何");
}
pub(super) fn capture(
    output: &str,
    name: &str,
    scale: f32,
    theme: Theme,
    device: &Arc<wgpu::Device>,
    queue: &Arc<wgpu::Queue>,
) {
    let mut value = toolbar(100.0);
    let height = value.content_height();
    value.transform.set_position(496.0, 556.0 - height);
    value.size.1 = height;
    value.config.show_tooltips = true;
    value.update_transform(&Transform2D::identity());
    let rect = value
        .transform
        .local_rect_to_world(value.item_rect("redo").unwrap());
    let point = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
    let mut runtime = UiRuntime::new(value);
    let mut ctx = UIRenderContext::new_with_scale_factor(
        600,
        560,
        scale,
        theme,
        device.clone(),
        queue.clone(),
    )
    .unwrap();
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    let pixels = frame(&mut runtime, &mut ctx, device, queue);
    assert_popup(&ctx);
    save(
        output,
        &format!("tool-groups-{name}-right-bottom-long-tooltip.png"),
        &ctx,
        &pixels,
    );
    // 同一实际Sidebar组件：先渲染完成原正文变换，再读取原Toolbar最右组按钮矩形。
    let mut shelf = CommandShelf::default();
    shelf.set_items(tools());
    shelf.set_bounds(Rect::new(392.0, 0.0, 200.0, 560.0));
    shelf.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(shelf);
    let _ = frame(&mut runtime, &mut ctx, device, queue);
    let mut point = None;
    runtime.root_mut().visit_children_mut(&mut |child| {
        if let Some(toolbar) = child.as_any_mut().downcast_mut::<Toolbar>()
            && let Some(rect) = toolbar.item_rect("redo")
        {
            let rect = toolbar.transform.local_rect_to_world(rect);
            point = Some(Point::new(
                rect.x + rect.width * 0.5,
                rect.y + rect.height * 0.5,
            ));
        }
    });
    runtime.dispatch_event(&UiEvent::pointer_move(point.unwrap()));
    let pixels = frame(&mut runtime, &mut ctx, device, queue);
    assert_popup(&ctx);
    save(
        output,
        &format!("tool-shelf-{name}-right-edge-long-tooltip.png"),
        &ctx,
        &pixels,
    );
    runtime.dispatch_event(&UiEvent::pointer_click(point.unwrap()));
    assert!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<CommandShelf>()
            .unwrap()
            .take_invoked_action()
            .is_none(),
        "disabled长提示不能执行"
    );
    // 清理覆盖层/离开也沿原生命周期，不保留第二套定位状态。
    runtime
        .root_mut()
        .clear_hover_state(&mut EventCtx::default());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
}
