//! 常驻操控与菜单复用同一动作，显式领域工具组仍优先。
use super::*;
use crate::{SceneToolMode, SemanticIcon, ToolbarButtonSpec, ToolbarGroupStyle as Style};

const TOOLS: [ToolbarButtonSpec; 2] = [
    ToolbarButtonSpec {
        key: "move",
        label: "规格移动",
        tooltip_key: "规格说明",
        command_key: None,
        icon: SemanticIcon::Move3D,
        width: 60.0,
        tool: Some(SceneToolMode::Move),
    },
    ToolbarButtonSpec {
        key: "rect",
        label: "规格矩形",
        tooltip_key: "规格说明",
        command_key: None,
        icon: SemanticIcon::Rectangle,
        width: 60.0,
        tool: Some(SceneToolMode::Rect),
    },
];

fn resolve(command: &str) -> Option<SceneToolMode> {
    match command {
        "scene/tool_move" => Some(SceneToolMode::Move),
        "draw/rectangle" => Some(SceneToolMode::Rect),
        _ => None,
    }
}

fn menus() -> Vec<MenuItem> {
    vec![MenuItem::new("tools", "工具").children(vec![
        MenuItem::new("scene/tool_move", "菜单移动")
            .icon(SemanticIcon::Move3D)
            .shortcut("M")
            .disabled(true),
        MenuItem::new("draw/rectangle", "菜单矩形").icon(SemanticIcon::Rectangle),
    ])]
}

fn fixture() -> EditorWorkbench {
    let mut workbench = EditorWorkbench::new_with_profile(
        1440.0,
        900.0,
        EditorWorkbenchProfile {
            menu_factory: Some(menus),
            tool_shelf_menu_keys: &["tools"],
            toolbar_wide: &TOOLS,
            interaction: crate::EditorWorkbenchInteractionProfile {
                menu_tool_resolver: Some(resolve),
                ..Default::default()
            },
            layout: EditorWorkbenchLayoutProfile {
                show_tool_shelf: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    assert!(workbench.activate_panel_tab("tools"));
    workbench.synchronize_toolbar_model();
    workbench.update_transform(&crate::Transform2D::identity());
    workbench.layout();
    workbench.render(&mut crate::UIRenderContext::new_headless(
        1440,
        900,
        crate::Theme::light(),
    ));
    workbench
}

#[test]
fn duplicate_menu_manipulator_keeps_one_route_and_compact_group_without_relabeling() {
    let mut workbench = fixture();
    let mut checked = 0;
    workbench.visit_children_mut(&mut |child| {
        let Some(shelf) = child.as_any_mut().downcast_mut::<crate::CommandShelf>() else {
            return;
        };
        checked += 1;
        let items = shelf.items();
        assert_eq!(items.len(), 2);
        assert!(
            !items
                .iter()
                .any(|item| item.action_id.starts_with("shelf/toolbar/"))
        );
        let movement = items
            .iter()
            .find(|item| item.action_id == "scene/tool_move")
            .unwrap();
        assert_eq!(movement.label, "菜单移动");
        assert_eq!(movement.shortcut.as_deref(), Some("M"));
        assert_eq!(movement.icon, Some(SemanticIcon::Move3D));
        assert!(movement.disabled);
        assert_eq!(movement.group_id.as_deref(), Some("workbench.common"));
        assert_eq!(movement.group_style, Style::IconsOnly);
        let rectangle = items
            .iter()
            .find(|item| item.action_id == "draw/rectangle")
            .unwrap();
        assert_eq!(rectangle.group_id.as_deref(), Some("menu:tools"));
        assert_eq!(rectangle.group_style, Style::IconAndText);
        shelf.visit_children_mut(&mut |child| {
            if let Some(toolbar) = child.as_any_mut().downcast_mut::<crate::Toolbar>() {
                let rect = toolbar.item_rect("scene/tool_move").unwrap();
                assert_eq!([rect.width, rect.height], [28.0, 28.0]);
                assert!(toolbar.item_rect("draw/rectangle").unwrap().width > 28.0);
            }
        });
    });
    assert_eq!(checked, 1, "必须读取真实可见Shelf正文");
    assert!(workbench.take_host_commands().is_empty());
}

#[test]
fn explicit_domain_group_overrides_common_default_after_menu_deduplication() {
    let mut workbench = fixture();
    let id = SceneEditModeId::new("domain");
    workbench.register_scene_edit_mode(
        SceneEditModeDescriptor::new(id.clone(), "领域", SemanticIcon::DirectModel).tools([
            SceneEditToolDescriptor::new(
                "domain_move",
                "领域移动",
                "scene/tool_move",
                SemanticIcon::Move3D,
            )
            .tooltip("领域移动说明")
            .tool_group("domain.transform", "领域变换", Style::IconAndText),
        ]),
    );
    assert!(workbench.enter_scene_edit_mode(id));
    workbench.synchronize_toolbar_model();
    let groups = workbench.tool_groups();
    assert!(
        groups
            .iter()
            .any(|g| g.id == "domain.transform" && g.style == Style::IconAndText)
    );
    assert!(!groups.iter().any(|g| g.id == "workbench.common"));
    workbench.read_state(|state| {
        let movement = state
            .command_shelf
            .items()
            .iter()
            .find(|item| item.action_id == "scene/tool_move")
            .unwrap();
        assert_eq!(movement.label, "菜单移动");
        assert_eq!(movement.tooltip_text(), "领域移动说明");
        assert!(movement.disabled);
    });
    assert!(workbench.take_host_commands().is_empty());
}
