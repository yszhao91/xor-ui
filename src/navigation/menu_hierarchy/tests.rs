use super::*;

#[test]
fn builds_and_hits_a_cascading_submenu() {
    let root = MenuItem::new("constraints", "约束")
        .children(vec![MenuItem::new("direction", "方向").children(vec![
            MenuItem::new("sketch/constraint/horizontal", "水平"),
        ])]);
    let panels = build_panels(
        MenuMode::Horizontal,
        Rect::new(0.0, 0.0, 54.0, 32.0),
        &root,
        &["direction".to_string()],
        PanelLayout {
            width: 184.0,
            viewport: None,
            scroll_offsets: &[],
        },
    );

    assert_eq!(panels.len(), 2);
    let hit = hit_test(&panels, Point::new(190.0, 50.0)).expect("应命中子菜单叶子");
    assert_eq!(hit.item.key, "sketch/constraint/horizontal");
    assert_eq!(
        command_key(&root.key, &hit.parent_path, &hit.item.key),
        "sketch/constraint/horizontal"
    );
}
