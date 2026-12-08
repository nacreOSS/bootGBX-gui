mod dialog;
mod draw;
mod hit_test;
mod library_screen;
mod saves;

use crate::{
    app::{App, View},
    ui::draw::{AMBER, CYAN, GREEN, MAGENTA, MUTED_GREEN, draw_rect, draw_text, draw_text_limited},
};
use anyhow::Result;
use sdl2::{rect::Rect, render::Canvas, video::Window};

pub(crate) use hit_test::{
    game_card_at, launch_option_at, modal_cancel_at, refresh_button_at, save_row_at, tab_at,
};

pub(crate) fn draw(canvas: &mut Canvas<Window>, app: &App) -> Result<()> {
    canvas.set_draw_color(draw::BLACK);
    canvas.clear();
    draw_header(canvas, app)?;
    match app.view {
        View::Library => library_screen::draw(canvas, app)?,
        View::Saves => saves::draw(canvas, app)?,
    }
    draw_footer(canvas, app)?;
    if !app.launch_options.is_empty() {
        dialog::draw(canvas, app)?;
    }
    Ok(())
}

fn draw_header(canvas: &mut Canvas<Window>, app: &App) -> Result<()> {
    draw_rect(canvas, Rect::new(0, 0, 480, 31), CYAN, false)?;
    draw_text(canvas, "bootGBX", 14, 10, GREEN)?;
    draw_text(canvas, "GAME LIBRARY", 74, 10, AMBER)?;

    let total_saves: usize = app.games.iter().map(|game| game.saves.len()).sum();
    draw_text_limited(
        canvas,
        &format!("{} GAMES  ·  {} SAVES", app.games.len(), total_saves),
        310,
        10,
        CYAN,
        158,
    )?;

    draw_tab(canvas, 14, 37, "LIBRARY", app.view == View::Library)?;
    draw_tab(canvas, 95, 37, "SAVE VAULT", app.view == View::Saves)?;
    draw_text(canvas, "F5 RESCAN", 381, 41, MUTED_GREEN)?;
    Ok(())
}

fn draw_tab(
    canvas: &mut Canvas<Window>,
    x: i32,
    y: i32,
    label: &str,
    selected: bool,
) -> Result<()> {
    let ink = if selected { GREEN } else { CYAN };
    draw_text(canvas, label, x, y, ink)?;
    if selected {
        let width = label.chars().count() as i32 * 6 - 1;
        draw_rect(canvas, Rect::new(x, y + 10, width as u32, 2), GREEN, true)?;
    }
    Ok(())
}

fn draw_footer(canvas: &mut Canvas<Window>, app: &App) -> Result<()> {
    draw_rect(canvas, Rect::new(0, 236, 480, 1), CYAN, false)?;
    if app.session.is_some() {
        draw_text(canvas, "HOLD START + SELECT TO EXIT GAME", 98, 244, AMBER)?;
    } else {
        draw_text(canvas, "D-PAD MOVE", 12, 244, GREEN)?;
        draw_text(canvas, "A PLAY", 108, 244, AMBER)?;
        draw_text(canvas, "B BACK", 180, 244, MAGENTA)?;
        draw_text(canvas, "LB/RB TABS", 252, 244, CYAN)?;
        draw_text(canvas, "LT PREV", 348, 244, GREEN)?;
        draw_text(canvas, "RT NEXT", 426, 244, AMBER)?;
    }
    draw_text_limited(
        canvas,
        &app.message.to_ascii_uppercase(),
        12,
        258,
        MUTED_GREEN,
        456,
    )?;
    Ok(())
}
