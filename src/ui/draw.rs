use anyhow::Result;
use sdl2::{pixels::Color, rect::Rect, render::Canvas, video::Window};

pub(super) const BLACK: Color = Color::RGB(0, 0, 0);
pub(super) const GREEN: Color = Color::RGB(40, 255, 112);
pub(super) const CYAN: Color = Color::RGB(0, 236, 255);
pub(super) const MAGENTA: Color = Color::RGB(255, 64, 220);
pub(super) const AMBER: Color = Color::RGB(255, 174, 48);
pub(super) const WHITE: Color = Color::RGB(232, 244, 222);
pub(super) const MUTED_GREEN: Color = Color::RGB(0, 112, 48);

pub(super) fn draw_rect(
    canvas: &mut Canvas<Window>,
    rect: Rect,
    ink: Color,
    fill: bool,
) -> Result<()> {
    canvas.set_draw_color(ink);
    if fill {
        canvas.fill_rect(rect).map_err(anyhow::Error::msg)?;
    } else {
        canvas.draw_rect(rect).map_err(anyhow::Error::msg)?;
    }
    Ok(())
}

pub(super) fn draw_text(
    canvas: &mut Canvas<Window>,
    text: &str,
    x: i32,
    y: i32,
    ink: Color,
) -> Result<()> {
    draw_text_limited(canvas, text, x, y, ink, 480 - x)
}

pub(super) fn draw_scroll_text(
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

pub(super) fn draw_text_limited(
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
