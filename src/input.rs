use crate::{
    app::{App, PAGE_SIZE, View},
    ui,
};
use sdl2::{
    controller::{Axis as PadAxis, Button as PadButton},
    event::Event,
    keyboard::Keycode,
    mouse::MouseButton,
};

pub(crate) fn handle_event(app: &mut App, event: Event) {
    match event {
        Event::Quit { .. } => app.quit = true,
        Event::KeyDown {
            keycode: Some(key),
            repeat: false,
            ..
        } => handle_key(app, key),
        Event::ControllerButtonDown { button, .. } => handle_pad(app, button, true),
        Event::ControllerButtonUp { button, .. } => handle_pad(app, button, false),
        Event::ControllerAxisMotion { axis, value, .. } => handle_trigger(app, axis, value),
        Event::MouseMotion { x, y, .. } => {
            app.mouse = (x, y);
            update_hover(app);
        }
        Event::MouseButtonDown {
            mouse_btn: MouseButton::Left,
            x,
            y,
            ..
        } => {
            app.mouse = (x, y);
            handle_mouse_click(app);
        }
        _ => {}
    }
}

pub(crate) fn handle_trigger(app: &mut App, axis: PadAxis, value: i16) {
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
    if app.session.is_none()
        && let Some(direction) = page_direction
    {
        navigate_page(app, direction);
    }
}

pub(crate) fn handle_key(app: &mut App, key: Keycode) {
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

pub(crate) fn handle_pad(app: &mut App, button: PadButton, down: bool) {
    if button == PadButton::Start {
        app.start_held = down;
    }
    if button == PadButton::Back {
        app.back_held = down;
    }
    if app.session.is_some() {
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
