mod app;
mod game_catalog;
mod input;
mod session;
mod ui;

use std::{env, time::Duration};

use anyhow::{Context, Result};
use app::App;
use sdl2::{controller::GameController, event::Event};

const WIDTH: u32 = 480;
const HEIGHT: u32 = 270;

fn main() -> Result<()> {
    if env::var_os("SDL_VIDEODRIVER").is_none() {
        // Cage exports WAYLAND_DISPLAY; this keeps the intended backend explicit.
        unsafe { env::set_var("SDL_VIDEODRIVER", "wayland") };
    }
    sdl2::hint::set("SDL_RENDER_SCALE_QUALITY", "0");
    sdl2::hint::set("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1");
    let sdl = sdl2::init().map_err(anyhow::Error::msg)?;
    let video = sdl.video().map_err(anyhow::Error::msg)?;
    let window = video
        .window("bootGBX-gui", WIDTH, HEIGHT)
        .position_centered()
        .allow_highdpi()
        .fullscreen_desktop()
        .build()
        .context("create SDL fullscreen window")?;
    let mut canvas = window
        .into_canvas()
        .present_vsync()
        .build()
        .context("create SDL renderer")?;
    canvas
        .set_logical_size(WIDTH, HEIGHT)
        .context("set logical UI resolution")?;

    let controller_subsystem = sdl.game_controller().map_err(anyhow::Error::msg)?;
    let mut controllers: Vec<GameController> =
        (0..controller_subsystem.num_joysticks().unwrap_or(0))
            .filter(|&index| controller_subsystem.is_game_controller(index))
            .filter_map(|index| controller_subsystem.open(index).ok())
            .collect();
    let mut event_pump = sdl.event_pump().map_err(anyhow::Error::msg)?;
    let mut app = App::new()?;

    while !app.quit {
        app.poll_game();
        app.poll_exit_chord();
        ui::draw(&mut canvas, &app)?;
        canvas.present();

        for event in event_pump.poll_iter() {
            if let Event::ControllerDeviceAdded { which, .. } = event {
                if let Ok(controller) = controller_subsystem.open(which) {
                    controllers.push(controller);
                }
            } else {
                input::handle_event(&mut app, event);
            }
        }
        std::thread::sleep(Duration::from_millis(8));
    }
    drop(controllers);
    Ok(())
}
