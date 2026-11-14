mod display;
use core::convert::Infallible;
use display::{make_canvas, Display};
use embedded_graphics::pixelcolor::Rgb888;
use firefly_hal::*;
use firefly_runtime::*;
use wasm_bindgen::prelude::*;

static mut STATE: Option<State<'static>> = None;

struct State<'a> {
    runtime: Runtime<'a, Display, Rgb888, Infallible>,
}

fn get_state() -> &'static mut State<'static> {
    let state = unsafe { (&raw mut STATE).as_mut() }.unwrap();
    state.as_mut().unwrap()
}

#[expect(static_mut_refs)]
fn take_state() -> State<'static> {
    unsafe { STATE.take().unwrap() }
}

fn set_state(state: State<'static>) {
    unsafe { STATE = Some(state) };
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = log)]
    fn console_log(msg: &str);
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn console_error(msg: &str);
}

fn unwrap<T, E: std::fmt::Display>(r: Result<T, E>) -> T {
    match r {
        Ok(v) => v,
        Err(err) => {
            console_error(&format!("PANIC: {err}"));
            panic!("{err}");
        }
    }
}

#[wasm_bindgen(start)]
pub fn run() {
    let window = web_sys::window().expect("no window");
    let document = window.document().expect("no document");
    let context = make_canvas(&document);
    let display = Display::new(context);
    let device = DeviceImpl::new(DeviceConfig::default());
    let config = RuntimeConfig {
        next: NextApp::Launcher,
        device,
        display,
        net_handler: NetHandler::None,
    };
    let mut runtime = unwrap(Runtime::new(config));
    unwrap(runtime.start());
    set_state(State { runtime });
}

#[wasm_bindgen]
pub fn update_frame() {
    let state = get_state();
    let exit = unwrap(state.runtime.update());
    if exit {
        let state = take_state();
        // Exit requested. Finalize runtime and start a new one.
        let config = unwrap(state.runtime.finalize());
        let mut runtime = unwrap(Runtime::new(config));
        unwrap(runtime.start());
        set_state(State { runtime });
    }
}

#[wasm_bindgen]
pub fn update_input(x: f64, y: f64, buttons: f64) {
    let state = get_state();
    let device = state.runtime.device_mut();
    let mut pad = None;
    if x != 0.0 || y != 0.0 {
        pad = Some(Pad {
            x: x as i16,
            y: y as i16,
        });
    }
    device.update_input(InputState {
        pad,
        buttons: buttons as u8,
    });
}
