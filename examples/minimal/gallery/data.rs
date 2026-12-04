//! 程序生成的小数据集，只演示组件交互，不冒充文件系统或资产导入结果。
use super::widgets::{label, row};
use xor_ui::{
    LayoutContainer, List, ListConfig, ListItem, Size, Table, TableColumn, TableConfig,
    TablePagination, TableRow, Tree, TreeConfig, TreeNode,
};

pub(super) fn build(root: &mut LayoutContainer) {
    root.add_child(Box::new(label(
        "树 / Tree：展开、选择；列表 / List：选择与滚动",
    )));
    let mut columns = row();
    columns.add_child(Box::new(
        Tree::new(
            TreeConfig::new().default_expand_all(true),
            vec![
                TreeNode::new("project", "示例项目 / Project").with_children(vec![
                    TreeNode::new("scenes", "场景 / Scenes").with_children(vec![
                        TreeNode::new("lunar", "月球基地.xs"),
                        TreeNode::new("studio", "展台.xs"),
                    ]),
                    TreeNode::new("assets", "资源 / Assets").with_children(vec![
                        TreeNode::new("material", "金属.xmt"),
                        TreeNode::new("readme", "README.md"),
                    ]),
                ]),
            ],
        )
        .size(420.0, 250.0),
    ));
    columns.add_child(Box::new(
        List::new(ListConfig::new().bordered(true).size(Size::Small))
            .width(420.0)
            .items(
                (1..=20)
                    .map(|n| ListItem::new(format!("asset-{n}"), format!("资源 / Asset {n:02}"))),
            )
            .height(250.0),
    ));
    root.add_child(Box::new(columns));
    root.add_child(Box::new(label(
        "表格 / Table：列排序、行选择、分页（12条程序数据）",
    )));
    root.add_child(Box::new(
        Table::new(
            TableConfig::new([
                TableColumn::new("name", "名称 / Name").width(360.0),
                TableColumn::new("type", "类型 / Type").width(220.0),
                TableColumn::new("state", "状态 / State"),
            ])
            .size(Size::Small),
        )
        .width(880.0)
        .rows((1..=12).map(|n| {
            TableRow::new(format!("row-{n}")).values([
                format!("Asset {n:02}"),
                "Mesh".to_owned(),
                "Ready".to_owned(),
            ])
        }))
        .pagination(TablePagination::new(4)),
    ));
}
