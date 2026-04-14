use godot::classes::{ISprite2D, Sprite2D};
use godot::prelude::*;

// This is your extension
struct {{rust_type_name}};

#[gdextension]
unsafe impl ExtensionLibrary for {{rust_type_name}} {}

// The following is just a barebones example taken from the book
#[derive(GodotClass)]
#[class(base=Sprite2D)]
pub struct Player {
    base: Base<Sprite2D>,
    speed: f64,
    angular_speed: f64,
}

#[godot_api]
impl ISprite2D for Player {
    fn init(base: Base<Self::Base>) -> Self {
        godot_print!("Hello, world!");
        Self {
            base,
            speed: 400.0,
            angular_speed: std::f64::consts::PI,
        }
    }

    fn physics_process(&mut self, delta: f64) {
        // Equivalent to:
        // rotation += angular_speed * delta
        let radians = (self.angular_speed * delta) as f32;
        self.base_mut().rotate(radians);

        let rotation = self.base().get_rotation();
        let velocity = Vector2::UP.rotated(rotation)* self.speed as f32;
        self.base_mut().translate(velocity * delta as f32);
    }
}

#[godot_api]
impl Player {
    #[func]
    fn increase_speed(&mut self, amount: f64) {
        self.speed += amount;
        self.signals().speed_increased().emit();
    }

    #[signal]
    fn speed_increased();
}
