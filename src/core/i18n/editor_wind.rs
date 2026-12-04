//! 原消息表的风动作者文案；不新增第三种UI或语言权威。
use super::Language;
pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        ("editor.wind_title", "风动形变", "Wind deformation"),
        ("editor.wind_description", "模型局部风动；影响阴影、法线与运动，静态烘焙/代理不适用", "Local-model wind; shared shadows, normals and motion; excluded from static bakes/proxies"),
        ("editor.wind_enabled", "启用风动", "Enable wind"),
        ("editor.wind_direction_x", "局部方向 X", "Local direction X"),
        ("editor.wind_direction_z", "局部方向 Z", "Local direction Z"),
        ("editor.wind_amplitude", "局部摆幅（模型单位）", "Local amplitude (model units)"),
        ("editor.wind_root_height", "根部高度（模型单位）", "Root height (model units)"),
        ("editor.wind_bend_height", "弯曲高度（模型单位）", "Bend height (model units)"),
        ("editor.wind_frequency", "频率（Hz）", "Frequency (Hz)"),
        ("editor.wind_phase", "初始相位（弧度）", "Initial phase (radians)"),
    ].into_iter().map(|(key, zh, en)| (key, match language { Language::ZhCn => zh, Language::En => en })).collect()
}
