// Switch 开关组件展示
use super::layout_helpers::*;
use xor_ui::VBox;
use xor_ui::core::SemanticIcon;
use xor_ui::core::theme::Size;
use xor_ui::data_entry::switch::Switch;
use xor_ui::layout::AlignItems;

pub struct SwitchShowcase {
    pub container: VBox,
}

impl SwitchShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Switch 开关",
            "开关选择器。需要表示开关状态/两种状态之间的切换时使用。",
        );

        // 1. 基本用法
        let mut basic_section = create_example_section("基本用法", "最简单的用法。");
        let mut basic_row = create_horizontal_example_container().align_items(AlignItems::Center);
        basic_row.add_child(Box::new(Switch::default()));
        basic_row.add_child(Box::new(Switch::default().checked(true)));
        basic_section.add_child(Box::new(basic_row));
        container.add_child(Box::new(basic_section));

        // 2. 不可用
        let mut disabled_section = create_example_section("不可用", "Switch 失效状态。");
        let mut disabled_row =
            create_horizontal_example_container().align_items(AlignItems::Center);
        disabled_row.add_child(Box::new(Switch::default().disabled(true)));
        disabled_row.add_child(Box::new(Switch::default().checked(true).disabled(true)));
        disabled_section.add_child(Box::new(disabled_row));
        container.add_child(Box::new(disabled_section));

        // 3. 文字和图标
        let mut text_section = create_example_section("文字和图标", "带有文字和图标。");
        let mut text_row = create_horizontal_example_container().align_items(AlignItems::Center);
        text_row.add_child(Box::new(
            Switch::builder()
                .checked(true)
                .checked_children("开启")
                .unchecked_children("关闭")
                .build(),
        ));
        text_row.add_child(Box::new(
            Switch::builder()
                .checked_children("1")
                .unchecked_children("0")
                .build(),
        ));
        text_row.add_child(Box::new(
            Switch::builder()
                .checked(true)
                .checked_icon(SemanticIcon::Success)
                .unchecked_icon(SemanticIcon::Failure)
                .build(),
        ));
        text_section.add_child(Box::new(text_row));
        container.add_child(Box::new(text_section));

        // 4. 两种大小
        let mut size_section = create_example_section("两种大小", "size=\"small\" 表示小号开关。");
        let mut size_row1 = create_horizontal_example_container().align_items(AlignItems::Center);
        size_row1.add_child(Box::new(Switch::default().checked(true)));
        size_row1.add_child(create_example_label("默认"));
        size_section.add_child(Box::new(size_row1));

        let mut size_row2 = create_horizontal_example_container().align_items(AlignItems::Center);
        size_row2.add_child(Box::new(Switch::default().size(Size::Small).checked(true)));
        size_row2.add_child(create_example_label("小号"));
        size_section.add_child(Box::new(size_row2));
        container.add_child(Box::new(size_section));

        // 5. 加载中
        let mut loading_section = create_example_section("加载中", "标识开关操作仍在执行中。");
        let mut loading_row1 =
            create_horizontal_example_container().align_items(AlignItems::Center);
        loading_row1.add_child(Box::new(Switch::default().checked(true).loading(true)));
        loading_row1.add_child(Box::new(Switch::default().loading(true)));
        loading_section.add_child(Box::new(loading_row1));

        let mut loading_row2 =
            create_horizontal_example_container().align_items(AlignItems::Center);
        loading_row2.add_child(Box::new(Switch::default().size(Size::Small).loading(true)));
        loading_section.add_child(Box::new(loading_row2));
        container.add_child(Box::new(loading_section));

        // 计算布局
        container.layout_children();

        Self { container }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_showcase_sections_stack_vertically() {
        let showcase = SwitchShowcase::new();
        let rects = showcase.container.get_child_rects();

        assert!(rects.len() >= 6);
        for pair in rects.windows(2) {
            assert!(
                pair[1].y > pair[0].y,
                "showcase rows should stay vertically ordered"
            );
            assert_eq!(pair[1].x, pair[0].x);
        }
    }
}
