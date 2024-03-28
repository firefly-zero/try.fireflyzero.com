use embedded_graphics::geometry::Point;
use gilrs::ev::state::AxisData;
use gilrs::*;

pub struct Input {
    gilrs:   Gilrs,
    gamepad: Option<GamepadId>,
}

impl Input {
    pub fn new() -> Self {
        Self {
            gilrs:   Gilrs::new().unwrap(),
            gamepad: None,
        }
    }
}

impl firefly_runtime::Input for Input {
    fn read_state(&mut self) -> Option<firefly_runtime::InputState> {
        while let Some(Event { id, .. }) = self.gilrs.next_event() {
            self.gamepad = Some(id);
        }
        let gamepad_id = self.gamepad?;
        let gamepad = self.gilrs.connected_gamepad(gamepad_id)?;
        let left = make_point(
            gamepad.axis_data(Axis::LeftStickX),
            gamepad.axis_data(Axis::LeftStickY),
        );
        let right = make_point(
            gamepad.axis_data(Axis::RightStickX),
            gamepad.axis_data(Axis::RightStickY),
        );
        let menu = gamepad.is_pressed(Button::Start);
        Some(firefly_runtime::InputState { left, right, menu })
    }
}

fn make_point(x: Option<&AxisData>, y: Option<&AxisData>) -> Option<Point> {
    let x = data_to_i32(x);
    let y = data_to_i32(y);
    match (x, y) {
        (Some(x), Some(y)) => Some(Point::new(x, y)),
        _ => None,
    }
}

fn data_to_i32(v: Option<&AxisData>) -> Option<i32> {
    let v = v?;
    let v = v.value();
    let r = match v {
        0.0 => 0,
        1.0 => i32::MAX,
        -1.0 => i32::MIN,
        _ => (v * (i32::MAX as f32)) as i32,
    };
    Some(r)
}
