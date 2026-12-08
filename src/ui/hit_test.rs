use crate::app::View;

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
