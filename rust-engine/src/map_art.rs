//! Pure-Rust 128x128 Minecraft `filled_map` pixel-art renderer for
//! Russian blue/white house-number plaques and colorful shop/POI logo frames.

// Verified Minecraft MapColor base IDs (shade *4 + 2 = full brightness).
const C_WHITE: i8 = 34;      // (255, 255, 255)
const C_LIGHT_GRAY: i8 = 38; // (167, 167, 167)
const C_DARK: i8 = 118;      // (25, 25, 25)
const C_BLUE: i8 = 102;      // (51, 76, 178)  - classic Russian house plaque
const C_DARK_BLUE: i8 = 100; // (43, 64, 151)  - deeper enamel shade
const C_RED: i8 = 114;       // (153, 51, 51)  - supermarket/shop
const C_BRIGHT_RED: i8 = 18; // (255, 0, 0)    - emblem accent
const C_GREEN: i8 = 78;      // (127, 204, 25) - pharmacy lime
const C_DARK_GREEN: i8 = 110;// (102, 127, 51) - medical green
const C_ORANGE: i8 = 62;     // (216, 127, 51) - cafe/bakery
const C_CYAN: i8 = 94;       // (76, 127, 153) - general retail
const C_GOLD: i8 = 122;      // (250, 238, 77) - church / gold emblem
const C_BROWN: i8 = 54;      // (102, 76, 51)  - coffee / bread
const C_INDIGO: i8 = 86;     // (127, 63, 178) - school / public

const W: usize = 128;
const H: usize = 128;

#[inline]
fn set_px(buf: &mut [i8], x: i32, y: i32, col: i8) {
    if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H {
        buf[y as usize * W + x as usize] = col;
    }
}

fn fill_rect(buf: &mut [i8], x0: i32, y0: i32, x1: i32, y1: i32, col: i8) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            set_px(buf, x, y, col);
        }
    }
}

fn draw_border(buf: &mut [i8], pad: i32, thickness: i32, col: i8) {
    for t in 0..thickness {
        let p = pad + t;
        for i in p..(W as i32 - p) {
            set_px(buf, i, p, col);
            set_px(buf, i, H as i32 - 1 - p, col);
            set_px(buf, p, i, col);
            set_px(buf, W as i32 - 1 - p, i, col);
        }
    }
}

/// 5x7 uppercase bitmap glyphs covering digits, Latin & Russian Cyrillic.
fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch {
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        'A' | 'А' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' | 'В' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' | 'С' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' | 'Е' | 'Ё' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' | 'Н' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' | 'К' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' | 'М' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' | 'О' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' | 'Р' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' | 'Т' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' | 'Х' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' | 'У' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b01000, 0b10000],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        // Russian Cyrillic specific glyphs
        'Б' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b11110],
        'Г' => [0b11111, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000],
        'Д' => [0b00110, 0b01010, 0b01010, 0b01010, 0b01010, 0b11111, 0b10001],
        'Ж' => [0b10101, 0b10101, 0b01110, 0b00100, 0b01110, 0b10101, 0b10101],
        'З' => [0b01110, 0b10001, 0b00001, 0b00110, 0b00001, 0b10001, 0b01110],
        'И' | 'Й' => [0b10001, 0b10011, 0b10101, 0b10101, 0b11001, 0b10001, 0b10001],
        'Л' => [0b00111, 0b01001, 0b01001, 0b01001, 0b01001, 0b01001, 0b10001],
        'П' => [0b11111, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001],
        'Ф' => [0b00100, 0b01110, 0b10101, 0b10101, 0b10101, 0b01110, 0b00100],
        'Ц' => [0b10010, 0b10010, 0b10010, 0b10010, 0b10010, 0b11111, 0b00001],
        'Ч' => [0b10001, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b00001],
        'Ш' => [0b10101, 0b10101, 0b10101, 0b10101, 0b10101, 0b10101, 0b11111],
        'Щ' => [0b10101, 0b10101, 0b10101, 0b10101, 0b10101, 0b11111, 0b00001],
        'Ъ' => [0b11000, 0b01000, 0b01000, 0b01110, 0b01001, 0b01001, 0b01110],
        'Ы' => [0b10001, 0b10001, 0b10001, 0b11101, 0b10011, 0b10011, 0b11101],
        'Ь' => [0b10000, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b11110],
        'Э' => [0b01110, 0b10001, 0b00001, 0b00111, 0b00001, 0b10001, 0b01110],
        'Ю' => [0b10010, 0b10101, 0b10101, 0b11101, 0b10101, 0b10101, 0b10010],
        'Я' => [0b01111, 0b10001, 0b10001, 0b01111, 0b00101, 0b01001, 0b10001],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100],
        '-' | '–' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        '№' => [0b10010, 0b11011, 0b10101, 0b10010, 0b10011, 0b10000, 0b00000],
        _ => [0; 7],
    }
}

