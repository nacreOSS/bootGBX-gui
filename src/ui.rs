use anyhow::Result;
use sdl2::{pixels::Color, rect::Rect, render::Canvas, video::Window};

use crate::{App, View};

const BLACK: Color = Color::RGB(0, 0, 0);
const GREEN: Color = Color::RGB(40, 255, 112);
const CYAN: Color = Color::RGB(0, 236, 255);
const MAGENTA: Color = Color::RGB(255, 64, 220);
const AMBER: Color = Color::RGB(255, 174, 48);
const WHITE: Color = Color::RGB(232, 244, 222);
const MUTED_GREEN: Color = Color::RGB(0, 112, 48);

pub(crate) fn draw(canvas: &mut Canvas<Window>, app: &App) -> Result<()> {
    canvas.set_draw_color(BLACK);
    canvas.clear();
    draw_header(canvas, app)?;
    match app.view {
        View::Library => draw_library(canvas, app)?,
        View::Saves => draw_saves(canvas, app)?,
    }
    draw_footer(canvas, app)?;
    if !app.launch_options.is_empty() {
        draw_launch_dialog(canvas, app)?;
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

fn draw_library(canvas: &mut Canvas<Window>, app: &App) -> Result<()> {
    let page_start = app.selection / 6 * 6;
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
                "{} SAVE · {}H{:02}M",
                game.saves.len(),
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

    let page_count = app.games.len().max(1).div_ceil(6);
    let current_page = if app.games.is_empty() {
        0
    } else {
        page_start / 6 + 1
    };
    draw_text(
        canvas,
        &format!("PAGE {current_page}/{page_count}"),
        408,
        218,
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

fn draw_saves(canvas: &mut Canvas<Window>, app: &App) -> Result<()> {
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
            if save.kind == crate::SaveKind::Battery {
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

fn draw_footer(canvas: &mut Canvas<Window>, app: &App) -> Result<()> {
    draw_rect(canvas, Rect::new(0, 236, 480, 1), CYAN, false)?;
    if app.child.is_some() {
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

fn draw_launch_dialog(canvas: &mut Canvas<Window>, app: &App) -> Result<()> {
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

pub(crate) fn game_card_at(x: i32, y: i32, game_count: usize, selection: usize) -> Option<usize> {
    if !(61..213).contains(&y) {
        return None;
    }
    let col = (x - 16).div_euclid(150);
    let row = (y - 61).div_euclid(76);
    if !(0..3).contains(&col) || !(0..2).contains(&row) {
        return None;
    }
    let local = (row * 3 + col) as usize;
    let index = selection / 6 * 6 + local;
    if index < game_count && (x - (16 + col * 150)) < 142 && (y - (61 + row * 76)) < 68 {
        Some(index)
    } else {
        None
    }
}

pub(crate) fn save_row_at(x: i32, y: i32, save_count: usize, selection: usize) -> Option<usize> {
    if !(16..464).contains(&x) || !(79..215).contains(&y) {
        return None;
    }
    let first = selection / 8 * 8;
    let index = first + ((y - 79) / 17) as usize;
    (index < save_count && index < first + 8).then_some(index)
}

pub(crate) fn launch_option_at(x: i32, y: i32, count: usize, selection: usize) -> Option<usize> {
    if !(64..416).contains(&x) || !(90..193).contains(&y) {
        return None;
    }
    let visible = ((y - 90) / 20) as usize;
    let page_start = selection / 5 * 5;
    let index = page_start + visible;
    (index < count && index < page_start + 5).then_some(index)
}

pub(crate) fn modal_cancel_at(x: i32, y: i32) -> bool {
    !(54..426).contains(&x)
        || !(49..226).contains(&y)
        || ((299..416).contains(&x) && (198..223).contains(&y))
}

pub(crate) fn tab_at(x: i32, y: i32) -> Option<View> {
    if !(34..53).contains(&y) {
        return None;
    }
    if (14..80).contains(&x) {
        Some(View::Library)
    } else if (95..174).contains(&x) {
        Some(View::Saves)
    } else {
        None
    }
}

pub(crate) fn refresh_button_at(x: i32, y: i32) -> bool {
    (381..465).contains(&x) && (35..55).contains(&y)
}

fn draw_rect(canvas: &mut Canvas<Window>, rect: Rect, ink: Color, fill: bool) -> Result<()> {
    canvas.set_draw_color(ink);
    if fill {
        canvas.fill_rect(rect).map_err(anyhow::Error::msg)?;
    } else {
        canvas.draw_rect(rect).map_err(anyhow::Error::msg)?;
    }
    Ok(())
}

fn draw_text(canvas: &mut Canvas<Window>, text: &str, x: i32, y: i32, ink: Color) -> Result<()> {
    draw_text_limited(canvas, text, x, y, ink, 480 - x)
}

fn draw_scroll_text(
    canvas: &mut Canvas<Window>,
    text: &str,
    x: i32,
    y: i32,
    ink: Color,
    max_width: i32,
    elapsed_ms: u128,
) -> Result<()> {
    let character_count = text.chars().count();
    let visible_characters = ((max_width + 1) / 6) as usize;
    if character_count <= visible_characters || visible_characters == 0 {
        return draw_text_limited(canvas, text, x, y, ink, max_width);
    }

    const PAUSE_MS: u128 = 900;
    const STEP_MS: u128 = 140;
    let overflow = character_count - visible_characters;
    let travel_ms = overflow as u128 * STEP_MS;
    let cycle_ms = 2 * PAUSE_MS + 2 * travel_ms;
    let phase = elapsed_ms % cycle_ms;
    let offset = if phase < PAUSE_MS {
        0
    } else if phase < PAUSE_MS + travel_ms {
        ((phase - PAUSE_MS) / STEP_MS + 1) as usize
    } else if phase < 2 * PAUSE_MS + travel_ms {
        overflow
    } else {
        overflow.saturating_sub(((phase - 2 * PAUSE_MS - travel_ms) / STEP_MS) as usize)
    };

    canvas.set_clip_rect(Some(Rect::new(x, y, max_width as u32, 7)));
    let result = draw_text(canvas, text, x - offset as i32 * 6, y, ink);
    canvas.set_clip_rect(None);
    result
}

fn draw_text_limited(
    canvas: &mut Canvas<Window>,
    text: &str,
    x: i32,
    y: i32,
    ink: Color,
    max_width: i32,
) -> Result<()> {
    canvas.set_draw_color(ink);
    let mut cursor = x;
    for character in text.chars() {
        if cursor + 5 > x + max_width {
            break;
        }
        for (row, bits) in glyph(character).iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) != 0 {
                    canvas
                        .fill_rect(Rect::new(cursor + col, y + row as i32, 1, 1))
                        .map_err(anyhow::Error::msg)?;
                }
            }
        }
        cursor += 6;
    }
    Ok(())
}

fn glyph(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 18, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 25, 21, 19, 19, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '.' => [0, 0, 0, 0, 0, 12, 12],
        ',' => [0, 0, 0, 0, 4, 4, 8],
        ':' => [0, 12, 12, 0, 12, 12, 0],
        ';' => [0, 12, 12, 0, 4, 4, 8],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        '_' => [0, 0, 0, 0, 0, 0, 31],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        '\\' => [16, 16, 8, 4, 2, 1, 1],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        '·' => [0, 0, 4, 0, 4, 0, 0],
        '?' => [14, 17, 1, 2, 4, 0, 4],
        '!' => [4, 4, 4, 4, 4, 0, 4],
        '(' => [2, 4, 8, 8, 8, 4, 2],
        ')' => [8, 4, 2, 2, 2, 4, 8],
        ' ' => [0; 7],
        _ => [31, 17, 1, 2, 4, 0, 4],
    }
}
