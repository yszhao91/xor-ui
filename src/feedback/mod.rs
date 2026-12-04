// feedback/mod.rs
// Feedback 模块 - 反馈组件

pub mod alert;
#[cfg(feature = "experimental-api")]
pub mod badge;
pub mod drawer;
#[cfg(feature = "experimental-api")]
pub mod empty;
#[cfg(feature = "experimental-api")]
pub mod float_button;
#[cfg(feature = "experimental-api")]
pub mod message;
pub mod modal;
#[cfg(feature = "experimental-api")]
pub mod notification;
#[cfg(feature = "experimental-api")]
pub mod progress;
#[cfg(feature = "experimental-api")]
pub mod result;
#[cfg(feature = "experimental-api")]
pub mod skeleton;
#[cfg(feature = "experimental-api")]
pub mod spin;
pub mod tooltip;

pub use alert::{Alert, AlertConfig, AlertStyle};
#[cfg(feature = "experimental-api")]
pub use badge::{Badge, BadgeConfig, BadgeStatus};
pub use drawer::{Drawer, DrawerAction, DrawerConfig, DrawerPlacement};
#[cfg(feature = "experimental-api")]
pub use empty::{Empty, EmptyConfig, EmptyImage};
#[cfg(feature = "experimental-api")]
pub use float_button::{
    FloatButton, FloatButtonAction, FloatButtonConfig, FloatButtonShape, FloatButtonType,
};
#[cfg(feature = "experimental-api")]
pub use message::{Message, MessageConfig, MessageManager};
pub use modal::{
    FooterButton, Modal, ModalAction, ModalConfig, ModalFooter, ModalFuncProps, ModalType,
};
#[cfg(feature = "experimental-api")]
pub use notification::{
    Notification, NotificationAction, NotificationConfig, NotificationPlacement, NotificationType,
};
#[cfg(feature = "experimental-api")]
pub use progress::{LineCap, Progress, ProgressConfig, ProgressStatus, ProgressType};
#[cfg(feature = "experimental-api")]
pub use result::{Result, ResultConfig, ResultStatus};
#[cfg(feature = "experimental-api")]
pub use skeleton::{
    Skeleton, SkeletonAvatar, SkeletonAvatarShape, SkeletonButton, SkeletonButtonShape,
    SkeletonConfig, SkeletonImage, SkeletonParagraph,
};
#[cfg(feature = "experimental-api")]
pub use spin::{Spin, SpinConfig, SpinIndicator};
pub use tooltip::{Tooltip, TooltipConfig, TooltipPlacement, TooltipTrigger};