fn draw_text_centered(buf: &mut [i8], text: &str, cy: i32, scale: i32, col: i8) {
    let chars: Vec<char> = text.to_uppercase().chars().take(16).collect();
    if chars.is_empty() {
        return;
    }
    let char_w = 5 * scale;
    let gap = scale;
    let total_w = (chars.len() as i32) * (char_w + gap) - gap;
    let start_x = ((W as i32) - total_w) / 2;
    let start_y = cy - (7 * scale) / 2;

    for (ci, ch) in chars.iter().enumerate() {
        let rows = glyph_5x7(*ch);
        let gx = start_x + (ci as i32) * (char_w + gap);
        for (ry, bits) in rows.iter().enumerate() {
            for rx in 0..5 {
                if (bits >> (4 - rx)) & 1 == 1 {
                    fill_rect(
                        buf,
                        gx + rx * scale,
                        start_y + (ry as i32) * scale,
                        gx + (rx + 1) * scale - 1,
                        start_y + (ry as i32 + 1) * scale - 1,
                        col,
                    );
                }
            }
        }
    }
}

fn fit_scale(text: &str, max_w: i32, max_scale: i32) -> i32 {
    let n = text.chars().count().max(1) as i32;
    let needed_per_scale = n * 6 - 1;
    (max_w / needed_per_scale).clamp(1, max_scale)
}

fn draw_logo(buf: &mut [i8], kind: &str) {
    match kind {
        "pharmacy" => {
            // Bold medical cross inside white badge
            fill_rect(buf, 42, 18, 86, 62, C_WHITE);
            fill_rect(buf, 58, 24, 70, 56, C_DARK_GREEN);
            fill_rect(buf, 48, 34, 80, 46, C_DARK_GREEN);
        }
        "supermarket" => {
            // Classic shopping bag icon with handles
            fill_rect(buf, 44, 30, 84, 64, C_WHITE);
            fill_rect(buf, 50, 36, 78, 58, C_BRIGHT_RED);
            draw_border(buf, 54, 2, C_WHITE);
            fill_rect(buf, 52, 20, 56, 30, C_WHITE);
            fill_rect(buf, 72, 20, 76, 30, C_WHITE);
            fill_rect(buf, 52, 18, 76, 22, C_WHITE);
        }
        "cafe" => {
            // Coffee cup + saucer + steam
            fill_rect(buf, 44, 36, 80, 58, C_WHITE);
            fill_rect(buf, 48, 40, 76, 48, C_BROWN);
            fill_rect(buf, 80, 40, 86, 52, C_WHITE);
            fill_rect(buf, 80, 43, 83, 49, C_ORANGE);
            fill_rect(buf, 38, 60, 88, 64, C_WHITE);
            // Steam curls
            fill_rect(buf, 52, 22, 55, 32, C_WHITE);
            fill_rect(buf, 62, 18, 65, 30, C_WHITE);
            fill_rect(buf, 72, 23, 75, 32, C_WHITE);
        }
        "bank" => {
            // Gold coin emblem with bold ₽-like mark
            fill_rect(buf, 44, 18, 84, 58, C_GOLD);
            draw_border_box(buf, 44, 18, 84, 58, 3, C_WHITE);
            draw_text_centered(buf, "P", 38, 4, C_DARK_BLUE);
            fill_rect(buf, 52, 43, 74, 46, C_DARK_BLUE);
        }
        "church" => {
            // Golden dome + cross emblem
            fill_rect(buf, 61, 14, 67, 36, C_GOLD);
            fill_rect(buf, 52, 20, 76, 25, C_GOLD);
            fill_rect(buf, 48, 36, 80, 54, C_GOLD);
            fill_rect(buf, 44, 54, 84, 66, C_WHITE);
            fill_rect(buf, 58, 44, 70, 56, C_INDIGO);
        }
        "school" | "hospital" => {
            // Public emblem star/badge
            fill_rect(buf, 46, 18, 82, 62, C_WHITE);
            if kind == "hospital" {
                fill_rect(buf, 59, 24, 69, 56, C_BRIGHT_RED);
                fill_rect(buf, 49, 35, 79, 45, C_BRIGHT_RED);
            } else {
                fill_rect(buf, 52, 26, 76, 54, C_INDIGO);
                fill_rect(buf, 62, 26, 66, 54, C_WHITE);
            }
        }
        _ => {
            // Crisp shop storefront icon
            fill_rect(buf, 40, 26, 88, 60, C_WHITE);
            for i in 0..4 {
                fill_rect(buf, 40 + i * 12, 20, 45 + i * 12, 28, C_GOLD);
                fill_rect(buf, 46 + i * 12, 20, 51 + i * 12, 28, C_WHITE);
            }
            fill_rect(buf, 48, 36, 62, 50, C_CYAN);
            fill_rect(buf, 68, 38, 80, 60, C_DARK);
        }
    }
}

