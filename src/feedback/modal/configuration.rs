//! configuration：复用原类型和状态，保留原执行顺序。
use super::*;

impl Modal {
    /// 创建新的 Modal
    pub fn new(config: ModalConfig) -> Self {
        let overlay = OverlayController::new()
            .close_on_outside_click(config.mask_closable)
            .close_on_escape(config.keyboard)
            .close_on_tab(false)
            .modal(Vec::new())
            .z_index(config.z_index);
        Self {
            config,
            modal_type: ModalType::Default,
            open: false,
            hover_ok: false,
            hover_cancel: false,
            hover_close: false,
            hover_mask: false,
            hover_custom_buttons: Vec::new(),
            ok_button_rect: None,
            cancel_button_rect: None,
            close_button_rect: None,
            custom_button_rects: Vec::new(),
            mask_rect: None,
            modal_rect: None,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (800.0, 600.0),
            overlay,
            window: OverlayWindowController::new(),
            last_action: ModalAction::None,
        }
    }

    /// 创建信息提示 Modal
    pub fn info(props: ModalFuncProps) -> Self {
        let mut config = ModalConfig::default();
        config.title = props.title;
        config.content = props.content;
        config.ok_text = props.ok_text;
        config.centered = props.centered;
        config.closable = props.closable;
        config.keyboard = props.keyboard;
        config.mask_closable = props.mask_closable;
        config.footer = Some(ModalFooter::Custom(vec![FooterButton {
            text: config.ok_text.clone(),
            button_type: ButtonType::Primary,
            loading: false,
            disabled: false,
        }]));

        let mut modal = Self::new(config);
        modal.modal_type = ModalType::Info;
        modal.open = true;
        modal
    }

    /// 创建成功提示 Modal
    pub fn success(props: ModalFuncProps) -> Self {
        let mut modal = Self::info(props);
        modal.modal_type = ModalType::Success;
        modal
    }

    /// 创建错误提示 Modal
    pub fn error(props: ModalFuncProps) -> Self {
        let mut modal = Self::info(props);
        modal.modal_type = ModalType::Error;
        modal
    }

    /// 创建警告提示 Modal
    pub fn warning(props: ModalFuncProps) -> Self {
        let mut modal = Self::info(props);
        modal.modal_type = ModalType::Warning;
        modal
    }

    /// 创建确认对话框 Modal
    pub fn confirm(props: ModalFuncProps) -> Self {
        let config = ModalConfig {
            title: props.title,
            content: props.content,
            ok_text: props.ok_text,
            cancel_text: props.cancel_text,
            ok_type: props.ok_type,
            centered: props.centered,
            closable: props.closable,
            keyboard: props.keyboard,
            mask_closable: props.mask_closable,
            ..ModalConfig::default()
        };

        let mut modal = Self::new(config);
        modal.modal_type = ModalType::Confirm;
        modal.open = true;
        modal
    }
}
