//! 文档关闭确认框的轻量装配。
use super::super::*;

pub(super) fn document_close_dialog() -> Modal {
    Modal::new(ModalConfig {
        title: "关闭关卡".to_string(),
        content: "该关卡包含未保存修改。".to_string(),
        centered: true,
        closable: false,
        mask_closable: false,
        footer: Some(ModalFooter::Custom(vec![
            FooterButton {
                text: t("editor.document.save_and_close"),
                button_type: ButtonType::Primary,
                loading: false,
                disabled: false,
            },
            FooterButton {
                text: t("editor.document.close_without_saving"),
                button_type: ButtonType::Default,
                loading: false,
                disabled: false,
            },
            FooterButton {
                text: t("common.cancel"),
                button_type: ButtonType::Default,
                loading: false,
                disabled: false,
            },
        ])),
        ..ModalConfig::default()
    })
}
