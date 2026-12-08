use crate::{
    app::App,
    game_catalog::SaveKind,
    ui::draw::{
        AMBER, CYAN, GREEN, MAGENTA, MUTED_GREEN, WHITE, draw_rect, draw_scroll_text, draw_text,
        draw_text_limited,
    },
};
use anyhow::Result;
use sdl2::{rect::Rect, render::Canvas, video::Window};

pub(super) fn draw(canvas: &mut Canvas<Window>, app: &App) -> Result<()> {
    let saves = app.save_list();
    draw_text(canvas, "GAME", 20, 62, AMBER)?;
    draw_text(canvas, "SAVE / STATE FILE", 178, 62, AMBER)?;
    draw_text(canvas, "TYPE", 390, 62, AMBER)?;
    draw_rect(canvas, Rect::new(16, 74, 448, 1), MUTED_GREEN, true)?;
    let first_save = app.save_selection / 8 * 8;
    for (visible, (game_index, save_index)) in
        saves.iter().copied().enumerate().skip(first_save).take(8)
    {
        let index = visible;
        let y = 82 + (index - first_save) as i32 * 17;
        let selected = index == app.save_selection;
        let game = &app.games[game_index];
        let save = &game.saves[save_index];
        if selected {
            draw_rect(canvas, Rect::new(16, y - 3, 448, 15), MUTED_GREEN, true)?;
        }
        let ink = if selected { GREEN } else { WHITE };
        let elapsed = app.ui_started.elapsed().as_millis();
        let game_title = game.title.to_ascii_uppercase();
        let save_name = format!(
            "{} {}",
            save.slot_name,
            save.path.file_name().unwrap_or_default().to_string_lossy()
        )
        .to_ascii_uppercase();
        if selected {
            draw_scroll_text(canvas, &game_title, 20, y, ink, 150, elapsed)?;
            draw_scroll_text(canvas, &save_name, 178, y, ink, 205, elapsed)?;
        } else {
            draw_text_limited(canvas, &game_title, 20, y, ink, 150)?;
            draw_text_limited(canvas, &save_name, 178, y, ink, 205)?;
        }
        draw_text_limited(
            canvas,
            &format!("{} {}K", save.kind.label(), save.bytes.div_ceil(1024)),
            390,
            y,
            if save.kind == SaveKind::Battery {
                CYAN
            } else {
                MAGENTA
            },
            78,
        )?;
    }
    if saves.is_empty() {
        draw_text(canvas, "NO SAVE FILES YET", 176, 123, AMBER)?;
        draw_text(canvas, "PLAY A GAME TO CREATE A SAVE", 111, 143, WHITE)?;
    }
    let page_count = saves.len().max(1).div_ceil(8);
    let page = if saves.is_empty() {
        0
    } else {
        first_save / 8 + 1
    };
    draw_text(canvas, "A LOAD GAME / SAVE SLOT", 20, 222, GREEN)?;
    draw_text(
        canvas,
        &format!("PAGE {page}/{page_count}"),
        408,
        222,
        AMBER,
    )?;
    Ok(())
}
