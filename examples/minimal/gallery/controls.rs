//! 真实输入组件：点击/键盘/拖动改变组件自身模型，宿主读取结果。
use super::widgets::{SharedActions, action_button, label, row};
use xor_ui::{
    Checkbox, CheckboxConfig, Input, InputConfig, LayoutContainer, RadioGroup, RadioOption, Select,
    SelectConfig, SelectOption, Slider, Switch, SwitchConfig,
};

pub(super) fn build(root: &mut LayoutContainer, actions: &SharedActions) {
    root.add_child(Box::new(label(
        "按钮 / Button：点击后，下方动作计数同步更新",
    )));
    root.add_child(Box::new(action_button("点击计数", actions, false)));
    root.add_child(Box::new(label(
        "文本 / Input：选择、编辑；浏览器中文IME尚未接通",
    )));
    let mut input = Input::new(InputConfig::default().placeholder("输入内容 / Type here"));
    input.set_size(420.0, 36.0);
    root.add_child(Box::new(input));
    root.add_child(Box::new(label("复选框 / Checkbox · 单选组 / RadioGroup")));
    let mut choices = row();
    choices.add_child(Box::new(
        Checkbox::new(CheckboxConfig::new().label("启用网格 / Grid")).size(220.0, 32.0),
    ));
    choices.add_child(Box::new(
        Checkbox::new(
            CheckboxConfig::new()
                .label("禁用 / Disabled")
                .disabled(true),
        )
        .size(180.0, 32.0),
    ));
    choices.add_child(Box::new(
        RadioGroup::new(vec![
            RadioOption::new("day", "白天 / Day"),
            RadioOption::new("night", "夜晚 / Night"),
        ])
        .value("day"),
    ));
    root.add_child(Box::new(choices));
    root.add_child(Box::new(label(
        "开关 / Switch · 滑动条 / Slider：拖动或聚焦后使用方向键",
    )));
    let mut continuous = row();
    continuous.add_child(Box::new(
        Switch::new(SwitchConfig::default())
            .checked_children("开")
            .unchecked_children("关"),
    ));
    continuous.add_child(Box::new(Slider::new(35.0).min(0.0).max(100.0).step(5.0)));
    root.add_child(Box::new(continuous));
    root.add_child(Box::new(label(
        "下拉 / Select：选择渲染质量，Escape关闭弹出层",
    )));
    root.add_child(Box::new(
        Select::new(SelectConfig::new().options(vec![
            SelectOption::new("low", "低 / Low"),
            SelectOption::new("medium", "中 / Medium"),
            SelectOption::new("high", "高 / High"),
            SelectOption::new("offline", "离线 / Offline").disabled(true),
        ]))
        .value("medium")
        .size(320.0, 36.0),
    ));
}
