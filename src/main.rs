mod library;
mod ui;

use std::{
    env,
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

use anyhow::{Context, Result};
use library::{Game, LaunchOption, SaveKind, scan_games};
use sdl2::{
    controller::{Axis as PadAxis, Button as PadButton, GameController},
    event::Event,
    keyboard::Keycode,
    mouse::MouseButton,
};

const WIDTH: u32 = 480;
const HEIGHT: u32 = 270;
const PAGE_SIZE: usize = 6;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum View {
    Library,
    Saves,
}

struct App {
    games_dir: PathBuf,
    saves_dir: PathBuf,
    emulator: String,
    games: Vec<Game>,
    ui_started: Instant,
    view: View,
    selection: usize,
    save_selection: usize,
    launch_options: Vec<LaunchOption>,
    launch_selection: usize,
    message: String,
    mouse: (i32, i32),
    hover_game: Option<usize>,
    hover_launch: Option<usize>,
    quit: bool,
    child: Option<Child>,
    active_playtime: Option<ActivePlaytime>,
    start_held: bool,
    back_held: bool,
    left_trigger_pressed: bool,
    right_trigger_pressed: bool,
    exit_chord_since: Option<Instant>,
    exit_chord_sent: bool,
}

struct ActivePlaytime {
    game_path: PathBuf,
    save_dir: PathBuf,
    base_seconds: u64,
    started: Instant,
    last_saved_elapsed: u64,
}

impl App {
    fn new() -> Result<Self> {
        let data_root = env::var_os("BOOTGBX_DATA_DIR")
            .map(PathBuf::from)
            .or_else(|| dirs::data_local_dir().map(|path| path.join("bootgbx")))
            .unwrap_or_else(|| PathBuf::from("./bootgbx-data"));
        let games_dir = env::var_os("BOOTGBX_GAMES_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| data_root.join("games"));
        let saves_dir = env::var_os("BOOTGBX_SAVES_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| data_root.join("saves"));
        std::fs::create_dir_all(&games_dir)
            .with_context(|| format!("create games directory {}", games_dir.display()))?;
        std::fs::create_dir_all(&saves_dir)
            .with_context(|| format!("create saves directory {}", saves_dir.display()))?;

        let mut app = Self {
            games_dir,
            saves_dir,
            emulator: env::var("BOOTGBX_EMULATOR").unwrap_or_else(|_| "mgba".into()),
            games: Vec::new(),
            ui_started: Instant::now(),
            view: View::Library,
            selection: 0,
            save_selection: 0,
            launch_options: Vec::new(),
            launch_selection: 0,
            message: "READY · INSERT GAMES INTO THE LIBRARY".into(),
            mouse: (-1, -1),
            hover_game: None,
            hover_launch: None,
            quit: false,
            child: None,
            active_playtime: None,
            start_held: false,
            back_held: false,
            left_trigger_pressed: false,
            right_trigger_pressed: false,
            exit_chord_since: None,
            exit_chord_sent: false,
        };
        app.refresh();
        Ok(app)
    }

    fn refresh(&mut self) {
        let selected = self.games.get(self.selection).map(|game| game.path.clone());
        self.games = scan_games(&self.games_dir, &self.saves_dir);
        self.selection = selected
            .and_then(|path| self.games.iter().position(|game| game.path == path))
            .unwrap_or_else(|| self.selection.min(self.games.len().saturating_sub(1)));
        self.save_selection = self
            .save_list()
            .len()
            .checked_sub(1)
            .map(|last| self.save_selection.min(last))
            .unwrap_or(0);
        self.message = format!("{} GAME(S) READY · F5 TO RESCAN", self.games.len());
    }

    fn save_list(&self) -> Vec<(usize, usize)> {
        self.games
            .iter()
            .enumerate()
            .flat_map(|(game_index, game)| {
                game.saves
                    .iter()
                    .enumerate()
                    .map(move |(save_index, _)| (game_index, save_index))
            })
            .collect()
    }

    fn begin_launch(&mut self, game_index: usize) {
        if game_index >= self.games.len() || self.child.is_some() {
            return;
        }
        self.selection = game_index;
        self.launch_options = self.build_launch_options(game_index);
        self.launch_selection = 0;
        self.hover_launch = None;
    }

    fn build_launch_options(&self, game_index: usize) -> Vec<LaunchOption> {
        let Some(game) = self.games.get(game_index) else {
            return Vec::new();
        };
        let mut slots: Vec<(String, PathBuf)> = Vec::new();
        for save in &game.saves {
            if !slots.iter().any(|(_, path)| path == &save.slot_dir) {
                slots.push((save.slot_name.clone(), save.slot_dir.clone()));
            }
        }
        slots.sort_by_key(|(name, _)| {
            name.strip_prefix("slot-")
                .and_then(|number| number.parse::<usize>().ok())
                .unwrap_or(usize::MAX)
        });

        let mut options = Vec::new();
        for (slot_name, slot_dir) in slots {
            let slot_saves: Vec<_> = game
                .saves
                .iter()
                .filter(|save| save.slot_dir == slot_dir)
                .collect();
            if slot_saves.iter().any(|save| save.kind == SaveKind::Battery) {
                options.push(LaunchOption {
                    label: format!("CONTINUE · {slot_name}"),
                    save_dir: slot_dir.clone(),
                    state_path: None,
                    is_new: false,
                });
            }
            for save in slot_saves
                .into_iter()
                .filter(|save| save.kind == SaveKind::State)
            {
                options.push(LaunchOption {
                    label: format!(
                        "LOAD {} · {}",
                        save.path.file_name().unwrap_or_default().to_string_lossy(),
                        slot_name
                    ),
                    save_dir: slot_dir.clone(),
                    state_path: Some(save.path.clone()),
                    is_new: false,
                });
            }
        }

        let next_slot = std::fs::read_dir(&game.save_dir)
            .into_iter()
            .flatten()
            .filter_map(|entry| entry.ok())
            .filter_map(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .strip_prefix("slot-")
                    .and_then(|number| number.parse::<usize>().ok())
            })
            .max()
            .unwrap_or(0)
            + 1;
        options.push(LaunchOption {
            label: format!("START NEW · SLOT-{next_slot:02}"),
            save_dir: game.save_dir.join(format!("slot-{next_slot:02}")),
            state_path: None,
            is_new: true,
        });
        options
    }

    fn launch_selected(&mut self) {
        if self.child.is_some() {
            return;
        }
        let Some(game) = self.games.get(self.selection) else {
            return;
        };
        let Some(option) = self.launch_options.get(self.launch_selection).cloned() else {
            return;
        };
        let game_path = game.path.clone();
        let game_save_dir = game.save_dir.clone();
        let base_playtime = game.playtime_seconds;
        if option.is_new
            && let Err(error) = std::fs::create_dir_all(&option.save_dir)
        {
            self.message = format!("COULD NOT CREATE SLOT: {error}");
            return;
        }

        let mut command = Command::new(&self.emulator);
        command
            .env("SDL_VIDEODRIVER", "wayland")
            .env("SDL_AUDIODRIVER", "alsa")
            .arg("-C")
            .arg(format!("savegamePath={}", option.save_dir.display()))
            .arg("-C")
            .arg(format!("savestatePath={}", option.save_dir.display()));
        if let Some(state_path) = option.state_path {
            command.arg("-t").arg(state_path);
        }
        let result = command
            .arg("--fullscreen")
            .arg(&game_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        match result {
            Ok(child) => {
                self.child = Some(child);
                self.active_playtime = Some(ActivePlaytime {
                    game_path,
                    save_dir: game_save_dir,
                    base_seconds: base_playtime,
                    started: Instant::now(),
                    last_saved_elapsed: 0,
                });
                self.message = format!("PLAYING · {}", self.games[self.selection].title);
                self.launch_options.clear();
            }
            Err(error) => self.message = format!("COULD NOT START {}: {error}", self.emulator),
        }
    }

    fn poll_game(&mut self) {
        let Some(child) = &mut self.child else {
            return;
        };
        match child.try_wait() {
            Ok(Some(status)) => {
                self.persist_active_playtime(true);
                self.child = None;
                self.active_playtime = None;
                self.message = if status.success() {
                    "GAME CLOSED · BACK IN LIBRARY".into()
                } else {
                    format!("GAME EXITED · {status}")
                };
                self.refresh_saves_only();
            }
            Ok(None) => self.persist_active_playtime(false),
            Err(error) => {
                self.persist_active_playtime(true);
                self.message = format!("COULD NOT CHECK GAME PROCESS: {error}");
                self.child = None;
                self.active_playtime = None;
            }
        }
    }

    fn persist_active_playtime(&mut self, force: bool) {
        let update = {
            let Some(active) = self.active_playtime.as_mut() else {
                return;
            };
            let elapsed = active.started.elapsed().as_secs();
            if elapsed <= active.last_saved_elapsed
                || (!force && elapsed - active.last_saved_elapsed < 30)
            {
                return;
            }
            (
                active.game_path.clone(),
                active.save_dir.clone(),
                active.base_seconds.saturating_add(elapsed),
                elapsed,
            )
        };

        let (game_path, save_dir, total_seconds, elapsed) = update;
        let path = save_dir.join(".playtime-seconds");
        let temp_path = save_dir.join(format!(".playtime-seconds.tmp-{}", std::process::id()));
        let write_result = std::fs::write(&temp_path, format!("{total_seconds}\n"))
            .and_then(|()| std::fs::rename(&temp_path, &path));
        match write_result {
            Ok(()) => {
                if let Some(active) = self.active_playtime.as_mut() {
                    active.last_saved_elapsed = elapsed;
                }
                if let Some(game) = self.games.iter_mut().find(|game| game.path == game_path) {
                    game.playtime_seconds = total_seconds;
                }
            }
            Err(error) => {
                let _ = std::fs::remove_file(&temp_path);
                self.message = format!("COULD NOT SAVE PLAYTIME: {error}");
            }
        }
    }

    fn poll_exit_chord(&mut self) {
        if self.start_held && self.back_held {
            let started = self.exit_chord_since.get_or_insert_with(Instant::now);
            if !self.exit_chord_sent
                && started.elapsed() >= Duration::from_millis(650)
                && let Some(child) = &self.child
            {
                // SDL turns SIGTERM into an SDL_QUIT event so mGBA can flush saves.
                let result = unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGTERM) };
                if result == 0 {
                    self.exit_chord_sent = true;
                    self.message = "CLOSING GAME · SAVING".into();
                }
            }
        } else {
            self.exit_chord_since = None;
            self.exit_chord_sent = false;
        }
    }

    fn refresh_saves_only(&mut self) {
        self.games = scan_games(&self.games_dir, &self.saves_dir);
        self.save_selection = self
            .save_list()
            .len()
            .checked_sub(1)
            .map(|last| self.save_selection.min(last))
            .unwrap_or(0);
    }
}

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
            match event {
                Event::Quit { .. } => app.quit = true,
                Event::KeyDown {
                    keycode: Some(key),
                    repeat: false,
                    ..
                } => handle_key(&mut app, key),
                Event::ControllerDeviceAdded { which, .. } => {
                    if let Ok(controller) = controller_subsystem.open(which) {
                        controllers.push(controller);
                    }
                }
                Event::ControllerButtonDown { button, .. } => handle_pad(&mut app, button, true),
                Event::ControllerButtonUp { button, .. } => handle_pad(&mut app, button, false),
                Event::ControllerAxisMotion { axis, value, .. } => {
                    handle_trigger(&mut app, axis, value)
                }
                Event::MouseMotion { x, y, .. } => {
                    app.mouse = (x, y);
                    update_hover(&mut app);
                }
                Event::MouseButtonDown {
                    mouse_btn: MouseButton::Left,
                    x,
                    y,
                    ..
                } => {
                    app.mouse = (x, y);
                    handle_mouse_click(&mut app);
                }
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(8));
    }
    drop(controllers);
    Ok(())
}

