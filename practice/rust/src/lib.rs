use godot::classes::notify::CanvasItemNotification;
use godot::classes::{
    Font, INode2D, InputEvent, InputEventKey, InputEventMouseButton, InputEventMouseMotion, Node2D,
    ThemeDb,
};
use godot::global::{Key, MouseButton};
use godot::prelude::*;

mod lesson;
pub mod model;

use model::{DropAction, Pose};

struct HandNotesExtension;

#[gdextension]
unsafe impl ExtensionLibrary for HandNotesExtension {}

const HAND_ORIGIN: Vector2 = Vector2::new(640.0, 560.0);
const PAPER: Color = Color::from_rgb(0.94, 0.94, 0.84);
const INK: Color = Color::from_rgb(0.12, 0.23, 0.20);
const MINT: Color = Color::from_rgb(0.52, 0.90, 0.73);

struct Card {
    id: usize,
    cost: u32,
    current: Pose,
    target: Pose,
    flash: f32,
}

struct Drag {
    id: usize,
    offset: Vector2,
}

/// The supplied view handles Godot drawing and input. Edit lesson.rs for each chapter.
#[derive(GodotClass)]
#[class(base=Node2D)]
struct HandTable {
    base: Base<Node2D>,
    cards: Vec<Card>,
    focused: Option<usize>,
    drag: Option<Drag>,
    pointer: Vector2,
    energy: u32,
    played: usize,
    message: String,
    font: Option<Gd<Font>>,
}

#[godot_api]
impl INode2D for HandTable {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            base,
            cards: Vec::new(),
            focused: None,
            drag: None,
            pointer: Vector2::new(-1000.0, -1000.0),
            energy: 3,
            played: 0,
            message: String::new(),
            font: None,
        }
    }

    fn ready(&mut self) {
        self.base_mut().set_process_input(true);
        self.font = ThemeDb::singleton().get_fallback_font();
        self.reset();
        godot_print!("Hand Notes: Rust loaded; stage {}", lesson::STAGE);
    }

    fn process(&mut self, delta: f64) {
        let dt = delta as f32;
        let focused_index = self
            .focused
            .and_then(|id| self.cards.iter().position(|card| card.id == id));
        let count = self.cards.len();
        for (index, card) in self.cards.iter_mut().enumerate() {
            card.flash = (card.flash - dt / 0.6).max(0.0);
            if self.drag.as_ref().is_some_and(|drag| drag.id == card.id) {
                continue;
            }
            let base = lesson::layout(index, count);
            card.target = lesson::focus(base, index, focused_index);
            card.current = lesson::advance(card.current, card.target, dt);
        }
        self.base_mut().queue_redraw();
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        if let Ok(mouse) = event.clone().try_cast::<InputEventMouseMotion>() {
            self.move_pointer(mouse.get_position());
        } else if let Ok(button) = event.clone().try_cast::<InputEventMouseButton>() {
            if button.get_button_index() != MouseButton::LEFT {
                return;
            }
            self.move_pointer(button.get_position());
            if button.is_pressed() && lesson::STAGE >= 4 {
                self.begin_drag();
            } else if !button.is_pressed() {
                self.finish_drag(false);
            }
        } else if let Ok(key) = event.try_cast::<InputEventKey>() {
            if !key.is_pressed() || key.is_echo() {
                return;
            }
            match key.get_keycode() {
                Key::ESCAPE => self.finish_drag(true),
                Key::R => self.reset(),
                Key::E if lesson::STAGE >= 5 => {
                    self.energy = if self.energy == 0 { 3 } else { 0 };
                    self.message = format!(
                        "Energy changed to {}. Borders show current availability.",
                        self.energy
                    );
                }
                Key::F if lesson::STAGE >= 5 => {
                    let selected = self
                        .focused
                        .or_else(|| self.cards.first().map(|card| card.id));
                    if let Some(card) = self.cards.iter_mut().find(|card| Some(card.id) == selected)
                    {
                        card.flash = 1.0;
                        self.message =
                            "One event pulse. The availability border keeps its own state.".into();
                    }
                }
                _ => {}
            }
        }
    }

    fn on_notification(&mut self, what: CanvasItemNotification) {
        if matches!(
            what,
            CanvasItemNotification::WM_WINDOW_FOCUS_OUT
                | CanvasItemNotification::APPLICATION_FOCUS_OUT
        ) {
            self.finish_drag(true);
            self.focused = None;
        }
    }

    fn draw(&mut self) {
        self.text(Vector2::new(64.0, 70.0), "HAND NOTES / RUST LAB", 18, MINT);
        self.text(
            Vector2::new(64.0, 105.0),
            &format!("STAGE {:02}", lesson::STAGE),
            24,
            PAPER,
        );
        self.text(
            Vector2::new(800.0, 70.0),
            &format!(
                "{} cards in hand   /   {} played   /   R: reset",
                self.cards.len(),
                self.played
            ),
            18,
            PAPER,
        );
        if lesson::STAGE >= 4 {
            let over = self.drag.is_some() && model::in_play_zone(self.pointer.x, self.pointer.y);
            let zone = Rect2::new(Vector2::new(260.0, 110.0), Vector2::new(760.0, 220.0));
            let color = if over {
                Color::from_rgb(0.20, 0.36, 0.29)
            } else {
                Color::from_rgb(0.13, 0.22, 0.20)
            };
            self.base_mut().draw_rect(zone, color);
            self.base_mut()
                .draw_rect_ex(zone, MINT)
                .filled(false)
                .width(if over { 3.0 } else { 1.0 })
                .done();
            self.text(Vector2::new(500.0, 215.0), "RELEASE TO PLAY", 25, MINT);
            self.text(
                Vector2::new(455.0, 250.0),
                "Release outside to return / Esc to cancel",
                17,
                PAPER,
            );
        }
        if lesson::STAGE >= 5 {
            self.text(
                Vector2::new(64.0, 150.0),
                &format!("Energy: {}", self.energy),
                18,
                MINT,
            );
            self.text(Vector2::new(64.0, 183.0), "E: 0 / 3", 16, PAPER);
            self.text(Vector2::new(64.0, 211.0), "F: event pulse", 16, PAPER);
        }
        self.text(Vector2::new(64.0, 365.0), &self.message.clone(), 18, PAPER);
        for index in self.draw_order() {
            self.draw_card(index);
        }
    }
}

