//! Pixel magnifier loupe placement and color formatting near the cursor.

/// Layout geometry for the Mac pixel magnifier loupe.
#[derive(Clone, Copy, Debug)]
pub struct LoupeLayout {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub grid_x: f32,
    pub grid_y: f32,
    pub grid_size: f32,
    pub cell_size: f32,
}

impl LoupeLayout {
    /// Computes the loupe placement near `(cursor_x, cursor_y)` while staying inside the screen.
    #[must_use]
    pub fn compute(cursor_x: f32, cursor_y: f32, screen_w: f32, screen_h: f32, scale: f32) -> Self {
        let s = scale.max(1.0);
        let cell_size = (10.0 * s).round();
        let grid_size = cell_size * 11.0; // 11x11 pixel grid
        let pad = 8.0 * s;
        let w = grid_size + pad * 2.0;
        let h = grid_size + pad * 2.0 + 36.0 * s;
        let offset = 22.0 * s;
        let margin = 10.0 * s;

        let x = if cursor_x + offset + w + margin <= screen_w {
            cursor_x + offset
        } else {
            (cursor_x - offset - w).max(margin)
        };
        let y = if cursor_y + offset + h + margin <= screen_h {
            cursor_y + offset
        } else {
            (cursor_y - offset - h).max(margin)
        };

        Self {
            x,
            y,
            w,
            h,
            grid_x: x + pad,
            grid_y: y + pad,
            grid_size,
            cell_size,
        }
    }
}

/// Formats `[B, G, R, A]` into `#RRGGBB`.
#[must_use]
pub fn format_hex_bgra(bgra: [u8; 4]) -> String {
    format!("#{:02X}{:02X}{:02X}", bgra[2], bgra[1], bgra[0])
}
