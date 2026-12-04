//! 产品默认 Dock 树与面板标题。
use super::super::*;
use workspace::{containers::metadata, view_regions::ViewRegion};

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn build_dock_root_for_domain(
        width: f32,
        height: f32,
        layout: EditorWorkbenchLayoutProfile,
        domain: EditorWorkbenchDockLabels,
    ) -> DockNode {
        use xor_ui::core::SplitDirection;

        let hierarchy_tab =
            Self::dock_panel_tab("hierarchy", &t("editor.hierarchy"), domain.hierarchy);
        let scene_tab = Self::dock_panel_tab("scene", &t("editor.scene"), domain.scene);
        let project_tab = Self::dock_panel_tab("project", &t("editor.project"), domain.project);
        let console_tab = Self::dock_panel_tab("console", &t("editor.console"), domain.console);
        let output_log_tab =
            Self::dock_panel_tab("output_log", &t("editor.output_log"), domain.output_log);
        let ai_tab = Self::dock_panel_tab("ai_assistant", &t("editor.ai_assistant"), domain.ai);

        let inspector_tab =
            Self::dock_panel_tab("inspector", &t("editor.inspector"), domain.inspector);

        // 底部工具共用完整中心宽度；初始资源可见，诊断与助手保留原标签身份。
        let bottom_id = if layout.show_project_panel && !layout.sidebar_function_tabs {
            "project"
        } else {
            "console"
        };
        let mut bottom_tabs = Vec::new();
        if layout.show_project_panel && !layout.sidebar_function_tabs {
            bottom_tabs.push(project_tab);
        }
        bottom_tabs.extend([console_tab, output_log_tab]);
        if layout.show_ai_panel && !layout.show_tool_shelf && !layout.sidebar_function_tabs {
            bottom_tabs.push(ai_tab);
        }
        let bottom_panel = DockNode::Panel {
            id: bottom_id.to_string(),
            container: metadata(ViewRegion::Panel),
            tabs: bottom_tabs,
            active_tab: 0,
        };

        if width < 760.0 && !layout.sidebar_function_tabs {
            let scene_panel = DockNode::Panel {
                id: "scene".to_string(),
                container: metadata(ViewRegion::Editor),
                tabs: if layout.sidebar_function_tabs {
                    let mut tabs = vec![scene_tab];
                    if let DockNode::Panel { tabs: side, .. } =
                        Self::left_function_panel(hierarchy_tab, layout, domain)
                    {
                        tabs.extend(side);
                    }
                    tabs
                } else {
                    vec![scene_tab, hierarchy_tab]
                },
                active_tab: 0,
            };
            let center = if layout.start_bottom_panel_open {
                DockNode::new_split(
                    "center".to_string(),
                    SplitDirection::Vertical,
                    layout.narrow_scene_ratio,
                    scene_panel,
                    bottom_panel,
                )
            } else {
                scene_panel
            };
            let inspector = Self::right_function_panel(inspector_tab, layout);
            return DockNode::new_split(
                "root".to_string(),
                SplitDirection::Horizontal,
                layout.narrow_main_ratio,
                center,
                inspector,
            );
        }

        let hierarchy_panel = Self::left_function_panel(hierarchy_tab, layout, domain);
        let inspector_panel = Self::right_function_panel(inspector_tab, layout);
        let scene_panel = DockNode::Panel {
            id: "scene".into(),
            tabs: vec![scene_tab],
            active_tab: 0,
            container: metadata(ViewRegion::Editor),
        };

        let inspector_width = (width * layout.inspector_fraction)
            .clamp(layout.inspector_min_width, layout.inspector_max_width);
        // 使用原Dock分割间隔求实际面板宽，比例不能再次吞掉Inspector最小宽度。
        let gap = crate::core::dock::DOCK_SPLIT_GAP;
        let content_width = (width - inspector_width - gap).max(1.0);
        let hierarchy_width = (width * layout.hierarchy_fraction)
            .clamp(layout.hierarchy_min_width, layout.hierarchy_max_width);
        let hierarchy_ratio = ((hierarchy_width + gap / 2.0) / content_width)
            .clamp(layout.hierarchy_min_ratio, layout.hierarchy_max_ratio);
        let center_split = if layout.start_bottom_panel_open {
            DockNode::new_split(
                "center".to_string(),
                SplitDirection::Vertical,
                Self::initial_scene_ratio(
                    width,
                    height,
                    content_width * (1.0 - hierarchy_ratio) - gap / 2.0,
                    layout.scene_ratio,
                ),
                scene_panel,
                bottom_panel,
            )
        } else {
            scene_panel
        };
        let left_right = DockNode::new_split(
            "left_right".to_string(),
            SplitDirection::Horizontal,
            hierarchy_ratio,
            hierarchy_panel,
            center_split,
        );
        let main_ratio = ((content_width + gap / 2.0) / width).clamp(0.05, 0.95);
        DockNode::new_split(
            "root".to_string(),
            SplitDirection::Horizontal,
            main_ratio,
            left_right,
            inspector_panel,
        )
    }

    pub(in crate::editor::workbench) fn dock_panel_tab(
        id: &str,
        editor_label: &str,
        profile_label: &str,
    ) -> PanelTab {
        let mut tab = PanelTab::new(
            id,
            if profile_label.is_empty() {
                editor_label
            } else {
                profile_label
            },
        );
        // 常驻工作面板的关闭收敛到原窗口/右键菜单；保留拖出、关闭与恢复能力。
        tab.closable = false;
        let Some(icon) = Self::dock_panel_icon(id) else {
            return tab;
        };
        tab.with_icon(icon.key())
    }

    fn initial_scene_ratio(width: f32, height: f32, center_width: f32, requested: f32) -> f32 {
        if requested != EditorWorkbenchLayoutProfile::default().scene_ratio {
            return requested;
        }
        // 仅初装与显式重置预算默认资源区；个人树和宿主自定义比例不重新分配。
        let available = layout::dock_bounds_for_size(width, height).height;
        let content_width = (center_width - DOCK_CONTENT_INSET * 2.0).max(0.0);
        let probe = Rect::new(0.0, 0.0, content_width, 300.0);
        let assets = layout::project_assets_rect(probe);
        // 初装为真实预览及计数留位；工具换行和页脚占用均从原面板几何推导。
        let minimum = (DOCK_TAB_BAR_HEIGHT
            + DOCK_CONTENT_INSET * 2.0
            + assets.y
            + layout::PROJECT_PREVIEW_HEIGHT
            + probe.height
            - assets.bottom()
            + 12.0)
            .max(244.0);
        let bottom = (available * (1.0 - requested))
            .max(minimum)
            .min(available * 0.40);
        1.0 - bottom / available
    }

    pub(in crate::editor::workbench) fn dock_panel_icon(id: &str) -> Option<crate::SemanticIcon> {
        Some(match id {
            "explorer" => crate::SemanticIcon::Explorer,
            "source_control" => crate::SemanticIcon::SourceControl,
            "hierarchy" => crate::SemanticIcon::Hierarchy,
            "scene" => crate::SemanticIcon::Scene,
            "project" => crate::SemanticIcon::ResourceLibrary,
            "console" => crate::SemanticIcon::Console,
            "terminal" => crate::SemanticIcon::Console,
            "output_log" => crate::SemanticIcon::OutputLog,
            "ai_assistant" => crate::SemanticIcon::Chat,
            "inspector" => crate::SemanticIcon::Inspector,
            "tools" => crate::SemanticIcon::Tools,
            _ => return None,
        })
    }

    fn right_function_panel(inspector: PanelTab, layout: EditorWorkbenchLayoutProfile) -> DockNode {
        let mut tabs = vec![inspector];
        if layout.show_tool_shelf && !layout.sidebar_function_tabs {
            tabs.push(Self::dock_panel_tab("tools", &t("workspace.tools"), ""));
            if layout.show_ai_panel {
                tabs.push(Self::dock_panel_tab(
                    "ai_assistant",
                    &t("editor.ai_assistant"),
                    "",
                ));
            }
        }
        if layout.sidebar_function_tabs && layout.show_ai_panel {
            tabs.push(Self::dock_panel_tab(
                "ai_assistant",
                &t("editor.ai_assistant"),
                "",
            ));
        }
        DockNode::Panel {
            id: "inspector".into(),
            container: metadata(ViewRegion::SecondarySidebar),
            active_tab: if layout.sidebar_function_tabs && layout.show_ai_panel {
                tabs.len() - 1
            } else {
                0
            },
            tabs,
        }
    }

    fn left_function_panel(
        hierarchy: PanelTab,
        layout: EditorWorkbenchLayoutProfile,
        domain: EditorWorkbenchDockLabels,
    ) -> DockNode {
        let mut tabs = vec![hierarchy];
        if layout.sidebar_function_tabs {
            if layout.show_tool_shelf {
                tabs.push(Self::dock_panel_tab("tools", &t("workspace.tools"), ""));
            }
            if layout.show_project_panel {
                tabs.push(Self::dock_panel_tab(
                    "project",
                    &t("editor.project"),
                    domain.project,
                ));
            }
        }
        DockNode::Panel {
            id: "hierarchy".into(),
            container: metadata(ViewRegion::PrimarySidebar),
            tabs,
            active_tab: 0,
        }
    }
}
