//! Icon 图标组件展示
use xor_ui::core::theme::Size;
use xor_ui::core::{ComponentColor, IconPosition, SemanticColor};
use xor_ui::general::{Button, ButtonConfig, ButtonVariant, Icon};
use xor_ui::layout::{Dimension, FlexBox, FlexDirection, FlexWrap, VBox};

use super::layout_helpers::*;

pub struct IconShowcase {
    pub container: VBox,
}

impl IconShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Icon 图标",
            "语义化的矢量图形。Icon 组件使用 Lucide 图标库，提供了 245+ 个常用图标。",
        );

        // 基础用法
        let basic_section = create_example_section(
            "基础用法",
            "Icon 通常与 Button 等组件配合使用。以下是一些常用图标的示例：",
        );
        container.add_child(Box::new(basic_section));

        // 图标按钮示例行
        let mut icon_row = FlexBox::new(Dimension::Percent(100.0), Dimension::Auto)
            .direction(FlexDirection::Row)
            .gap(ShowcaseSpacing::MEDIUM)
            .flex_wrap(FlexWrap::Wrap);

        // 搜索图标
        icon_row.add_child(Box::new(
            Button::new(
                ButtonConfig::new("Search")
                    .color(ComponentColor::Semantic(SemanticColor::Primary))
                    .variant(ButtonVariant::Solid)
                    .size(Size::Middle)
                    .lucide_icon(Icon::Search)
                    .icon_position(IconPosition::Left),
            )
            .size(120.0, 32.0),
        ));

        // 下载图标
        icon_row.add_child(Box::new(
            Button::new(
                ButtonConfig::new("Download")
                    .color(ComponentColor::Semantic(SemanticColor::Success))
                    .variant(ButtonVariant::Solid)
                    .size(Size::Middle)
                    .lucide_icon(Icon::Download)
                    .icon_position(IconPosition::Left),
            )
            .size(120.0, 32.0),
        ));

        // 设置图标
        icon_row.add_child(Box::new(
            Button::new(
                ButtonConfig::new("Settings")
                    .variant(ButtonVariant::Outlined)
                    .size(Size::Middle)
                    .lucide_icon(Icon::Settings)
                    .icon_position(IconPosition::Left),
            )
            .size(120.0, 32.0),
        ));

        // 删除图标
        icon_row.add_child(Box::new(
            Button::new(
                ButtonConfig::new("Delete")
                    .color(ComponentColor::Semantic(SemanticColor::Error))
                    .variant(ButtonVariant::Outlined)
                    .size(Size::Middle)
                    .lucide_icon(Icon::Trash2)
                    .icon_position(IconPosition::Left),
            )
            .size(120.0, 32.0),
        ));

        container.add_child(Box::new(icon_row));

        // 可用图标说明
        let available_section = create_example_section(
            "可用图标",
            "Icon 枚举提供了 245+ 个 Lucide 图标，包括：Home, User, Settings, Search, Menu, Close, Check, ArrowRight, Plus, Minus, Edit, Delete, Save, Download, Upload, Star, Heart, Bell, Mail, Phone, Calendar, Clock, Camera, File, Folder, Lock, Eye, Info, Alert, Share, Copy, Play, Pause, Volume, Wifi, Battery, ShoppingCart, CreditCard, Message, Inbox, Trash, Filter, Grid, List, Code, Database, Server 等。",
        );
        container.add_child(Box::new(available_section));

        container.layout_children();

        Self { container }
    }
}
