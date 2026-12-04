// FlexBox Auto 模式单元测试

use xor_ui::{Button, ButtonConfig, Component, Dimension, FlexBox, FlexDirection};

#[test]
fn test_vbox_auto_height_with_fixed_children() {
    // 创建一个 VBox，宽度固定 500px，高度 Auto
    let mut vbox = FlexBox::new(Dimension::Fixed(500.0), Dimension::Auto)
        .direction(FlexDirection::Column)
        .gap(10.0);

    // 添加 3 个固定高度的按钮：32px, 40px, 24px
    vbox.add_child(Box::new(
        Button::new(ButtonConfig::new("Button 1")).size(100.0, 32.0),
    ));
    vbox.add_child(Box::new(
        Button::new(ButtonConfig::new("Button 2")).size(100.0, 40.0),
    ));
    vbox.add_child(Box::new(
        Button::new(ButtonConfig::new("Button 3")).size(100.0, 24.0),
    ));

    // 执行布局
    vbox.layout_children();

    // 验证容器高度 = 32 + 10 + 40 + 10 + 24 = 116px
    let bounds = vbox.local_bounds();
    assert_eq!(bounds.width, 500.0, "VBox 宽度应该是 500px");
    assert_eq!(
        bounds.height, 116.0,
        "VBox 高度应该是 116px (32+10+40+10+24)"
    );

    // 验证子组件位置
    assert_eq!(
        vbox.get_child_local_position(0),
        Some((0.0, 0.0)),
        "第一个按钮应该在 (0, 0)"
    );
    assert_eq!(
        vbox.get_child_local_position(1),
        Some((0.0, 42.0)),
        "第二个按钮应该在 (0, 42) = 0 + 32 + 10"
    );
    assert_eq!(
        vbox.get_child_local_position(2),
        Some((0.0, 92.0)),
        "第三个按钮应该在 (0, 92) = 0 + 32 + 10 + 40 + 10"
    );
}

#[test]
fn test_hbox_auto_width_with_fixed_children() {
    // 创建一个 HBox，宽度 Auto，高度固定 50px
    let mut hbox = FlexBox::new(Dimension::Auto, Dimension::Fixed(50.0))
        .direction(FlexDirection::Row)
        .gap(10.0);

    // 添加 3 个固定宽度的按钮：100px, 120px, 80px
    hbox.add_child(Box::new(
        Button::new(ButtonConfig::new("Button 1")).size(100.0, 32.0),
    ));
    hbox.add_child(Box::new(
        Button::new(ButtonConfig::new("Button 2")).size(120.0, 32.0),
    ));
    hbox.add_child(Box::new(
        Button::new(ButtonConfig::new("Button 3")).size(80.0, 32.0),
    ));

    // 执行布局
    hbox.layout_children();

    // 验证容器宽度 = 100 + 10 + 120 + 10 + 80 = 320px
    let bounds = hbox.local_bounds();
    assert_eq!(
        bounds.width, 320.0,
        "HBox 宽度应该是 320px (100+10+120+10+80)"
    );
    assert_eq!(bounds.height, 50.0, "HBox 高度应该是 50px");

    // 验证子组件位置
    assert_eq!(
        hbox.get_child_local_position(0),
        Some((0.0, 9.0)),
        "第一个按钮应该在 (0, 9) - 垂直居中"
    );
    assert_eq!(
        hbox.get_child_local_position(1),
        Some((110.0, 9.0)),
        "第二个按钮应该在 (110, 9) = 0 + 100 + 10"
    );
    assert_eq!(
        hbox.get_child_local_position(2),
        Some((240.0, 9.0)),
        "第三个按钮应该在 (240, 9) = 0 + 100 + 10 + 120 + 10"
    );
}

#[test]
fn test_vbox_auto_with_padding() {
    use xor_ui::Padding;

    // 创建一个 VBox，宽度固定 500px，高度 Auto，带 padding
    let mut vbox = FlexBox::new(Dimension::Fixed(500.0), Dimension::Auto)
        .direction(FlexDirection::Column)
        .gap(10.0)
        .padding(Padding::all(20.0));

    // 添加 2 个固定高度的按钮：32px, 40px
    vbox.add_child(Box::new(
        Button::new(ButtonConfig::new("Button 1")).size(100.0, 32.0),
    ));
    vbox.add_child(Box::new(
        Button::new(ButtonConfig::new("Button 2")).size(100.0, 40.0),
    ));

    // 执行布局
    vbox.layout_children();

    // 验证容器高度 = padding_top(20) + 32 + 10 + 40 + padding_bottom(20) = 122px
    let bounds = vbox.local_bounds();
    assert_eq!(
        bounds.height, 122.0,
        "VBox 高度应该是 122px (20+32+10+40+20)"
    );

    // 验证子组件位置（考虑 padding）
    assert_eq!(
        vbox.get_child_local_position(0),
        Some((20.0, 20.0)),
        "第一个按钮应该在 (20, 20)"
    );
    assert_eq!(
        vbox.get_child_local_position(1),
        Some((20.0, 62.0)),
        "第二个按钮应该在 (20, 62) = 20 + 32 + 10"
    );
}

#[test]
fn test_nested_vbox_auto() {
    // 创建外层 VBox：宽度 600px，高度 Auto
    let mut outer_vbox = FlexBox::new(Dimension::Fixed(600.0), Dimension::Auto)
        .direction(FlexDirection::Column)
        .gap(20.0);

    // 创建内层 VBox：宽度 100%，高度 Auto
    let mut inner_vbox = FlexBox::new(Dimension::Percent(100.0), Dimension::Auto)
        .direction(FlexDirection::Column)
        .gap(10.0);

    // 向内层添加按钮
    inner_vbox.add_child(Box::new(
        Button::new(ButtonConfig::new("Button 1")).size(100.0, 32.0),
    ));
    inner_vbox.add_child(Box::new(
        Button::new(ButtonConfig::new("Button 2")).size(100.0, 40.0),
    ));

    // 将内层 VBox 添加到外层
    outer_vbox.add_child(Box::new(inner_vbox));

    // 添加另一个按钮到外层
    outer_vbox.add_child(Box::new(
        Button::new(ButtonConfig::new("Button 3")).size(100.0, 24.0),
    ));

    // 执行布局
    outer_vbox.layout_children();

    // 验证外层容器高度 = 内层高度(32+10+40=82) + 20 + 24 = 126px
    let bounds = outer_vbox.local_bounds();
    assert_eq!(bounds.height, 126.0, "外层 VBox 高度应该是 126px");
}

#[test]
fn test_vbox_auto_no_children() {
    // 创建一个空的 VBox
    let mut vbox =
        FlexBox::new(Dimension::Fixed(500.0), Dimension::Auto).direction(FlexDirection::Column);

    // 执行布局
    vbox.layout_children();

    // 验证容器高度为 0
    let bounds = vbox.local_bounds();
    assert_eq!(bounds.height, 0.0, "空 VBox 高度应该是 0px");
}
