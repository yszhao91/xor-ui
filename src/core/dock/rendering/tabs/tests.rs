//! 窄面板中的图标、标签和关闭按钮不能超出相同的交互布局。
use super::*;

#[test]
fn narrow_tab_geometry_fits_all_actions_in_the_panel() {
    let tabs = [
        PanelTab::new("project", "项目").with_icon("folder"),
        PanelTab::new("console", "控制台").with_icon("console"),
        PanelTab::new("output_log", "输出日志").with_icon("output-log"),
        PanelTab::new("assistant", "AI 助手").with_icon("assistant"),
    ];
    let panel = Rect::new(100.0, 200.0, 354.0, 300.0);
    let layouts = DockLayout::tab_layouts(&tabs, panel, false);
    assert_eq!(layouts.len(), 4);
    for layout in layouts {
        assert!(layout.tab_rect.x >= panel.x);
        assert!(layout.tab_rect.right() <= panel.right());
        let close = layout.close_rect.unwrap();
        assert!(close.x >= layout.tab_rect.x + 26.0);
        assert!(close.right() <= layout.tab_rect.right());
    }
}

#[test]
fn fitted_titles_keep_utf8_characters_and_have_a_visible_ellipsis() {
    let ctx = UIRenderContext::new_headless(400, 100, crate::Theme::light());
    let title = DockLayout::fitted_tab_label(&ctx, "输出日志", 32.0);
    assert!(title.ends_with('…'));
    assert!(ctx.measure_text(&title, 13.0) <= 32.0);
}
