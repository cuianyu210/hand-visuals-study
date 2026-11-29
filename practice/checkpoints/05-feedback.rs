use crate::model::{DropAction, Feedback, Pose};

pub const STAGE: u8 = 5;
pub const CARD_COUNT: usize = 5;
pub const CARD_TITLE: &str = "First card";

pub fn layout(index: usize, count: usize) -> Pose {
    let t = if count <= 1 {
        0.0
    } else {
        2.0 * index as f32 / (count - 1) as f32 - 1.0
    };
    Pose {
        x: 280.0 * t,
        y: 36.0 * t * t,
        angle: 12.0 * t,
        scale: 0.8,
    }
}

pub fn focus(mut base: Pose, index: usize, focused: Option<usize>) -> Pose {
    let Some(selected) = focused else { return base };
    if index == selected {
        base.y -= 70.0;
        base.angle = 0.0;
        base.scale = 1.0;
    } else {
        let distance = index.abs_diff(selected) as f32;
        let weight = (1.0 - distance / 4.0).max(0.0);
        base.x += if index < selected {
            -80.0 * weight
        } else {
            80.0 * weight
        };
    }
    base
}

pub fn advance(current: Pose, target: Pose, dt: f32) -> Pose {
    let weight = 1.0 - (-12.0 * dt.max(0.0)).exp();
    let approach = |a: f32, b: f32| {
        if (b - a).abs() < 0.01 {
            b
        } else {
            a + (b - a) * weight
        }
    };
    Pose {
        x: approach(current.x, target.x),
        y: approach(current.y, target.y),
        angle: approach(current.angle, target.angle),
        scale: approach(current.scale, target.scale),
    }
}

pub fn release(in_play_zone: bool, can_play: bool) -> DropAction {
    if in_play_zone && can_play {
        DropAction::Play
    } else {
        DropAction::Return
    }
}

pub fn feedback(playable: bool, flash: f32) -> Feedback {
    Feedback {
        outline: playable,
        flash: flash.clamp(0.0, 1.0),
    }
}
