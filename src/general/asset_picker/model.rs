//! 选择器的展示状态与公开输入/结果合同，作者值由宿主确认后修改。
use super::*;

/// 已由宿主发现的资源；不可用项保留展示，但不能确认。
#[derive(Debug, Clone)]
pub struct AssetPickerEntry {
    pub item: AssetItem,
    pub enabled: bool,
}

/// 确认及清空是显式动作；关闭或Escape没有结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetPickerResult {
    Selected(String),
    Cleared,
    ImportRequested,
}

pub struct AssetPicker {
    pub(super) id: ComponentId,
    pub(super) transform: ComponentTransform,
    pub(super) layout_props: LayoutProps,
    pub(super) size: (f32, f32),
    pub(super) overlay: OverlayController,
    pub(super) open: bool,
    pub(super) title: String,
    pub(super) kind: AssetType,
    pub(super) entries: Vec<AssetPickerEntry>,
    pub(super) visible: Vec<usize>,
    pub(super) selected: Option<String>,
    pub(super) search: Input,
    pub(super) folder: Select,
    pub(super) folder_value: String,
    pub(super) scroll: f32,
    pub(super) scroll_drag: Option<(f32, f32)>,
    pub(super) confirm: Button,
    pub(super) clear: Button,
    pub(super) cancel: Button,
    pub(super) import: Button,
    pub(super) result: Option<AssetPickerResult>,
}

impl Default for AssetPicker {
    fn default() -> Self {
        let search = Input::new(InputConfig::new().placeholder(t("asset.picker.search")));
        let folder = Select::new(SelectConfig::new().options(vec![]));
        let confirm = Button::primary(t("asset.picker.confirm"));
        let clear = Button::new(ButtonConfig::new(t("asset.picker.clear")));
        let cancel = Button::new(ButtonConfig::new(t("common.cancel")));
        let mut import = Button::new(ButtonConfig::new(t("editor.import_asset")));
        import.config.disabled = true;
        let id = ComponentId::new_v4();
        let mut overlay = OverlayController::new()
            .modal(vec![
                search.id(),
                folder.id(),
                id,
                import.id(),
                clear.id(),
                cancel.id(),
                confirm.id(),
            ])
            .close_on_tab(false);
        overlay.set_owner(id);
        Self {
            id,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (800.0, 600.0),
            overlay,
            open: false,
            title: String::new(),
            kind: AssetType::All,
            entries: vec![],
            visible: vec![],
            selected: None,
            search,
            folder,
            folder_value: String::new(),
            scroll: 0.0,
            scroll_drag: None,
            confirm,
            clear,
            cancel,
            import,
            result: None,
        }
    }
}

impl AssetPicker {
    /// 弹窗使用工作台逻辑尺寸，支持DPI换算后的原窗口布局。
    pub fn set_viewport(&mut self, width: f32, height: f32) {
        self.size = (width.max(1.0), height.max(1.0));
        self.configure_controls();
        self.clamp_scroll();
    }

    /// 只预选原引用；没有当前资源时不默认选第一项，更不会直接赋值。
    pub fn open(
        &mut self,
        title: String,
        kind: AssetType,
        entries: Vec<AssetPickerEntry>,
        current: Option<&str>,
    ) {
        self.title = title;
        self.kind = kind;
        self.entries = entries;
        self.selected = current.map(str::to_owned);
        self.search.set_value("");
        self.folder_value.clear();
        self.folder.config.options = crate::general::asset_directory::directory_options(
            self.entries
                .iter()
                .filter(|e| self.matches_kind(e))
                .map(|e| e.item.path.clone()),
        );
        self.folder.config.show_search = self.folder.config.options.len() > 8;
        self.folder.set_value("");
        self.scroll = 0.0;
        self.result = None;
        self.open = true;
        self.rebuild_visible();
        self.configure_controls();
        self.keep_selection_visible();
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// 当前浏览项仅用于宿主惰性准备预览；与确认后的作者引用分开。
    pub fn selected_asset_id(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// 宿主异步发布的新目录只更新展示，不清空用户搜索或自动确认当前选中项。
    pub fn replace_entries(&mut self, entries: Vec<AssetPickerEntry>) {
        self.entries = entries;
        self.folder.config.options = crate::general::asset_directory::directory_options(
            self.entries
                .iter()
                .filter(|entry| self.matches_kind(entry))
                .map(|entry| entry.item.path.clone()),
        );
        self.folder.config.show_search = self.folder.config.options.len() > 8;
        if !self
            .folder
            .config
            .options
            .iter()
            .any(|option| option.value == self.folder_value)
        {
            self.folder_value.clear();
            self.folder.set_value("");
        }
        if self
            .selected
            .as_ref()
            .is_some_and(|id| !self.entries.iter().any(|entry| &entry.item.id == id))
        {
            self.selected = None;
        }
        self.rebuild_visible();
    }
    /// 导入能力由宿主明确提供，点击只返回意图，不在组件内调用文件系统。
    pub fn set_import_enabled(&mut self, enabled: bool) {
        self.import.config.disabled = !enabled;
    }
    pub fn take_result(&mut self) -> Option<AssetPickerResult> {
        self.result.take()
    }
    pub(super) fn matches_kind(&self, entry: &AssetPickerEntry) -> bool {
        self.kind == AssetType::All || entry.item.asset_type == self.kind
    }
    pub(super) fn selected_entry(&self) -> Option<&AssetPickerEntry> {
        self.visible
            .iter()
            .filter_map(|index| self.entries.get(*index))
            .find(|entry| self.selected.as_deref() == Some(&entry.item.id))
    }
    pub(super) fn rebuild_visible(&mut self) {
        let query = self.search.value().trim().to_lowercase();
        self.visible = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                self.matches_kind(entry)
                    && (self.folder_value.is_empty() || entry.item.path == self.folder_value)
                    && (query.is_empty()
                        || entry.item.name.to_lowercase().contains(&query)
                        || entry.item.path.to_lowercase().contains(&query))
            })
            .map(|(index, _)| index)
            .collect();
        self.clamp_scroll();
    }
    pub(super) fn synchronize_controls(&mut self, ctx: &mut EventCtx) {
        let folder = self.folder.selected_value().unwrap_or("").to_owned();
        if folder != self.folder_value {
            self.folder_value = folder;
            self.scroll = 0.0;
            self.rebuild_visible();
            ctx.request_redraw();
        }
    }
    pub(crate) fn close(&mut self, ctx: &mut EventCtx) {
        self.scroll_drag = None;
        ctx.release_pointer(self.id);
        self.overlay.close(ctx, &mut self.open);
    }
    pub(super) fn confirm_selection(&mut self, ctx: &mut EventCtx) {
        if let Some(entry) = self.selected_entry().filter(|entry| entry.enabled) {
            self.result = Some(AssetPickerResult::Selected(entry.item.id.clone()));
            self.close(ctx);
        }
    }
}