fn handle_trigger(app: &mut App, axis: PadAxis, value: i16) {
    const PRESSED_THRESHOLD: i16 = 16_000;
    let pressed = value > PRESSED_THRESHOLD;
    let page_direction = match axis {
        PadAxis::TriggerLeft => {
            let just_pressed = pressed && !app.left_trigger_pressed;
            app.left_trigger_pressed = pressed;
            just_pressed.then_some(-1)
        }
        PadAxis::TriggerRight => {
            let just_pressed = pressed && !app.right_trigger_pressed;
            app.right_trigger_pressed = pressed;
            just_pressed.then_some(1)
        }
        _ => None,
    };
    if app.child.is_none()
        && let Some(direction) = page_direction
    {
        navigate_page(app, direction);
    }
}

fn handle_key(app: &mut App, key: Keycode) {
    match key {
        Keycode::Escape => {
            if !app.launch_options.is_empty() {
                app.launch_options.clear();
            } else if app.view == View::Saves {
                app.view = View::Library;
            }
        }
        Keycode::Up => move_selection(app, 0, -1),
        Keycode::Down => move_selection(app, 0, 1),
        Keycode::Left => move_selection(app, -1, 0),
        Keycode::Right => move_selection(app, 1, 0),
        Keycode::Return | Keycode::Space => confirm(app),
        Keycode::Tab => switch_view(app),
        Keycode::F5 => app.refresh(),
        Keycode::G => app.view = View::Library,
        Keycode::S => app.view = View::Saves,
        Keycode::PageUp => navigate_page(app, -1),
        Keycode::PageDown => navigate_page(app, 1),
        _ => {}
    }
}

