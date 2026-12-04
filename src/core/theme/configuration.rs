//! configuration：复用原类型和状态，保留原执行顺序。
use super::*;

impl Theme {
    /// 创建浅色主题
    pub fn light() -> Self {
        Self {
            colors: ColorPalette::light(),
            fonts: FontConfig::default_config(),
            spacing: Spacing::default_spacing(),
            border_radius: BorderRadius::default_radius(),
            shadows: ShadowConfig::light_shadow(),
            motion: MotionConfig::default_config(),
            component_size: ComponentSizeConfig {
                height: ComponentHeight {
                    xs: 16.0,
                    sm: 24.0,
                    md: 32.0,
                    lg: 40.0,
                },
                control_height: ControlHeight {
                    xs: 24.0,
                    sm: 28.0,
                    md: 32.0,
                    lg: 40.0,
                    xl: 48.0,
                },
            },
            rtl: false,
        }
    }

    /// 创建深色主题
    pub fn dark() -> Self {
        Self {
            colors: ColorPalette::dark(),
            fonts: FontConfig::default_config(),
            spacing: Spacing::default_spacing(),
            border_radius: BorderRadius::default_radius(),
            shadows: ShadowConfig::dark_shadow(),
            motion: MotionConfig::default_config(),
            component_size: ComponentSizeConfig {
                height: ComponentHeight {
                    xs: 16.0,
                    sm: 24.0,
                    md: 32.0,
                    lg: 40.0,
                },
                control_height: ControlHeight {
                    xs: 24.0,
                    sm: 28.0,
                    md: 32.0,
                    lg: 40.0,
                    xl: 48.0,
                },
            },
            rtl: false,
        }
    }

    /// 创建紧凑主题
    pub fn compact() -> Self {
        let mut theme = Self::light();
        theme.component_size.height = ComponentHeight {
            xs: 14.0,
            sm: 20.0,
            md: 28.0,
            lg: 36.0,
        };
        theme.component_size.control_height = ControlHeight {
            xs: 20.0,
            sm: 24.0,
            md: 28.0,
            lg: 36.0,
            xl: 44.0,
        };
        theme
    }

    /// 获取组件高度
    pub fn get_height(&self, size: Size) -> f32 {
        match size {
            Size::Small => self.component_size.height.sm,
            Size::Middle => self.component_size.height.md,
            Size::Large => self.component_size.height.lg,
        }
    }

    /// 获取控件高度
    pub fn get_control_height(&self, size: Size) -> f32 {
        match size {
            Size::Small => self.component_size.control_height.sm,
            Size::Middle => self.component_size.control_height.md,
            Size::Large => self.component_size.control_height.lg,
        }
    }

    /// 合并主题配置
    pub fn merge(&mut self, other: &Theme) {
        // 浅拷贝所有字段
        self.colors = other.colors.clone();
        self.fonts = other.fonts.clone();
        self.spacing = other.spacing;
        self.border_radius = other.border_radius;
        self.shadows = other.shadows.clone();
        self.motion = other.motion.clone();
        self.component_size = other.component_size.clone();
        self.rtl = other.rtl;
    }
}
