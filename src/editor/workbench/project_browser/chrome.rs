//! Explorer分节几何和视图状态；文件事实、树选区和历史仍归原所有者。
use super::*;

pub(super) const HEADER_HEIGHT: f32 = 22.0;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::editor::workbench) enum ChromeHit {
    Section(usize),
    Action(&'static str),
}
/// 原Chrome唯一按压槽；取消收据只阻断旧尾，不另建手势服务。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(in crate::editor::workbench) enum ChromePress {
    #[default]
    Idle,
    Held(ChromeHit),
    Cancelled,
}
#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct ExplorerView {
    pub key: String,
    pub title: String,
    pub collapsed: bool,
    pub rows: Vec<String>,
}
#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct ExplorerChrome {
    pub root_collapsed: bool,
    pub views: Vec<ExplorerView>,
    pub hovered: Option<ChromeHit>,
    pub pressed: ChromePress,
    pub focused: Option<usize>,
}
impl Default for ExplorerChrome {
    fn default() -> Self {
        Self {
            root_collapsed: false,
            views: [
                ("outline", "vscode.outline"),
                ("timeline", "vscode.timeline"),
            ]
            .into_iter()
            .map(|(key, title)| ExplorerView {
                key: key.into(),
                title: t(title),
                collapsed: true,
                rows: Vec::new(),
            })
            .collect(),
            hovered: None,
            pressed: ChromePress::Idle,
            focused: None,
        }
    }
}
impl ExplorerChrome {
    /// 保留已取消旧尾直到Click或新鲜Down；重复取消不能擦掉屏障。
    pub(in crate::editor::workbench) fn cancel_pending_press(&mut self) -> bool {
        if matches!(self.pressed, ChromePress::Held(_)) {
            self.pressed = ChromePress::Cancelled;
            return true;
        }
        false
    }
}
/// 根分节优先占用剩余高度，折叠后其余标题上移，窄小面板也不会出现负尺寸。
pub(super) fn sections(rect: Rect, chrome: &ExplorerChrome) -> Vec<(Rect, Rect)> {
    let header = HEADER_HEIGHT.min(rect.height.max(0.0));
    let mut heights = chrome
        .views
        .iter()
        .map(|view| {
            if view.collapsed {
                0.0
            } else {
                (view.rows.len().max(1) as f32 * 22.0 + 8.0).min(132.0)
            }
        })
        .collect::<Vec<_>>();
    let available = (rect.height - header * (heights.len() + 1) as f32).max(0.0);
    let requested = heights.iter().sum::<f32>();
    if requested > available && requested > 0.0 {
        heights
            .iter_mut()
            .for_each(|height| *height *= available / requested);
    }
    let root = if chrome.root_collapsed {
        0.0
    } else {
        available - heights.iter().sum::<f32>()
    };
    let mut y = rect.y;
    std::iter::once(root)
        .chain(heights)
        .map(|height| {
            let h = header.min((rect.bottom() - y).max(0.0));
            let heading = Rect::new(rect.x, y, rect.width, h);
            let body = Rect::new(rect.x, y + h, rect.width, height.max(0.0));
            y = body.bottom();
            (heading, body)
        })
        .collect()
}
pub(in crate::editor::workbench) fn root_body(rect: Rect, chrome: &ExplorerChrome) -> Rect {
    sections(rect, chrome)[0].1
}
pub(super) fn actions(header: Rect) -> Vec<(Rect, &'static str, &'static str, &'static str)> {
    [
        ("project/new_file", "new-file", "vscode.new_file"),
        ("project/new_folder", "new-folder", "vscode.new_folder"),
        ("project/refresh", "refresh", "vscode.refresh"),
        (
            "project/collapse_all",
            "collapse-all",
            "vscode.collapse_all",
        ),
    ]
    .into_iter()
    .rev()
    .enumerate()
    .filter_map(|(index, (key, icon, label))| {
        let x = header.right() - 4.0 - (index + 1) as f32 * 22.0;
        (x >= header.x + 24.0).then_some((
            Rect::new(x, header.y, 22.0, header.height),
            key,
            icon,
            label,
        ))
    })
    .collect()
}
impl EditorWorkbench {
    /// 已有语言/领域/扩展贡献只发布有界摘要，不复制文档作者或伪造历史记录。
    pub fn publish_explorer_view(&mut self, key: &str, title: &str, rows: Vec<String>) {
        self.with_state(|state| {
            let chrome = &mut state.project_browser.chrome;
            let rows = rows.into_iter().take(128).collect();
            if let Some(view) = chrome.views.iter_mut().find(|view| view.key == key) {
                view.title = title.into();
                view.rows = rows;
            } else if chrome.views.len() < 12 {
                chrome.views.push(ExplorerView {
                    key: key.into(),
                    title: title.into(),
                    collapsed: true,
                    rows,
                });
            }
        });
    }
}