fn handle_pad(app: &mut App, button: PadButton, down: bool) {
    if button == PadButton::Start {
        app.start_held = down;
    }
    if button == PadButton::Back {
        app.back_held = down;
    }
    if app.child.is_some() {
        return;
    }
    if !down {
        return;
    }
    match button {
        PadButton::DPadUp => move_selection(app, 0, -1),
        PadButton::DPadDown => move_selection(app, 0, 1),
        PadButton::DPadLeft => move_selection(app, -1, 0),
        PadButton::DPadRight => move_selection(app, 1, 0),
        PadButton::LeftShoulder => app.view = View::Library,
        PadButton::RightShoulder => app.view = View::Saves,
        PadButton::A | PadButton::Start => confirm(app),
        PadButton::B => {
            if !app.launch_options.is_empty() {
                app.launch_options.clear();
            } else if app.view == View::Saves {
                app.view = View::Library;
            }
        }
        _ => {}
    }
}

fn navigate_page(app: &mut App, direction: isize) {
    let (count, page_size) = match app.view {
        View::Library => (app.games.len(), PAGE_SIZE),
        View::Saves => (app.save_list().len(), 8),
    };
    if count == 0 {
        return;
    }

    let selection = match app.view {
        View::Library => &mut app.selection,
        View::Saves => &mut app.save_selection,
    };
    let current_page = *selection / page_size;
    let last_page = count.div_ceil(page_size) - 1;
    let next_page = (current_page as isize + direction).clamp(0, last_page as isize) as usize;
    let offset = *selection % page_size;
    *selection = (next_page * page_size + offset).min(count - 1);
}

