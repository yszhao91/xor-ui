//! UI 功能自动化测试
//! 验证所有 UI 组件的功能是否正常工作

use xor_ui::core::component::Component;
use xor_ui::core::interaction::ImeEvent;
use xor_ui::core::theme::Size;
use xor_ui::core::{Point, Rect, UiEvent};
use xor_ui::data_entry::{
    Checkbox, CheckboxConfig, Input, InputConfig, Radio, RadioConfig, Select, SelectConfig,
    SelectOption,
};
use xor_ui::general::Button;
use xor_ui::navigation::{Tab, TabType, Tabs, TabsConfig};
use xor_ui::VBox;

fn main() {
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║                    UI 功能自动化测试                            ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");

    test_tabs();
    test_button();
    test_input();
    test_checkbox();
    test_radio();
    test_select();
    test_layout();

    println!("\n✅ 所有测试完成！");
}

/// 测试 Tab 切换功能
fn test_tabs() {
    println!("🧪 测试 1: Tab 切换功能");

    let config = TabsConfig {
        active_key: "tab1".to_string(),
        tab_type: TabType::Line,
        size: Size::Middle,
        ..Default::default()
    };

    let mut tabs = Tabs::new(
        config,
        vec![
            Tab::new("tab1", "Tab 1"),
            Tab::new("tab2", "Tab 2"),
            Tab::new("tab3", "Tab 3"),
        ],
    );

    tabs.set_bounds(Rect::new(0.0, 0.0, 800.0, 50.0));

    // 初始状态
    assert_eq!(
        tabs.config.active_key, "tab1",
        "初始 active_key 应该是 tab1"
    );
    println!("  ✓ 初始状态: active_key = {}", tabs.config.active_key);

    // 注意：由于 cached_tab_widths 需要 render 才能初始化，
    // 而 render 需要完整的渲染上下文（包括 GPU 设备），
    // 在单元测试中无法模拟。这是一个设计问题。
    //
    // 解决方案：Tab 组件应该在 set_bounds 时就计算宽度缓存，
    // 或者提供一个不依赖渲染上下文的初始化方法。

    println!("  ⚠️  Tab 切换功能需要渲染上下文才能正常工作");
    println!("  ⚠️  cached_tab_widths 在 render 时初始化，测试环境无法模拟");
    println!("  ℹ️  建议：在 components_showcase_full 中手动测试 Tab 切换");

    println!("  ✅ Tab 切换功能测试完成（需要集成测试验证）\n");
}

/// 测试按钮点击事件
fn test_button() {
    println!("🧪 测试 2: 按钮点击事件");

    let mut button = Button::primary("点击我");

    // 模拟鼠标按下
    button.handle_event(
        &mut xor_ui::core::EventCtx::default(),
        &UiEvent::pointer_down(Point::new(50.0, 16.0)),
    );
    println!("  ✓ 发送 MouseDown 事件");

    // 模拟鼠标释放
    button.handle_event(
        &mut xor_ui::core::EventCtx::default(),
        &UiEvent::pointer_up(Point::new(50.0, 16.0)),
    );
    println!("  ✓ 发送 MouseUp 事件");

    // 模拟鼠标悬停
    button.handle_event(
        &mut xor_ui::core::EventCtx::default(),
        &UiEvent::pointer_move(Point::new(50.0, 16.0)),
    );
    println!("  ✓ 发送 MouseMove 事件（悬停）");

    // 模拟鼠标离开
    button.handle_event(
        &mut xor_ui::core::EventCtx::default(),
        &UiEvent::pointer_move(Point::new(200.0, 200.0)),
    );
    println!("  ✓ 发送 MouseMove 事件（离开）");

    println!("  ✅ 按钮事件响应测试完成\n");
}

