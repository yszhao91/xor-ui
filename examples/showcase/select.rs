//! Select component showcase.

use xor_ui::core::theme::Size;
use xor_ui::data_entry::select::{Select, SelectConfig, SelectMode, SelectOption};
use xor_ui::layout::{AlignItems, Dimension, FlexDirection, HBox, VBox};

use super::layout_helpers::*;

pub struct SelectShowcase {
    pub container: VBox,
}

impl SelectShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Select 选择器",
            "从候选项中选择一个或多个值，支持清除、搜索、禁用项、打开态和标签模式。",
        );

        let people_options = people_options();

        let mut basic_section = create_example_section(
            "Basic",
            "单选 Select 使用 placeholder 展示空值，选中后显示 label。",
        );
        let mut basic_row = create_horizontal_example_container().align_items(AlignItems::Center);
        basic_row.add_child(Box::new(
            Select::new(
                SelectConfig::new()
                    .placeholder("请选择成员")
                    .options(people_options.clone()),
            )
            .size(220.0, 32.0),
        ));
        basic_row.add_child(Box::new(
            Select::new(
                SelectConfig::new()
                    .placeholder("已选择")
                    .allow_clear(true)
                    .options(people_options.clone()),
            )
            .value("lucy")
            .size(220.0, 32.0),
        ));
        basic_section.add_child(Box::new(basic_row));
        container.add_child(Box::new(basic_section));

        let mut size_section =
            create_example_section("Size", "Large、Middle、Small 三种高度都应该稳定对齐。");
        let mut size_row = create_horizontal_example_container().align_items(AlignItems::Center);
        size_row.add_child(Box::new(
            Select::new(
                SelectConfig::new()
                    .placeholder("Large")
                    .size(Size::Large)
                    .options(people_options.clone()),
            )
            .size(220.0, 40.0),
        ));
        size_row.add_child(Box::new(
            Select::new(
                SelectConfig::new()
                    .placeholder("Middle")
                    .size(Size::Middle)
                    .options(people_options.clone()),
            )
            .size(220.0, 32.0),
        ));
        size_row.add_child(Box::new(
            Select::new(
                SelectConfig::new()
                    .placeholder("Small")
                    .size(Size::Small)
                    .options(people_options.clone()),
            )
            .size(220.0, 24.0),
        ));
        size_section.add_child(Box::new(size_row));
        container.add_child(Box::new(size_section));

        let mut status_section = create_example_section(
            "Status",
            "禁用 Select 和禁用 option 都应该能正确渲染并拒绝交互。",
        );
        let mut status_row = Self::overlay_row(150.0);
        status_row.add_child(Box::new(
            Select::new(
                SelectConfig::new()
                    .placeholder("Disabled")
                    .disabled(true)
                    .options(people_options.clone()),
            )
            .size(220.0, 32.0),
        ));
        status_row.add_child(Box::new(
            Select::new(
                SelectConfig::new()
                    .placeholder("含禁用项")
                    .options(disabled_option_examples()),
            )
            .open(true)
            .size(220.0, 32.0),
        ));
        status_section.add_child(Box::new(status_row));
        container.add_child(Box::new(status_section));

        let mut multiple_section = create_example_section(
            "Multiple",
            "多选以标签形式展示已选项，空间不足时折叠为计数。",
        );
        let mut multiple_row = Self::overlay_row(220.0);
        multiple_row.add_child(Box::new(
            Select::new(
                SelectConfig::new()
                    .placeholder("请选择颜色")
                    .mode(SelectMode::Multiple)
                    .allow_clear(true)
                    .options(color_options()),
            )
            .values(["red", "green", "blue"])
            .size(320.0, 32.0),
        ));
        multiple_row.add_child(Box::new(
            Select::new(
                SelectConfig::new()
                    .placeholder("展开多选")
                    .mode(SelectMode::Multiple)
                    .options(color_options()),
            )
            .values(["red", "yellow"])
            .open(true)
            .size(260.0, 32.0),
        ));
        multiple_section.add_child(Box::new(multiple_row));
        container.add_child(Box::new(multiple_section));

        let mut search_section = create_example_section(
            "Search",
            "打开后可以输入搜索词过滤 option；键盘 Enter 会选择当前高亮项。",
        );
        let mut search_stage = Self::overlay_row(250.0);
        search_stage.add_child(Box::new(
            Select::new(
                SelectConfig::new()
                    .placeholder("搜索国家")
                    .show_search(true)
                    .allow_clear(true)
                    .options(country_options()),
            )
            .open(true)
            .size(260.0, 32.0),
        ));
        let mut filtered = Select::new(
            SelectConfig::new()
                .placeholder("已过滤")
                .show_search(true)
                .options(country_options()),
        )
        .open(true)
        .size(260.0, 32.0);
        filtered.search_text = "ch".to_string();
        search_stage.add_child(Box::new(filtered));
        search_section.add_child(Box::new(search_stage));
        container.add_child(Box::new(search_section));

        let mut tags_section =
            create_example_section("Tags", "标签模式允许输入新值，也能从已有 option 中选择。");
        let mut tags_stage = Self::overlay_row(220.0);
        tags_stage.add_child(Box::new(
            Select::new(
                SelectConfig::new()
                    .placeholder("添加标签")
                    .mode(SelectMode::Tags)
                    .show_search(true)
                    .allow_clear(true)
                    .options(tag_options()),
            )
            .values(["editor", "wgpu"])
            .size(320.0, 32.0),
        ));
        tags_stage.add_child(Box::new(
            Select::new(
                SelectConfig::new()
                    .placeholder("展开标签")
                    .mode(SelectMode::Tags)
                    .show_search(true)
                    .options(tag_options()),
            )
            .values(["rust"])
            .open(true)
            .size(260.0, 32.0),
        ));
        tags_section.add_child(Box::new(tags_stage));
        container.add_child(Box::new(tags_section));

        container.layout_children();

        Self { container }
    }

    fn overlay_row(height: f32) -> HBox {
        HBox::new(Dimension::Percent(100.0), Dimension::Fixed(height))
            .direction(FlexDirection::Row)
            .gap(ShowcaseSpacing::STANDARD)
            .align_items(AlignItems::FlexStart)
    }
}