fn move_selection(app: &mut App, dx: isize, dy: isize) {
    if !app.launch_options.is_empty() {
        let count = app.launch_options.len();
        if count > 0 {
            app.launch_selection =
                (app.launch_selection as isize + dy + dx).rem_euclid(count as isize) as usize;
        }
        return;
    }
    match app.view {
        View::Library if !app.games.is_empty() => {
            let current_page_start = app.selection / PAGE_SIZE * PAGE_SIZE;
            let page_len = (app.games.len() - current_page_start).min(PAGE_SIZE);
            let local = app.selection - current_page_start;
            let target = if dx != 0 {
                (local as isize + dx).rem_euclid(page_len as isize) as usize
            } else {
                let candidate = local as isize + dy * 3;
                if candidate >= 0 && (candidate as usize) < page_len {
                    candidate as usize
                } else {
                    local
                }
            };
            app.selection = current_page_start + target;
        }
        View::Saves => {
            let count = app.save_list().len();
            if count > 0 {
                app.save_selection =
                    (app.save_selection as isize + dy + dx).rem_euclid(count as isize) as usize;
            }
        }
        _ => {}
    }
}

fn confirm(app: &mut App) {
    if !app.launch_options.is_empty() {
        app.launch_selected();
    } else if app.view == View::Library {
        app.begin_launch(app.selection);
    } else if let Some((game_index, _)) = app.save_list().get(app.save_selection).copied() {
        app.view = View::Library;
        app.begin_launch(game_index);
    }
}

fn switch_view(app: &mut App) {
    if app.view == View::Library {
        app.view = View::Saves;
    } else {
        app.view = View::Library;
    }
}

fn update_hover(app: &mut App) {
    app.hover_game = None;
    app.hover_launch = None;
    let (x, y) = app.mouse;
    if !app.launch_options.is_empty() {
        if let Some(index) =
            ui::launch_option_at(x, y, app.launch_options.len(), app.launch_selection)
        {
            app.hover_launch = Some(index);
            app.launch_selection = index;
        }
    } else if app.view == View::Library {
        if let Some(index) = ui::game_card_at(x, y, app.games.len(), app.selection) {
            app.hover_game = Some(index);
            app.selection = index;
        }
    } else if let Some(index) = ui::save_row_at(x, y, app.save_list().len(), app.save_selection) {
        app.save_selection = index;
    }
}

fn handle_mouse_click(app: &mut App) {
    let (x, y) = app.mouse;
    if !app.launch_options.is_empty() {
        if let Some(index) =
            ui::launch_option_at(x, y, app.launch_options.len(), app.launch_selection)
        {
            app.launch_selection = index;
            app.launch_selected();
        } else if ui::modal_cancel_at(x, y) {
            app.launch_options.clear();
        }
    } else if let Some(view) = ui::tab_at(x, y) {
        app.view = view;
    } else if app.view == View::Library {
        if let Some(index) = ui::game_card_at(x, y, app.games.len(), app.selection) {
            app.begin_launch(index);
        } else if ui::refresh_button_at(x, y) {
            app.refresh();
        }
    } else if app.view == View::Saves
        && let Some(index) = ui::save_row_at(x, y, app.save_list().len(), app.save_selection)
    {
        app.save_selection = index;
        confirm(app);
    }
}