#[godot_api]
impl HandTable {
    /// A small inspection API for the debugger and the engine smoke check.
    #[func]
    fn summary(&self) -> GString {
        GString::from(&format!(
            "stage={} cards={} focused={:?} dragging={} energy={} played={}",
            lesson::STAGE,
            self.cards.len(),
            self.focused,
            self.drag.is_some(),
            self.energy,
            self.played
        ))
    }

    #[func]
    fn card_position(&self, index: i32) -> Vector2 {
        self.cards
            .get(index.max(0) as usize)
            .map(|card| HAND_ORIGIN + Vector2::new(card.current.x, card.current.y))
            .unwrap_or(Vector2::ZERO)
    }

    #[func]
    fn card_feedback(&self, index: i32) -> Vector2 {
        self.cards
            .get(index.max(0) as usize)
            .map(|card| {
                let playable = lesson::STAGE < 5 || card.cost <= self.energy;
                let view = lesson::feedback(playable, card.flash);
                Vector2::new(if view.outline { 1.0 } else { 0.0 }, view.flash)
            })
            .unwrap_or(Vector2::ZERO)
    }

    fn reset(&mut self) {
        self.cards = (0..lesson::CARD_COUNT.min(8))
            .map(|id| {
                let pose = lesson::layout(id, lesson::CARD_COUNT.min(8));
                Card {
                    id,
                    cost: (id % 3 + 1) as u32,
                    current: pose,
                    target: pose,
                    flash: 0.0,
                }
            })
            .collect();
        self.focused = None;
        self.drag = None;
        self.energy = 3;
        self.played = 0;
        self.message = match lesson::STAGE {
            0 => "Change CARD_TITLE in lesson.rs, build, then run again.".into(),
            1 => "Five cards, one layout rule. Try CARD_COUNT = 1 next.".into(),
            2 => "Move the pointer over a card. Move away to restore the hand.".into(),
            3 => "Sweep across the hand. Each card follows its latest target.".into(),
            4 => "Hold a card, move it, then release. Try Esc while dragging.".into(),
            _ => "E changes availability. F triggers one independent flash.".into(),
        };
        self.base_mut().queue_redraw();
    }

