use crate::{
    app::App,
    ui::draw::{
        AMBER, BLACK, CYAN, GREEN, MAGENTA, MUTED_GREEN, WHITE, draw_rect, draw_scroll_text,
        draw_text, draw_text_limited,
    },
};
use anyhow::Result;
use sdl2::{rect::Rect, render::Canvas, video::Window};

pub(super) fn draw(canvas: &mut Canvas<Window>, app: &App) -> Result<()> {
    draw_rect(canvas, Rect::new(54, 49, 372, 177), MAGENTA, false)?;
    draw_rect(canvas, Rect::new(56, 51, 368, 173), BLACK, true)?;
    draw_rect(canvas, Rect::new(54, 49, 372, 19), MAGENTA, true)?;
    let title = app
        .games
        .get(app.selection)
        .map(|game| game.title.to_ascii_uppercase())
        .unwrap_or_else(|| "SELECT GAME".into());
    draw_scroll_text(
        canvas,
        &title,
        65,
        56,
        BLACK,
        340,
        app.ui_started.elapsed().as_millis(),
    )?;
    draw_text(canvas, "CHOOSE A SAVE SLOT", 66, 77, CYAN)?;

    let first = app.launch_selection / 5 * 5;
    for (visible, index) in (first..app.launch_options.len()).take(5).enumerate() {
        let y = 93 + visible as i32 * 20;
        let selected = index == app.launch_selection || app.hover_launch == Some(index);
        if selected {
            draw_rect(canvas, Rect::new(64, y - 3, 352, 16), MUTED_GREEN, true)?;
        }
        let label = app.launch_options[index].label.to_ascii_uppercase();
        if selected {
            draw_scroll_text(
                canvas,
                &label,
                70,
                y,
                GREEN,
                332,
                app.ui_started.elapsed().as_millis(),
            )?;
        } else {
            draw_text_limited(canvas, &label, 70, y, WHITE, 332)?;
        }
    }
    draw_text(canvas, "A SELECT", 67, 205, GREEN)?;
    draw_text(canvas, "B / ESC CANCEL", 307, 205, AMBER)?;
    Ok(())
}
