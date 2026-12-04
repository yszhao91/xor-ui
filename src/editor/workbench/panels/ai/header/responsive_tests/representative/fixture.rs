//! 使用原默认角色树与真实More菜单移动同一Chat；只从实际树读矩形。
use super::super::fixture::{bounds_for, click, model, root};
use super::cases::Case;
use crate::editor::workbench::{
    EditorWorkbench, EditorWorkbenchLayoutProfile, EditorWorkbenchProfile,
    workspace::view_regions::ViewRegion,
};
use crate::{ComponentId, Point, Rect, Theme, UIRenderContext, UiEvent, UiRuntime};
pub(super) const KEY: &str = "chat:visual-representative";
pub(super) const WINDOW: (u32, u32) = (1200, 760);
pub(super) struct ThemeReset;
impl Drop for ThemeReset {
    fn drop(&mut self) {
        crate::reset_theme();
    }
}
pub(super) fn theme(case: Case) -> Theme {
    if case.dark {
        crate::editor_dark_theme()
    } else {
        crate::editor_light_theme()
    }
}
pub(super) fn identity(runtime: &mut UiRuntime) -> (ComponentId, ComponentId, ComponentId) {
    let tab = root(runtime).panel_tab_instance(KEY).expect("原Tab实例");
    root(runtime).read_state(|state| {
        let view = &state.chat_editors[KEY];
        (tab, view.input.id(), view.transcript.edit_target_id())
    })
}
pub(super) fn side_identity(runtime: &mut UiRuntime) -> (ComponentId, ComponentId) {
    root(runtime).read_state(|s| (s.ai_input.id(), s.ai_transcript.edit_target_id()))
}
pub(super) fn fixture(case: Case) -> (UiRuntime, UIRenderContext, ThemeReset) {
    let current_theme = theme(case);
    crate::set_theme(current_theme.clone());
    let reset = ThemeReset;
    let inset = crate::editor::workbench::DOCK_CONTENT_INSET * 2.;
    let gap = crate::core::dock::DOCK_SPLIT_GAP;
    let dock_width = WINDOW.0 as f32 - 48.;
    let left = if case.region == ViewRegion::PrimarySidebar {
        case.width + inset
    } else {
        176. + inset
    };
    let right = if case.region == ViewRegion::SecondarySidebar {
        case.width + inset
    } else if case.region == ViewRegion::Editor {
        dock_width - left - (case.width + inset) - gap * 2.
    } else {
        288.
    };
    assert!(left > 0. && right > 0.);
    let mut workbench = EditorWorkbench::new_with_profile(
        WINDOW.0 as f32,
        WINDOW.1 as f32,
        EditorWorkbenchProfile {
            compact_shell: true,
            sidebar_panel_keys: &["explorer", "hierarchy", "tools", "ai_assistant"],
            layout: EditorWorkbenchLayoutProfile {
                sidebar_function_tabs: true,
                start_bottom_panel_open: false,
                hierarchy_min_width: left,
                hierarchy_max_width: left,
                hierarchy_min_ratio: 0.01,
                hierarchy_max_ratio: 0.95,
                inspector_min_width: right,
                inspector_max_width: right,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    workbench.enable_project_browser("AI三容器代表验收");
    assert!(
        (workbench.dock_bounds().width - dock_width).abs() < 0.02,
        "原Profile逻辑画幅资格"
    );
    let mut side = model();
    side.conversation_id = "side-original".into();
    side.draft = "侧栏原草稿".into();
    workbench.set_ai_model(side);
    workbench.open_chat_editor(KEY, model());
    let mut runtime = UiRuntime::new(workbench);
    runtime.dispatch_event(&UiEvent::Window(crate::WindowEvent::ScaleFactorChanged {
        scale_factor: case.scale as f64,
    }));
    let mut ctx = UIRenderContext::new_headless(WINDOW.0, WINDOW.1, current_theme);
    runtime.render(&mut ctx);
    let original = identity(&mut runtime);
    let side_original = side_identity(&mut runtime);
    if case.region != ViewRegion::Editor {
        let more = super::super::super::super::geometry::more_rect(bounds_for(&mut runtime, KEY));
        click(&mut runtime, more);
        assert!(root(&mut runtime).context_menu.is_open());
        let action = if case.region == ViewRegion::PrimarySidebar {
            "chat/move_left"
        } else {
            "chat/move_right"
        };
        let command = {
            let wb = root(&mut runtime);
            let item = wb
                .context_menu
                .items
                .iter()
                .find(|item| item.key == action)
                .unwrap();
            assert!(!item.disabled, "真实目标容器必须存在");
            item.command.clone().expect("原菜单带原source资格")
        };
        let target = root(&mut runtime)
            .context_menu
            .command_rect(&command)
            .unwrap();
        click(&mut runtime, target);
        runtime.render(&mut ctx);
    }
    assert_eq!(root(&mut runtime).view_region(KEY), case.region);
    assert_eq!(identity(&mut runtime), original);
    assert_eq!(side_identity(&mut runtime), side_original);
    let panel = bounds_for(&mut runtime, KEY);
    assert!(
        (panel.width - case.width).abs() < 0.02,
        "真实几何资格 {}: {:?}",
        case.id,
        panel
    );
    assert!(panel.height > 500. && panel.x >= 0. && panel.right() <= WINDOW.0 as f32);
    assert_eq!(
        root(&mut runtime)
            .all_panels()
            .iter()
            .filter(|tab| tab.key == KEY)
            .count(),
        1
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
    (runtime, ctx, reset)
}
pub(super) fn hover(runtime: &mut UiRuntime, rect: Rect) {
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        rect.x + rect.width / 2.,
        rect.y + rect.height / 2.,
    )));
}
