use once_cell::sync::Lazy;
use parking_lot::RwLock;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Language {
    #[default]
    ZhCn,
    En,
}

#[derive(Debug, Clone)]
pub struct I18n {
    language: Language,
    zh_cn: HashMap<&'static str, &'static str>,
    en: HashMap<&'static str, &'static str>,
}

mod catalog;
mod direct_tools;
mod editor_shelter;
mod native_documents;

impl I18n {
    pub fn language(&self) -> Language {
        self.language
    }

    pub fn set_language(&mut self, language: Language) {
        self.language = language;
    }

    pub fn text(&self, key: &str) -> String {
        match self.language {
            Language::ZhCn => self.zh_cn.get(key).copied().unwrap_or(key).to_string(),
            Language::En => self
                .en
                .get(key)
                .or_else(|| self.zh_cn.get(key))
                .copied()
                .unwrap_or(key)
                .to_string(),
        }
    }
}

static CURRENT_I18N: Lazy<RwLock<I18n>> = Lazy::new(|| RwLock::new(I18n::default()));

pub fn current_language() -> Language {
    CURRENT_I18N.read().language()
}

pub fn set_language(language: Language) {
    CURRENT_I18N.write().set_language(language);
}

pub fn t(key: &str) -> String {
    CURRENT_I18N.read().text(key)
}

mod documents;
mod editor_ai;
mod editor_ai_turn;
mod editor_ai_workbench;
mod editor_controls;
mod editor_lightmap;
mod editor_material;
mod editor_menu;
mod editor_pcg;
mod editor_probe;
mod editor_product;
mod editor_spatial;
mod editor_startup;
mod editor_wind;
mod en;
mod game;
mod input;
mod secret;
mod vscode;
mod workbench;
mod workbench_feedback;
mod workspace;
mod zh_cn;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_language_is_chinese() {
        let i18n = I18n::default();
        assert_eq!(i18n.language(), Language::ZhCn);
        assert_eq!(i18n.text("common.ok"), "确定");
    }

    #[test]
    fn english_falls_back_to_chinese_then_key() {
        let mut i18n = I18n::default();
        i18n.set_language(Language::En);
        i18n.zh_cn.insert("only.zh", "只有中文");

        assert_eq!(i18n.text("showcase.editor"), "Editor");
        assert_eq!(i18n.text("only.zh"), "只有中文");
        assert_eq!(i18n.text("missing.key"), "missing.key");
    }
}

mod editor_erosion;
mod editor_fog;
mod editor_sky;