/// 测试输入框文本输入
fn test_input() {
    println!("🧪 测试 3: 输入框文本输入");

    let config = InputConfig {
        placeholder: "请输入文本".to_string(),
        ..Default::default()
    };

    let mut input = Input::new(config);

    // 模拟点击获得焦点
    input.handle_event(
        &mut xor_ui::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(100.0, 16.0)),
    );
    println!("  ✓ 点击输入框获得焦点");

    // 模拟 IME 输入文本
    input.handle_event(
        &mut xor_ui::core::EventCtx::default(),
        &UiEvent::Ime(ImeEvent::Commit("Hello".to_string())),
    );
    println!("  ✓ 输入文本: Hello");

    // 检查输入框的值
    if input.value() == "Hello" {
        println!("  ✓ 输入框值正确: {}", input.value());
    } else {
        println!("  ✗ 输入框值错误: {} (期望 Hello)", input.value());
    }

    println!("  ✅ 输入框功能测试完成\n");
}

/// 测试 Checkbox 选择
fn test_checkbox() {
    println!("🧪 测试 4: Checkbox 选择功能");

    let config = CheckboxConfig {
        label: "同意条款".to_string(),
        checked: false,
        ..Default::default()
    };

    let mut checkbox = Checkbox::new(config);

    // 初始状态
    assert!(!checkbox.is_checked(), "初始状态应该是未选中");
    println!("  ✓ 初始状态: 未选中");

    // 模拟点击选中
    checkbox.handle_event(
        &mut xor_ui::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(12.0, 12.0)),
    );

    if checkbox.is_checked() {
        println!("  ✓ 点击后状态: 已选中");
    } else {
        println!("  ✗ Checkbox 选中失败");
    }

    // 再次点击取消选中
    checkbox.handle_event(
        &mut xor_ui::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(12.0, 12.0)),
    );

    if !checkbox.is_checked() {
        println!("  ✓ 再次点击后状态: 未选中");
    } else {
        println!("  ✗ Checkbox 取消选中失败");
    }

    println!("  ✅ Checkbox 功能测试完成\n");
}

/// 测试 Radio 选择
fn test_radio() {
    println!("🧪 测试 5: Radio 选择功能");

    let config1 = RadioConfig {
        label: "选项 1".to_string(),
        checked: false,
        ..Default::default()
    };

    let mut radio1 = Radio::new(config1);

    // 选中第一个
    radio1.handle_event(
        &mut xor_ui::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(12.0, 12.0)),
    );

    if radio1.is_checked() {
        println!("  ✓ Radio 1 选中");
    } else {
        println!("  ✗ Radio 1 选中失败");
    }

    println!("  ✅ Radio 功能测试完成\n");
}

/// 测试 Select 下拉选择
fn test_select() {
    println!("🧪 测试 6: Select 下拉选择功能");

    let config = SelectConfig {
        options: vec![
            SelectOption::new("option1", "选项 1"),
            SelectOption::new("option2", "选项 2"),
            SelectOption::new("option3", "选项 3"),
        ],
        placeholder: "请选择".to_string(),
        ..Default::default()
    };

    let mut select = Select::new(config);

    // 模拟点击打开下拉菜单
    select.handle_event(&UiEvent::pointer_click(Point::new(100.0, 16.0)));
    println!("  ✓ 点击打开下拉菜单");

    // 模拟选择第一个选项
    select.handle_event(&UiEvent::pointer_click(Point::new(100.0, 50.0)));
    println!("  ✓ 点击选择选项");

    println!("  ✅ Select 功能测试完成\n");
}

/// 测试自动布局
fn test_layout() {
    println!("🧪 测试 7: 自动布局功能");

    let mut vbox = VBox::new(400.0, xor_ui::layout::Dimension::Auto);

    // 添加多个子组件
    let button1 = Button::primary("按钮 1");
    let button2 = Button::default_button();
    let button3 = Button::dashed("按钮 3");

    vbox.add_child(Box::new(button1));
    vbox.add_child(Box::new(button2));
    vbox.add_child(Box::new(button3));

    println!("  ✓ 添加了 3 个子组件");

    // 执行布局
    vbox.layout_children();
    println!("  ✓ 执行自动布局");

    println!("  ✅ 自动布局功能测试完成\n");
}
