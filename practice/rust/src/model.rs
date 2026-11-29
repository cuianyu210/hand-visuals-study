//! Small engine-independent values used by the lesson and by the view.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub x: f32,
    pub y: f32,
    /// Degrees. The hand's local origin is at the bottom center of the table.
    pub angle: f32,
    pub scale: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            angle: 0.0,
            scale: 0.8,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropAction {
    Return,
    Play,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feedback {
    pub outline: bool,
    pub flash: f32,
}

/// Rotation-aware hit testing against the visible card, not its target pose.
pub fn contains(pose: Pose, x: f32, y: f32) -> bool {
    let dx = x - pose.x;
    let dy = y - pose.y;
    let radians = -pose.angle.to_radians();
    let local_x = (dx * radians.cos() - dy * radians.sin()) / pose.scale;
    let local_y = (dx * radians.sin() + dy * radians.cos()) / pose.scale;
    local_x.abs() <= 80.0 && local_y.abs() <= 112.0
}

pub fn in_play_zone(x: f32, y: f32) -> bool {
    (260.0..=1020.0).contains(&x) && (110.0..=330.0).contains(&y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_test_uses_rotation_and_scale() {
        let card = Pose {
            x: 100.0,
            y: 200.0,
            angle: 90.0,
            scale: 0.5,
        };
        assert!(contains(card, 150.0, 200.0));
        assert!(!contains(card, 100.0, 245.0));
    }

    #[test]
    fn drop_zone_has_finite_horizontal_and_vertical_bounds() {
        assert!(in_play_zone(640.0, 220.0));
        assert!(!in_play_zone(100.0, 220.0));
        assert!(!in_play_zone(640.0, 500.0));
    }
}