fn draw_border_box(buf: &mut [i8], x0: i32, y0: i32, x1: i32, y1: i32, t: i32, col: i8) {
    fill_rect(buf, x0, y0, x1, y0 + t - 1, col);
    fill_rect(buf, x0, y1 - t + 1, x1, y1, col);
    fill_rect(buf, x0, y0, x0 + t - 1, y1, col);
    fill_rect(buf, x1 - t + 1, y0, x1, y1, col);
}

/// Render a 128x128 Minecraft map color buffer for an entrance item frame plaque.
pub fn render_plaque_map(kind: &str, title: &str, subtitle: &str) -> Vec<i8> {
    let bg = match kind {
        "house" => C_BLUE,
        "supermarket" => C_RED,
        "pharmacy" => C_GREEN,
        "cafe" => C_ORANGE,
        "bank" => C_DARK_BLUE,
        "church" => C_INDIGO,
        "school" | "hospital" => C_INDIGO,
        _ => C_CYAN,
    };

    let mut buf = vec![bg; W * H];

    if kind == "house" {
        // Classic Russian enameled house-number plaque (blue bg, crisp white frame, street on top, huge number!)
        fill_rect(&mut buf, 0, 0, 127, 127, C_BLUE);
        fill_rect(&mut buf, 0, 0, 127, 3, C_DARK_BLUE);
        fill_rect(&mut buf, 0, 124, 127, 127, C_DARK_BLUE);
        draw_border(&mut buf, 4, 3, C_WHITE);
        fill_rect(&mut buf, 14, 42, 113, 44, C_LIGHT_GRAY);

        let street: String = subtitle.trim().chars().take(12).collect();
        if !street.is_empty() {
            let s_scale = fit_scale(&street, 108, 2);
            draw_text_centered(&mut buf, &street, 24, s_scale, C_WHITE);
        } else {
            draw_text_centered(&mut buf, "ДОМ", 24, 2, C_WHITE);
        }

        let num_str: String = title.trim().chars().take(6).collect();
        let n_scale = fit_scale(&num_str, 104, 7);
        draw_text_centered(&mut buf, &num_str, 84, n_scale, C_WHITE);
    } else {
        // Branded shop / cafe / pharmacy / bank / church logo plaque!
        draw_border(&mut buf, 3, 3, C_WHITE);
        draw_logo(&mut buf, kind);
        fill_rect(&mut buf, 10, 72, 117, 74, C_WHITE);

        let label: String = if !title.trim().is_empty() {
            title.trim().chars().take(11).collect()
        } else {
            subtitle.trim().chars().take(11).collect()
        };
        let t_scale = fit_scale(&label, 108, 3);
        let text_col = if kind == "pharmacy" { C_DARK } else { C_WHITE };
        draw_text_centered(&mut buf, &label, 93, t_scale, text_col);

        if !subtitle.trim().is_empty() && !title.trim().is_empty() {
            let sub: String = subtitle.trim().chars().take(12).collect();
            let sub_scale = fit_scale(&sub, 106, 1);
            draw_text_centered(&mut buf, &sub, 113, sub_scale, text_col);
        }
    }

    buf
}