fn people_options() -> Vec<SelectOption> {
    vec![
        SelectOption::new("jack", "Jack"),
        SelectOption::new("lucy", "Lucy"),
        SelectOption::new("tom", "Tom"),
        SelectOption::new("ming", "小明"),
    ]
}

fn disabled_option_examples() -> Vec<SelectOption> {
    vec![
        SelectOption::new("active", "可选择"),
        SelectOption::new("archived", "已禁用").disabled(true),
        SelectOption::new("draft", "草稿"),
    ]
}

fn color_options() -> Vec<SelectOption> {
    vec![
        SelectOption::new("red", "Red"),
        SelectOption::new("green", "Green"),
        SelectOption::new("blue", "Blue"),
        SelectOption::new("yellow", "Yellow"),
        SelectOption::new("purple", "Purple"),
    ]
}

fn country_options() -> Vec<SelectOption> {
    vec![
        SelectOption::new("china", "China"),
        SelectOption::new("usa", "USA"),
        SelectOption::new("japan", "Japan"),
        SelectOption::new("korea", "Korea"),
        SelectOption::new("singapore", "Singapore"),
    ]
}

fn tag_options() -> Vec<SelectOption> {
    vec![
        SelectOption::new("rust", "Rust"),
        SelectOption::new("wgpu", "WGPU"),
        SelectOption::new("editor", "Editor"),
        SelectOption::new("ui", "UI Kit"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use xor_ui::core::component::Component;

    #[test]
    fn select_showcase_uses_stable_vertical_layout() {
        let showcase = SelectShowcase::new();
        let rects = showcase.container.get_child_rects();

        assert!(rects.len() >= 7);
        for pair in rects.windows(2) {
            assert!(
                pair[1].y > pair[0].y,
                "showcase rows should stay vertically ordered"
            );
            assert_eq!(pair[1].x, pair[0].x);
        }
        assert!(showcase.container.local_bounds().height.is_finite());
    }
}
