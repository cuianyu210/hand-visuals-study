use crate::model::{DropAction, Feedback, Pose};

pub const STAGE: u8 = 1;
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

pub fn focus(base: Pose, _index: usize, _focused: Option<usize>) -> Pose {
    base
}

pub fn advance(_current: Pose, target: Pose, _dt: f32) -> Pose {
    target
}

pub fn release(_in_play_zone: bool, _can_play: bool) -> DropAction {
    DropAction::Return
}

pub fn feedback(_playable: bool, _flash: f32) -> Feedback {
    Feedback {
        outline: false,
        flash: 0.0,
    }
}
