#[path = "../src/model.rs"]
mod model;

#[allow(dead_code)]
#[path = "../../checkpoints/04-drag.rs"]
mod drag;
#[allow(dead_code)]
#[path = "../../checkpoints/05-feedback.rs"]
mod feedback;
#[allow(dead_code)]
#[path = "../../checkpoints/00-first-card.rs"]
mod first;
#[allow(dead_code)]
#[path = "../../checkpoints/02-hover.rs"]
mod hover;
#[allow(dead_code)]
#[path = "../../checkpoints/01-layout.rs"]
mod layout;
#[allow(dead_code)]
#[path = "../../checkpoints/03-motion.rs"]
mod motion;

use model::{DropAction, Pose};

#[test]
fn first_result_is_one_centered_card() {
    assert_eq!(first::STAGE, 0);
    assert_eq!(first::CARD_COUNT, 1);
    assert_eq!(first::layout(0, 1), Pose::default());
}

#[test]
fn fan_handles_single_card_and_is_symmetric() {
    assert_eq!(layout::layout(0, 1), Pose::default());
    assert_eq!(layout::layout(0, 0), Pose::default());
    for count in 2..=8 {
        for index in 0..count {
            let a = layout::layout(index, count);
            let b = layout::layout(count - index - 1, count);
            assert!((a.x + b.x).abs() < 0.0001);
            assert!((a.y - b.y).abs() < 0.0001);
            assert!((a.angle + b.angle).abs() < 0.0001);
            assert!(a.x.is_finite() && a.y.is_finite());
        }
    }
}

#[test]
fn focus_is_derived_from_base_and_can_be_removed() {
    let base = hover::layout(2, 5);
    let active = hover::focus(base, 2, Some(2));
    assert_eq!(active.y, base.y - 70.0);
    assert_eq!(active.scale, 1.0);
    assert_eq!(hover::focus(base, 2, None), base);
    assert_eq!(hover::focus(base, 2, Some(2)), active);
    let left = hover::layout(1, 5);
    let right = hover::layout(3, 5);
    assert!(hover::focus(left, 1, Some(2)).x < left.x);
    assert!(hover::focus(right, 3, Some(2)).x > right.x);
}

#[test]
fn smoothing_is_time_based_and_new_targets_replace_old_targets() {
    let start = Pose::default();
    let target = Pose { x: 100.0, ..start };
    let one_step = motion::advance(start, target, 0.1);
    let half = motion::advance(start, target, 0.05);
    let two_steps = motion::advance(half, target, 0.05);
    assert!((one_step.x - two_steps.x).abs() < 0.0001);
    assert!(one_step.x > 0.0 && one_step.x < 100.0);
    assert_eq!(motion::advance(start, target, 0.0), start);
    let reversed = Pose { x: -100.0, ..start };
    assert!(motion::advance(one_step, reversed, 0.1).x < one_step.x);
    let mut current = one_step;
    for _ in 0..120 {
        current = motion::advance(current, reversed, 1.0 / 60.0);
    }
    assert_eq!(current.x, reversed.x);
}

#[test]
fn drop_requires_both_a_valid_zone_and_a_valid_rule_result() {
    assert_eq!(drag::release(false, true), DropAction::Return);
    assert_eq!(drag::release(true, false), DropAction::Return);
    assert_eq!(drag::release(false, false), DropAction::Return);
    assert_eq!(drag::release(true, true), DropAction::Play);
}

#[test]
fn flash_is_independent_of_persistent_availability() {
    let during = feedback::feedback(true, 1.0);
    let after = feedback::feedback(true, 0.0);
    assert!(during.outline && after.outline);
    assert_eq!(during.flash, 1.0);
    assert_eq!(after.flash, 0.0);
    let blocked = feedback::feedback(false, 0.7);
    assert!(!blocked.outline);
    assert_eq!(blocked.flash, 0.7);
    assert_eq!(feedback::feedback(false, 5.0).flash, 1.0);
}