    fn draw_order(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.cards.len()).collect();
        order.sort_by_key(|&index| {
            let id = self.cards[index].id;
            (
                self.drag.as_ref().is_some_and(|drag| drag.id == id) as u8,
                (self.focused == Some(id)) as u8,
                index,
            )
        });
        order
    }

    fn pick(&self, pointer: Vector2) -> Option<usize> {
        let local = pointer - HAND_ORIGIN;
        for index in self.draw_order().into_iter().rev() {
            let card = &self.cards[index];
            // Keep the focused card's original region active while it lifts.
            let retained = self.focused == Some(card.id)
                && model::contains(lesson::layout(index, self.cards.len()), local.x, local.y);
            if retained || model::contains(card.current, local.x, local.y) {
                return Some(card.id);
            }
        }
        None
    }

    fn move_pointer(&mut self, pointer: Vector2) {
        self.pointer = pointer;
        if let Some(drag) = &self.drag {
            if let Some(card) = self.cards.iter_mut().find(|card| card.id == drag.id) {
                let position = pointer + drag.offset - HAND_ORIGIN;
                card.current = Pose {
                    x: position.x,
                    y: position.y,
                    angle: 0.0,
                    scale: 1.0,
                };
                card.target = card.current;
            }
        } else if lesson::STAGE >= 2 {
            self.focused = self.pick(pointer);
        }
    }

    fn begin_drag(&mut self) {
        if self.drag.is_some() {
            return;
        }
        let Some(id) = self.pick(self.pointer) else {
            return;
        };
        if let Some(card) = self.cards.iter_mut().find(|card| card.id == id) {
            let center = HAND_ORIGIN + Vector2::new(card.current.x, card.current.y);
            self.drag = Some(Drag {
                id,
                offset: center - self.pointer,
            });
            card.current.angle = 0.0;
            card.current.scale = 1.0;
            self.focused = None;
            self.message =
                "Release inside the outlined area to play. Esc returns this card.".into();
        }
    }

    fn finish_drag(&mut self, cancelled: bool) {
        let Some(drag) = self.drag.take() else { return };
        self.focused = None;
        let Some(index) = self.cards.iter().position(|card| card.id == drag.id) else {
            return;
        };
        let can_play = lesson::STAGE < 5 || self.cards[index].cost <= self.energy;
        let in_zone = model::in_play_zone(self.pointer.x, self.pointer.y);
        let result = if cancelled {
            DropAction::Return
        } else {
            lesson::release(in_zone, can_play)
        };
        match result {
            DropAction::Play if can_play => {
                let card = self.cards.remove(index);
                if lesson::STAGE >= 5 {
                    self.energy -= card.cost;
                }
                self.played += 1;
                self.message = format!(
                    "Card {} played. Remaining cards now share a new layout.",
                    card.id + 1
                );
            }
            _ => {
                if !cancelled && in_zone && !can_play {
                    self.cards[index].flash = 1.0;
                    self.message = "Not enough energy. Card returned; press E to refill.".into();
                } else {
                    self.message = "Card returned to its current place in the hand.".into();
                }
            }
        }
    }

    fn text(&self, position: Vector2, text: &str, size: i32, color: Color) {
        if let Some(font) = &self.font {
            self.base()
                .draw_string_ex(font, position, text)
                .font_size(size)
                .modulate(color)
                .done();
        }
    }

    fn draw_card(&mut self, index: usize) {
        let card = &self.cards[index];
        let (id, cost, pose, flash) = (card.id, card.cost, card.current, card.flash);
        let playable = lesson::STAGE < 5 || cost <= self.energy;
        let view = lesson::feedback(playable, flash);
        let center = HAND_ORIGIN + Vector2::new(pose.x, pose.y);
        self.base_mut()
            .draw_set_transform_ex(center)
            .rotation(pose.angle.to_radians())
            .scale(Vector2::ONE * pose.scale)
            .done();
        let shadow = Rect2::new(Vector2::new(-74.0, -104.0), Vector2::new(160.0, 224.0));
        self.base_mut()
            .draw_rect(shadow, Color::from_rgba(0.0, 0.0, 0.0, 0.25));
        let rect = Rect2::new(Vector2::new(-80.0, -112.0), Vector2::new(160.0, 224.0));
        self.base_mut().draw_rect(rect, PAPER);
        self.base_mut()
            .draw_rect_ex(
                rect,
                if view.outline {
                    MINT
                } else {
                    Color::from_rgb(0.55, 0.65, 0.56)
                },
            )
            .filled(false)
            .width(if view.outline { 5.0 } else { 1.0 })
            .done();
        self.base_mut()
            .draw_circle(Vector2::new(0.0, -10.0), 39.0, INK);
        self.base_mut().draw_circle(
            Vector2::new(0.0, -10.0),
            20.0,
            Color::from_rgb(0.45, 0.66, 0.47),
        );
        self.text(
            Vector2::new(-63.0, -83.0),
            &format!("0{} / {}", id + 1, cost),
            17,
            INK,
        );
        let title = if id == 0 {
            lesson::CARD_TITLE
        } else {
            [
                "First card",
                "Focus",
                "Motion",
                "Echo",
                "Drift",
                "Flow",
                "Light",
                "Return",
            ][id]
        };
        self.text(Vector2::new(-62.0, 62.0), title, 20, INK);
        self.text(
            Vector2::new(-62.0, 88.0),
            if lesson::STAGE < 5 {
                "HAND NOTES"
            } else if playable {
                "READY TO PLAY"
            } else {
                "NEEDS ENERGY"
            },
            13,
            INK,
        );
        if view.flash > 0.0 {
            self.base_mut()
                .draw_rect(rect, Color::from_rgba(1.0, 0.92, 0.56, view.flash * 0.65));
        }
        self.base_mut().draw_set_transform(Vector2::ZERO);
    }
}
