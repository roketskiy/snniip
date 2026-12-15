//! Pixel magnifier loupe placement and color formatting near the cursor.

use crate::win32::dpi::MonitorLayout;

/// Layout geometry for the Mac pixel magnifier loupe.
#[derive(Clone, Copy, Debug)]
pub struct LoupeLayout {
    pub scale: f32,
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
    pub fn compute(cursor_x: f32, cursor_y: f32, monitors: &MonitorLayout, scale: f32) -> Self {
        let screen = monitors.screen_for(cursor_x, cursor_y, 1.0, 1.0);
        let left = screen.x as f32;
        let top = screen.y as f32;
        let right = left + screen.width as f32;
        let bottom = top + screen.height as f32;
        // At very high scale keep the grid, caption and both margins on this monitor.
        let pad = 8.0;
        let margin = 10.0;
        let caption_h = 36.0;
        let grid_size = 11.0 * 10.0;
        let base_w = grid_size + 2.0 * (pad + margin);
        let s = scale
            .max(1.0)
            .min(screen.width as f32 / base_w)
            .min(screen.height as f32 / (base_w + caption_h));
        let cell_size = (10.0 * s).round();
        let grid_size = cell_size * 11.0; // 11x11 pixel grid
        let pad = pad * s;
        let w = grid_size + pad * 2.0;
        let h = w + caption_h * s;
        let offset = 22.0 * s;
        let margin = margin * s;

        // Flip at the monitor edge, even when the virtual desktop continues beyond it.
        let place = |cursor: f32, size: f32, start: f32, end: f32| {
            let inset = margin.min((end - start - size).max(0.0) / 2.0);
            let min = start + inset;
            let max = (end - inset - size).max(min);
            if cursor + offset <= max {
                (cursor + offset).max(min)
            } else {
                (cursor - offset - size).clamp(min, max)
            }
        };
        let x = place(cursor_x, w, left, right);
        let y = place(cursor_y, h, top, bottom);

        Self {
            scale: s,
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
