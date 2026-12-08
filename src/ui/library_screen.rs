use crate::{
    app::{App, PAGE_SIZE},
    ui::draw::{
        AMBER, CYAN, GREEN, MAGENTA, MUTED_GREEN, WHITE, draw_rect, draw_scroll_text, draw_text,
        draw_text_limited,
    },
};
use anyhow::Result;
use sdl2::{pixels::Color, rect::Rect, render::Canvas, video::Window};

pub(super) fn draw(canvas: &mut Canvas<Window>, app: &App) -> Result<()> {
    let page_start = app.selection / PAGE_SIZE * PAGE_SIZE;
    for local in 0..6 {
        let index = page_start + local;
        if index >= app.games.len() {
            break;
        }
        let col = (local % 3) as i32;
        let row = (local / 3) as i32;
        let x = 16 + col * 150;
        let y = 61 + row * 76;
        let selected = index == app.selection;
        let hovered = app.hover_game == Some(index);
        let border = if selected {
            GREEN
        } else if hovered {
            MAGENTA
        } else {
            CYAN
        };
        draw_rect(canvas, Rect::new(x, y, 142, 68), border, false)?;

        draw_cartridge(canvas, x + 7, y + 8, if selected { GREEN } else { AMBER })?;
        let game = &app.games[index];
        let title = game.title.to_ascii_uppercase();
        if selected {
            draw_scroll_text(
                canvas,
                &title,
                x + 40,
                y + 10,
                WHITE,
                95,
                app.ui_started.elapsed().as_millis(),
            )?;
        } else {
            draw_text_limited(canvas, &title, x + 40, y + 10, WHITE, 95)?;
        }
        draw_text_limited(
            canvas,
            &format!(
                "{} SAVE{}· {}H{:02}M",
                game.saves.len(),
                if game.saves.len() == 1 { " " } else { "S" },
                game.playtime_seconds / 3600,
                game.playtime_seconds % 3600 / 60
            ),
            x + 40,
            y + 25,
            if game.saves.is_empty() {
                MUTED_GREEN
            } else {
                CYAN
            },
            95,
        )?;
        draw_text(
            canvas,
            "A OPEN",
            x + 40,
            y + 44,
            if selected { GREEN } else { AMBER },
        )?;
        if selected {
            draw_rect(canvas, Rect::new(x + 7, y + 57, 128, 1), MUTED_GREEN, true)?;
        }
    }

    if app.games.is_empty() {
        draw_rect(canvas, Rect::new(47, 91, 386, 94), CYAN, false)?;
        draw_text(canvas, "NO GAMES FOUND", 164, 107, AMBER)?;
        draw_text(canvas, "ADD .GBA FILES TO", 155, 130, WHITE)?;
        draw_text(canvas, &app.games_dir.display().to_string(), 64, 148, CYAN)?;
    }

    let page_count = app.games.len().max(1).div_ceil(PAGE_SIZE);
    let current_page = if app.games.is_empty() {
        0
    } else {
        page_start / PAGE_SIZE + 1
    };
    draw_text(
        canvas,
        &format!("PAGE {current_page}/{page_count}"),
        408,
        222,
        AMBER,
    )?;
    Ok(())
}

fn draw_cartridge(canvas: &mut Canvas<Window>, x: i32, y: i32, ink: Color) -> Result<()> {
    draw_rect(canvas, Rect::new(x + 2, y, 22, 3), ink, true)?;
    draw_rect(canvas, Rect::new(x, y + 3, 26, 25), ink, false)?;
    draw_rect(canvas, Rect::new(x + 4, y + 7, 18, 11), ink, false)?;
    draw_rect(canvas, Rect::new(x + 4, y + 22, 3, 5), AMBER, true)?;
    draw_rect(canvas, Rect::new(x + 10, y + 22, 3, 5), AMBER, true)?;
    draw_rect(canvas, Rect::new(x + 16, y + 22, 3, 5), AMBER, true)?;
    Ok(())
}
