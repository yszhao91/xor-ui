//! 默认消息目录的轻量装配，公共语言接口和全局实例仍归原 i18n。
use super::*;

impl Default for I18n {
    fn default() -> Self {
        let mut zh_cn = zh_cn::messages();
        let mut en = en::messages();
        zh_cn.extend(direct_tools::messages(Language::ZhCn));
        en.extend(direct_tools::messages(Language::En));
        zh_cn.extend(native_documents::messages(Language::ZhCn));
        en.extend(native_documents::messages(Language::En));
        zh_cn.extend(vscode::messages(Language::ZhCn));
        en.extend(vscode::messages(Language::En));
        zh_cn.extend(workspace::messages(Language::ZhCn));
        en.extend(workspace::messages(Language::En));
        zh_cn.extend(documents::messages(Language::ZhCn));
        en.extend(documents::messages(Language::En));
        zh_cn.extend(game::messages());
        zh_cn.extend(editor_sky::messages(Language::ZhCn));
        en.extend(editor_sky::messages(Language::En));
        zh_cn.extend(editor_probe::messages(Language::ZhCn));
        en.extend(editor_probe::messages(Language::En));
        zh_cn.extend(editor_product::messages(Language::ZhCn));
        en.extend(editor_product::messages(Language::En));
        zh_cn.extend(editor_material::messages(Language::ZhCn));
        zh_cn.extend(editor_lightmap::messages(Language::ZhCn));
        en.extend(editor_lightmap::messages(Language::En));
        en.extend(editor_material::messages(Language::En));
        zh_cn.extend(editor_spatial::messages(Language::ZhCn));
        en.extend(editor_spatial::messages(Language::En));
        zh_cn.extend(editor_fog::messages(Language::ZhCn));
        en.extend(editor_fog::messages(Language::En));
        zh_cn.extend(editor_erosion::messages(Language::ZhCn));
        en.extend(editor_erosion::messages(Language::En));
        zh_cn.extend(editor_wind::messages(Language::ZhCn));
        en.extend(editor_wind::messages(Language::En));
        zh_cn.extend(editor_shelter::messages(Language::ZhCn));
        en.extend(editor_shelter::messages(Language::En));
        zh_cn.extend(editor_pcg::messages(Language::ZhCn));
        en.extend(editor_pcg::messages(Language::En));
        zh_cn.extend(workbench::messages(Language::ZhCn));
        en.extend(workbench::messages(Language::En));
        zh_cn.extend(workbench_feedback::messages(Language::ZhCn));
        en.extend(workbench_feedback::messages(Language::En));
        zh_cn.extend(editor_menu::messages(Language::ZhCn));
        en.extend(editor_menu::messages(Language::En));
        zh_cn.extend(editor_controls::messages(Language::ZhCn));
        en.extend(editor_controls::messages(Language::En));
        zh_cn.extend(editor_ai::messages(Language::ZhCn));
        en.extend(editor_ai::messages(Language::En));
        zh_cn.extend(editor_startup::messages(Language::ZhCn));
        en.extend(editor_startup::messages(Language::En));
        zh_cn.extend(editor_ai_turn::messages(Language::ZhCn));
        en.extend(editor_ai_turn::messages(Language::En));
        zh_cn.extend(editor_ai_workbench::messages(Language::ZhCn));
        en.extend(editor_ai_workbench::messages(Language::En));
        zh_cn.extend(secret::messages(Language::ZhCn));
        en.extend(secret::messages(Language::En));
        zh_cn.extend(input::messages(Language::ZhCn));
        en.extend(input::messages(Language::En));
        Self {
            language: Language::ZhCn,
            zh_cn,
            en,
        }
    }
}
