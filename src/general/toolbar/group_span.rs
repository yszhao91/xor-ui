//! 原水平工具族的唯一测量与x跨度；布局和Host预算借同一默认字体Owner。
use super::*;
use std::ops::Range;

struct Slot {
    header: Option<usize>,
    members: Range<usize>,
    placement: ToolbarItemPlacement,
    style: ToolbarGroupStyle,
    members_width: f32,
    width: f32,
}
impl Slot {
    fn first(&self) -> usize {
        self.header.unwrap_or(self.members.start)
    }
}

fn slots(items: &[ToolbarItem], config: &ToolbarConfig) -> Option<Vec<Slot>> {
    if !config.padding_x.is_finite()
        || !config.gap.is_finite()
        || config.padding_x < 0.0
        || config.gap < 0.0
    {
        return None;
    }
    let fonts = crate::core::FontSystem::shared().ok();
    let mut slots = Vec::new();
    for group in super::groups::resolve_groups(items, |item| {
        item.group_presentation
            .as_ref()
            .map_or(ToolbarGroupStyle::IconAndText, |g| g.style)
    }) {
        if group.members.is_empty() {
            continue;
        }
        if let Some(header) = group.header {
            let members_width = group
                .members
                .clone()
                .map(|i| Toolbar::presented_width(&items[i], group.style))
                .sum::<f32>()
                + config.gap * group.members.len().saturating_sub(1) as f32;
            // 与原caption绘制同为默认字体/10px；不可测时不猜字符宽、不造可点几何。
            let title = fonts.as_ref()?.shape_text(&items[header].label, 10.0).width;
            let width = members_width.max(title + 8.0);
            if !title.is_finite() || title < 0.0 || !width.is_finite() {
                return None;
            }
            slots.push(Slot {
                header: Some(header),
                placement: items[header].placement,
                members: group.members,
                style: group.style,
                members_width,
                width,
            });
        } else {
            for i in group.members {
                let width = Toolbar::presented_width(&items[i], group.style);
                if !width.is_finite() {
                    return None;
                }
                slots.push(Slot {
                    header: None,
                    members: i..i + 1,
                    placement: items[i].placement,
                    style: group.style,
                    members_width: width,
                    width,
                });
            }
        }
    }
    for (i, item) in items
        .iter()
        .enumerate()
        .filter(|(_, item)| item.kind == ToolbarItemKind::Separator)
    {
        slots.push(Slot {
            header: None,
            members: i..i + 1,
            placement: item.placement,
            style: ToolbarGroupStyle::IconAndText,
            members_width: 1.0,
            width: 1.0,
        });
    }
    slots.sort_by_key(Slot::first);
    Some(slots)
}

fn in_row(slot: &Slot, config: &ToolbarConfig, context: bool) -> bool {
    config.appearance != ToolbarAppearance::Ribbon || slot.placement.is_context() == context
}

pub(super) fn measure(items: &[ToolbarItem], config: &ToolbarConfig) -> Option<f32> {
    let slots = slots(items, config)?;
    let mut width = 0.0_f32;
    for context in [false, true] {
        if context && config.appearance != ToolbarAppearance::Ribbon {
            break;
        }
        let (sum, count) = slots
            .iter()
            .filter(|slot| in_row(slot, config, context))
            .fold((0.0, 0_usize), |(sum, count), slot| {
                (sum + slot.width, count + 1)
            });
        let measured = config.padding_x * 2.0 + sum + config.gap * count.saturating_sub(1) as f32;
        if !measured.is_finite() {
            return None;
        }
        width = width.max(measured);
    }
    Some(width)
}

/// 同一plan的水平槽：标题留白不可命中，按钮仍为原28px/图文宽。
pub(super) fn layout(
    items: &[ToolbarItem],
    config: &ToolbarConfig,
    width: f32,
) -> Option<Vec<(f32, f32)>> {
    if !width.is_finite() {
        return None;
    }
    let slots = slots(items, config)?;
    let mut output = vec![(0.0, 0.0); items.len()];
    for context in [false, true] {
        if context && config.appearance != ToolbarAppearance::Ribbon {
            break;
        }
        let mut left = config.padding_x;
        let mut right = width - config.padding_x;
        for end in [false, true] {
            for step in 0..slots.len() {
                let slot = &slots[if end { slots.len() - 1 - step } else { step }];
                if !in_row(slot, config, context) || slot.placement.is_end() != end {
                    continue;
                }
                let origin = if end {
                    right -= slot.width;
                    right
                } else {
                    left
                };
                if let Some(header) = slot.header {
                    output[header] = (origin, slot.width);
                }
                let mut x = origin + (slot.width - slot.members_width) * 0.5;
                for i in slot.members.clone() {
                    let w = Toolbar::presented_width(&items[i], slot.style);
                    output[i] = (x, w);
                    x += w + config.gap;
                }
                if end {
                    right -= config.gap;
                } else {
                    left += slot.width + config.gap;
                }
            }
        }
    }
    Some(output)
}

impl Toolbar {
    /// 原Host完整工具族截断边界；reserve是原overflow额外占用，不新增执行状态。
    pub(crate) fn group_overflow_boundary(
        items: &[ToolbarItem],
        config: &ToolbarConfig,
        width: f32,
        reserve: f32,
    ) -> Option<usize> {
        if !width.is_finite() || !reserve.is_finite() || reserve < 0.0 {
            return Some(0);
        }
        let Some(slots) = slots(items, config) else {
            return Some(0);
        };
        let (fixed_width, fixed_count) = slots
            .iter()
            .filter(|slot| {
                in_row(slot, config, false)
                    && (slot.placement.is_end() || slot.placement.is_context())
            })
            .fold((0.0, 0_usize), |(sum, count), slot| {
                (sum + slot.width, count + 1)
            });
        let fixed_width = fixed_width + config.gap * fixed_count.saturating_sub(1) as f32;
        let mut used = 0.0;
        let mut last_group = None;
        for (count, slot) in slots
            .iter()
            .filter(|slot| {
                in_row(slot, config, false)
                    && !slot.placement.is_end()
                    && !slot.placement.is_context()
            })
            .enumerate()
        {
            if slot.header.is_some() {
                last_group = Some(slot.first());
            }
            let candidate = used + slot.width + if count > 0 { config.gap } else { 0.0 };
            let join = if fixed_count > 0 { config.gap } else { 0.0 };
            if config.padding_x * 2.0 + candidate + fixed_width + join + reserve > width {
                // 原策略按完整族退回；分隔线溢出不能留下半族或孤立标题。
                return Some(if items[slot.first()].kind == ToolbarItemKind::Separator {
                    last_group.unwrap_or(slot.first())
                } else {
                    slot.first()
                });
            }
            used = candidate;
        }
        None
    }
}

#[cfg(test)]
mod tests;
