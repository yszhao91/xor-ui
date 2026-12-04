//! interaction：复用原类型和状态，保留原执行顺序。
use super::*;

impl Slider {
    pub(super) fn get_handle_at_point(&self, point: Point) -> Option<HandleIndex> {
        let hit_radius = 14.0;

        if self.is_range {
            if let Some((start, end)) = self.range_value {
                let end_pos = self.get_handle_position(end);
                let dist_to_end =
                    ((point.x - end_pos.x).powi(2) + (point.y - end_pos.y).powi(2)).sqrt();
                if dist_to_end <= hit_radius {
                    return Some(HandleIndex::End);
                }

                let start_pos = self.get_handle_position(start);
                let dist_to_start =
                    ((point.x - start_pos.x).powi(2) + (point.y - start_pos.y).powi(2)).sqrt();
                if dist_to_start <= hit_radius {
                    return Some(HandleIndex::Start);
                }
            }
        } else {
            let handle_pos = self.get_handle_position(self.value);
            let dist = ((point.x - handle_pos.x).powi(2) + (point.y - handle_pos.y).powi(2)).sqrt();
            if dist <= hit_radius {
                return Some(HandleIndex::Single);
            }
        }

        None
    }

    pub(super) fn point_to_rail_position(&self, point: Point) -> f64 {
        let rail = self.get_rail_bounds();
        (((point.x - rail.x) / rail.width).clamp(0.0, 1.0)) as f64
    }

    pub(super) fn update_value_from_point(&mut self, point: Point, handle: HandleIndex) {
        let position = self.point_to_rail_position(point);
        let raw_value = self.position_to_value(position);
        let new_value = self.apply_step(raw_value);

        if self.is_range {
            if let Some((start, end)) = self.range_value {
                match handle {
                    HandleIndex::Start => {
                        self.range_value = Some((new_value.min(end), end));
                    }
                    HandleIndex::End => {
                        self.range_value = Some((start, new_value.max(start)));
                    }
                    _ => {}
                }
            }
        } else {
            self.value = new_value;
        }
    }

    pub(super) fn handle_pointer_event(&mut self, event: &UiEvent) -> bool {
        if self.config.disabled {
            return false;
        }

        let Some(point) = self.transform.event_point_to_local(event) else {
            return false;
        };

        if event.is_pointer_event(PointerPhase::Move) {
            if let DragState::Dragging(handle) = self.drag_state {
                self.update_value_from_point(point, handle);
                true
            } else {
                let old_hover = self.hover_handle;
                self.hover_handle = self.get_handle_at_point(point);
                old_hover != self.hover_handle
            }
        } else if event.is_primary_pointer_event(PointerPhase::Down) {
            if let Some(handle) = self.get_handle_at_point(point) {
                self.drag_state = DragState::Dragging(handle);
                self.state = InteractionState::Active;
                true
            } else {
                let rail = self.get_rail_bounds();
                if rail.contains(point) {
                    if self.is_range {
                        if let Some((start, end)) = self.range_value {
                            let position = self.point_to_rail_position(point);
                            let value = self.position_to_value(position);
                            let mid = (start + end) / 2.0;
                            let handle = if value < mid {
                                HandleIndex::Start
                            } else {
                                HandleIndex::End
                            };
                            self.update_value_from_point(point, handle);
                            self.drag_state = DragState::Dragging(handle);
                        }
                    } else {
                        self.update_value_from_point(point, HandleIndex::Single);
                        self.drag_state = DragState::Dragging(HandleIndex::Single);
                    }
                    self.state = InteractionState::Active;
                    true
                } else {
                    false
                }
            }
        } else if event.is_primary_pointer_event(PointerPhase::Up)
            || event.is_primary_pointer_event(PointerPhase::Click)
        {
            if self.drag_state != DragState::None {
                self.drag_state = DragState::None;
                self.state = InteractionState::Normal;
                true
            } else {
                false
            }
        } else {
            false
        }
    }
}
