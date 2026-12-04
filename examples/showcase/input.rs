//! Input component showcase.

use super::layout_helpers::*;
use xor_ui::core::theme::Size;
use xor_ui::data_entry::{
    Input, InputConfig, InputNumber, InputPassword, InputSearch, InputStatus, InputVariant,
    InputWithAddOns,
};
use xor_ui::layout::{AlignItems, HBox, VBox};

pub struct InputShowcase {
    pub container: VBox,
}

impl InputShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Input 输入框",
            "基础文本输入能力，覆盖尺寸、形态、前后缀、清除、字数统计、状态和中文 IME 预编辑。",
        );

        let mut basic = create_example_section(
            "Basic",
            "普通输入框展示 placeholder、初始值和中文文本渲染。",
        );
        let mut basic_row = Self::row();
        basic_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Basic usage")
                .value("测试中文"),
        )));
        basic.add_child(Box::new(basic_row));
        container.add_child(Box::new(basic));

        let mut sizes = create_example_section(
            "Size",
            "Large、Middle、Small 三种尺寸需要在同一行稳定对齐。",
        );
        let mut size_row = Self::row();
        size_row.add_child(Box::new(Input::new(
            InputConfig::new().placeholder("Large").size(Size::Large),
        )));
        size_row.add_child(Box::new(Input::new(
            InputConfig::new().placeholder("Middle").size(Size::Middle),
        )));
        size_row.add_child(Box::new(Input::new(
            InputConfig::new().placeholder("Small").size(Size::Small),
        )));
        sizes.add_child(Box::new(size_row));
        container.add_child(Box::new(sizes));

        let mut variants = create_example_section(
            "Variants",
            "Outlined、Filled、Borderless 和 Underlined 共享 InputConfig.variant。",
        );
        let mut variant_row = Self::row();
        variant_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Outlined")
                .variant(InputVariant::Outlined),
        )));
        variant_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Filled")
                .variant(InputVariant::Filled),
        )));
        variant_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Borderless")
                .variant(InputVariant::Borderless),
        )));
        variant_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Underlined")
                .variant(InputVariant::Underlined),
        )));
        variants.add_child(Box::new(variant_row));
        container.add_child(Box::new(variants));

        let mut affixes = create_example_section(
            "Prefix and suffix",
            "前缀、后缀、URL 片段和清除按钮需要保留输入区域的稳定宽度。",
        );
        let mut affix_row = Self::row();
        affix_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Enter your username")
                .prefix("@"),
        )));
        affix_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Enter your email")
                .suffix(".com"),
        )));
        affix_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Enter URL")
                .prefix("https://")
                .suffix(".com"),
        )));
        affixes.add_child(Box::new(affix_row));

        let mut clear_row = Self::row();
        clear_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Input with clear")
                .value("clearable")
                .allow_clear(true),
        )));
        clear_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("With prefix and clear")
                .prefix("@")
                .value("name")
                .allow_clear(true),
        )));
        affixes.add_child(Box::new(clear_row));
        container.add_child(Box::new(affixes));

        let mut count = create_example_section(
            "Count",
            "字数统计和 max_length 展示计数区域，不应挤压输入内容到负宽度。",
        );
        let mut count_row = Self::row();
        count_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Input with count")
                .value("hello")
                .show_count(true),
        )));
        count_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Max length 10")
                .value("short")
                .show_count(true)
                .max_length(10),
        )));
        count.add_child(Box::new(count_row));
        container.add_child(Box::new(count));

        let mut states = create_example_section(
            "Status",
            "Error、Warning 和 Disabled 使用统一状态色并拒绝禁用态交互。",
        );
        let mut state_row = Self::row();
        state_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Error")
                .status(InputStatus::Error),
        )));
        state_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Warning")
                .status(InputStatus::Warning),
        )));
        state_row.add_child(Box::new(Input::new(
            InputConfig::new().placeholder("Disabled").disabled(true),
        )));
        states.add_child(Box::new(state_row));
        container.add_child(Box::new(states));

        let mut combinations = create_example_section(
            "Combinations",
            "组合示例覆盖尺寸、前缀、清除、计数和 max_length 的混合使用。",
        );
        let mut combination_row = Self::row();
        combination_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Large with prefix")
                .size(Size::Large)
                .prefix("@")
                .value("designer")
                .allow_clear(true),
        )));
        combination_row.add_child(Box::new(Input::new(
            InputConfig::new()
                .placeholder("Middle with count")
                .size(Size::Middle)
                .value("可输入中文")
                .show_count(true)
                .max_length(20),
        )));
        combinations.add_child(Box::new(combination_row));
        container.add_child(Box::new(combinations));

        let mut unified = create_example_section(
            "Unified event path",
            "Password, Search, Number and AddOns inputs are regular Component implementations and share the same UiEvent handling path.",
        );
        let mut unified_row = Self::row();

        let mut password = InputPassword::new();
        password.input.config.placeholder = "Password".to_string();
        password.input.size = (210.0, Size::Middle.get_input_height());
        unified_row.add_child(Box::new(password));

        let mut search = InputSearch::with_placeholder("Search assets");
        search.input.size = (230.0, Size::Middle.get_input_height());
        unified_row.add_child(Box::new(search));

        let mut number = InputNumber::with_value(42.0);
        number.input.config.placeholder = "Number".to_string();
        number.input.size = (180.0, Size::Middle.get_input_height());
        unified_row.add_child(Box::new(number));

        let mut addons = InputWithAddOns::new()
            .prefix("x:")
            .suffix("px")
            .addon_before("unused")
            .addon_after("unused");
        addons.input.config.value = "128".to_string();
        addons.input.size = (190.0, Size::Middle.get_input_height());
        unified_row.add_child(Box::new(addons));

        unified.add_child(Box::new(unified_row));
        container.add_child(Box::new(unified));

        container.layout_children();

        Self { container }
    }

    fn row() -> HBox {
        create_horizontal_example_container().align_items(AlignItems::Center)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_showcase_includes_unified_wrapper_components_section() {
        let showcase = InputShowcase::new();
        let rects = showcase.container.get_child_rects();

        assert!(
            rects.len() >= 9,
            "input showcase should include wrapper component examples"
        );
        for pair in rects.windows(2) {
            assert!(pair[1].y > pair[0].y);
        }
    }
}
