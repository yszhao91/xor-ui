//! 原Dock标题提示的真实形状几何；逻辑窗口与DPI分开，不以截图裁剪掩盖越界。
use super::*;
use crate::core::Transform2D;

fn source(rect: Rect, offset: Point) -> DockLayout {
    let mut dock = DockLayout::new(rect)
        .with_root(DockNode::new_panel(
            "panel".into(),
            PanelTab::new("terminal", "终端"),
        ))
        .with_tab_presentation_policy(|_| DockTabPresentation::Panel);
    dock.set_header_actions(|_| {
        vec![
            DockHeaderAction {
                command: "terminal/new",
                icon: "codicon:add",
                tooltip: "新建PowerShell终端",
                source_token: None,
            },
            DockHeaderAction {
                command: "terminal/close",
                icon: "codicon:trash",
                tooltip: "终止当前终端",
                source_token: None,
            },
        ]
    });
    dock.transform.set_position(offset.x, offset.y);
    dock.update_transform(&Transform2D::identity());
    dock.layout();
    dock
}

#[test]
fn dock_header_tooltip_uses_real_anchor_and_stays_inside_logical_window_at_every_dpi() {
    for theme in [crate::editor_light_theme(), crate::editor_dark_theme()] {
        for scale in [1., 1.25, 1.5, 2.] {
            for (bounds, offset) in [
                (Rect::new(24., 24., 640., 160.), Point::new(0., 0.)),
                (Rect::new(24., 24., 640., 160.), Point::new(32., 8.)),
                (Rect::new(0., 24., 180., 160.), Point::new(0., 0.)),
                (Rect::new(24., 160., 640., 40.), Point::new(0., 0.)),
            ] {
                let mut dock = source(bounds, offset);
                let mut ctx =
                    UIRenderContext::new_headless_with_scale_factor(700, 220, scale, theme.clone());
                for index in 0..4 {
                    ctx.clear();
                    // 与原Component::render中的父/Dock平移相同，仅隔离标题提示形状。
                    ctx.set_transform(dock.transform.world_transform);
                    dock.header_hovered = Some(("panel".into(), index));
                    dock.render_header_tooltip(&mut ctx);
                    let shapes = ctx.shape_renderer.debug_fill_rects();
                    let mut fill = ctx.theme.colors.bg_popover;
                    fill[3] = 1.0;
                    let bodies = shapes
                        .iter()
                        .filter(|s| s.color == fill)
                        .collect::<Vec<_>>();
                    assert_eq!(
                        bodies.len(),
                        1,
                        "真实正文只登记一个矩形；三角不能伪报成矩形"
                    );
                    let count = ctx.shape_renderer.geometry_counts().1 as u32;
                    assert!(count >= 15, "正文后必须有真实三角与两条内部边带");
                    let triangle = ctx
                        .shape_renderer
                        .indexed_positions_for_test(count - 15..count - 12)
                        .collect::<Vec<_>>();
                    let colors = ctx
                        .shape_renderer
                        .indexed_colors_for_test(count - 15..count - 12)
                        .collect::<Vec<_>>();
                    assert_eq!(colors, vec![fill; 3], "第二个原主题填充必须是实际三角");
                    let area = (triangle[1][0] - triangle[0][0])
                        * (triangle[2][1] - triangle[0][1])
                        - (triangle[1][1] - triangle[0][1]) * (triangle[2][0] - triangle[0][0]);
                    assert!(area > 0., "箭头必须有独立的真实正面积，不能以正文顶点代替");
                    let body = bodies[0].rect;
                    assert!(!body.contains(Point::new(triangle[0][0], triangle[0][1])));
                    assert!(
                        triangle[1..]
                            .iter()
                            .all(|p| body.contains(Point::new(p[0], p[1])))
                    );
                    assert_eq!(
                        bodies.len() + usize::from(colors == vec![fill; 3]),
                        2,
                        "必须实际生成正文与三角两个原主题填充"
                    );
                    assert_eq!(
                        ctx.shape_renderer
                            .indexed_colors_for_test(count - 12..count)
                            .collect::<Vec<_>>(),
                        vec![ctx.theme.colors.border; 12]
                    );
                    // 覆盖所有真实填充/边框索引，不能只看矩形debug记录而漏过斜边外扩。
                    for point in ctx.shape_renderer.indexed_positions_for_test(0..count) {
                        assert!(point[0] >= -0.01 && point[1] >= -0.01, "{point:?}");
                        assert!(
                            point[0] <= 700.01 && point[1] <= 220.01,
                            "scale={scale} index={index} offset={offset:?} 提示被窗口裁断：{point:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn dock_header_tooltip_is_anchored_to_button_instead_of_default_hidden_trigger_size() {
    let mut dock = source(Rect::new(24., 24., 640., 160.), Point::new(0., 0.));
    dock.header_hovered = Some(("panel".into(), 0));
    let mut ctx = UIRenderContext::new_headless(700, 220, crate::editor_light_theme());
    dock.render_header_tooltip(&mut ctx);
    let popup = ctx
        .shape_renderer
        .debug_fill_rects()
        .iter()
        .max_by(|left, right| {
            (left.rect.width * left.rect.height).total_cmp(&(right.rect.width * right.rect.height))
        })
        .unwrap()
        .rect;
    // 真实按钮28..54，原Tooltip的8px间距使正文从62开始；旧默认触发区会落到98。
    assert!((popup.y - 62.).abs() < 0.01, "实际正文位置：{popup:?}");
    assert!(popup.width > 100., "不能靠裁小长提示隐藏溢出");
    assert!(popup.right() <= 688.01, "须保留原Tooltip窗口边距");
}
