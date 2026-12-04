//! 实际Workbench/Runtime承载同一Toolbar；领域真实目录由CAD测试单独绑定。
use super::*;
use crate::{EditorMenuItemState, Theme, UiRuntime};

mod input;

const LINE: &str = "ribbon/command/direct/line";
const OFFSET: &str = "ribbon/command/direct/offset";

fn fixture() -> EditorWorkbench {
    let profile = EditorWorkbenchProfile {
        compact_shell: true,
        ..Default::default()
    };
    let mut w = EditorWorkbench::new_with_profile(1600.0, 900.0, profile);
    let mode = SceneEditModeId::new("fixture.direct");
    let specs = [
        (
            "select",
            "选择",
            "scene/tool_select",
            "selection",
            SemanticIcon::Pointer,
        ),
        (
            "move",
            "移动",
            "scene/tool_move",
            "transform",
            SemanticIcon::Move3D,
        ),
        ("line", "线段", "direct/line", "drawing", SemanticIcon::Line),
        (
            "circle",
            "圆面",
            "direct/circle",
            "drawing",
            SemanticIcon::Circle,
        ),
        (
            "push",
            "推拉",
            "modeling/face_offset",
            "faces",
            SemanticIcon::PushPull,
        ),
        (
            "erase",
            "橡皮",
            "direct/eraser",
            "faces",
            SemanticIcon::Eraser,
        ),
        (
            "offset",
            "偏移",
            "direct/offset",
            "geometry",
            SemanticIcon::Offset,
        ),
    ];
    let tools = specs.iter().map(|&(key, label, command, group, icon)| {
        SceneEditToolDescriptor::new(key, label, command, icon)
            .tool_group(group, group, ToolbarGroupStyle::IconsOnly)
            .tooltip(if command == "direct/offset" {
                "偏移 · 待实现：没有作者事务"
            } else {
                label
            })
    });
    w.register_scene_edit_mode(
        SceneEditModeDescriptor::new(mode.clone(), "直接建模", SemanticIcon::Mesh)
            .capabilities([
                SceneEditCapability::VIEWPORT_TOOLBAR,
                SceneEditCapability::HIDE_VIEW_MODE_CONTROLS,
            ])
            .toolbar_keys(specs.iter().map(|s| s.0))
            .tools(tools),
    );
    assert!(w.enter_scene_edit_mode(mode));
    w.set_menu_item_states(
        specs
            .iter()
            .map(|s| EditorMenuItemState {
                command: s.2.into(),
                disabled: s.2 == "direct/offset",
                checked: s.2 == "direct/line",
            })
            .collect(),
    );
    w.update_transform(&Transform2D::identity());
    w.layout();
    w
}

fn root(rt: &mut UiRuntime) -> &mut EditorWorkbench {
    rt.root_mut().as_any_mut().downcast_mut().unwrap()
}

fn center(w: &EditorWorkbench, key: &str) -> Point {
    let rect = w.toolbar_item_rect(key).unwrap();
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}

fn assert_geometry(w: &EditorWorkbench) {
    let available = w.document_toolbar_rect().unwrap();
    assert_eq!(available.height, 46.0);
    assert_eq!(w.presented_toolbar_rect(), available);
    assert_eq!(
        w.toolbar_rect(),
        layout::toolbar_rect(w.size, &w.profile),
        "原shell几何合同不随文档投影改变"
    );
    assert_eq!(
        w.sidebar_rect().y,
        w.toolbar_rect().bottom() + w.workspace_tab_height()
    );
    assert_eq!(w.toolbar.config.icon_size, 16.0);
    let fonts = crate::core::FontSystem::shared().unwrap();
    for (i, rect) in w.toolbar.layout_items() {
        let item = &w.toolbar.items[i];
        assert!(
            rect.x >= 0.0 && rect.right() <= available.width + 0.01,
            "{}",
            item.key
        );
        assert!(rect.bottom() <= available.height);
        if item.kind == ToolbarItemKind::GroupLabel {
            assert!(rect.width >= fonts.shape_text(&item.label, 10.0).width + 7.99);
            assert!(rect.y >= 31.0);
        } else if item.kind != ToolbarItemKind::Separator {
            assert_eq!((rect.width, rect.height), (28.0, 28.0));
        }
    }
    let scene = w
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "scene")
        .unwrap()
        .1;
    let viewport =
        w.read_state(|s| panels::scene_viewport_rect(EditorWorkbench::dock_content_rect(scene), s));
    assert_eq!(viewport.y, available.bottom());
    assert!(w.toolbar.items.iter().any(|i| i.key == "window/show/tools"));
    assert!(
        w.toolbar
            .items
            .iter()
            .all(|i| !i.key.starts_with("edit_mode/"))
    );
}

#[test]
fn compact_document_toolbar_uses_registry_states_and_reserves_the_real_canvas() {
    let mut w = fixture();
    assert_geometry(&w);
    assert!(
        w.toolbar
            .items
            .iter()
            .find(|i| i.key == LINE)
            .unwrap()
            .active
    );
    let offset = w.toolbar.items.iter().find(|i| i.key == OFFSET).unwrap();
    assert!(offset.disabled);
    assert!(offset.tooltip_text().contains("待实现"));
    let before = w.read_state(|s| s.command_shelf.items().to_vec());
    let complete = w.toolbar.items.clone();
    let required = Toolbar::measure_width(&complete, &w.toolbar.config).unwrap();
    let actions = |items: &[ToolbarItem]| {
        items
            .iter()
            .filter(|item| item.kind == ToolbarItemKind::Button)
            .map(|item| item.key.clone())
            .collect::<std::collections::BTreeSet<_>>()
    };
    let wide_actions = actions(&complete);
    // 窗口宽不等于中央Dock宽；只在原字体预算证明已溢出后验收收起行为。
    w.set_size(320.0, 640.0);
    w.layout();
    assert_geometry(&w);
    let available = w.document_toolbar_rect().unwrap().width;
    assert!(
        available < required,
        "本夹具须真正触发溢出：available={available}, required={required}"
    );
    let narrow_actions = actions(&w.toolbar.items);
    assert!(narrow_actions.is_subset(&wide_actions));
    assert!(
        narrow_actions.len() < wide_actions.len(),
        "不能仅删标题冒充工具收起"
    );
    assert_eq!(w.read_state(|s| s.command_shelf.items().to_vec()), before);
    w.set_size(1600.0, 900.0);
    w.layout();
    assert_geometry(&w);
    assert_eq!(
        w.toolbar.items, complete,
        "回宽完整动作、图标、资格、提示与组均恢复"
    );
    assert_eq!(w.read_state(|s| s.command_shelf.items().to_vec()), before);
}

#[test]
fn compact_toolbar_is_an_opt_in_and_leaving_restores_the_original_viewport() {
    let mut w = fixture();
    let band = w.document_toolbar_rect().unwrap();
    assert!(w.exit_scene_edit_mode());
    w.layout();
    assert!(w.document_toolbar_rect().is_none());
    assert!(w.toolbar.items.is_empty());
    assert_eq!(w.toolbar_rect().height, 0.0);
    assert!(!w.read_state(panels::document_toolbar_visible));
    assert!(band.height > 0.0);
}
