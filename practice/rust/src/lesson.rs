use crate::model::{DropAction, Feedback, Pose};

pub const STAGE: u8 = 0;
pub const CARD_COUNT: usize = 1;
pub const CARD_TITLE: &str = "First card";

pub fn layout(_index: usize, _count: usize) -> Pose {
    Pose::default()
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
