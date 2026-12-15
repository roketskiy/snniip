//! Captured screen frame buffer, cropping, SDF rounded-corner masking, and PNG export.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use std::path::PathBuf;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use super::gdi;
use crate::win32::ScreenBounds;

/// Backend engine used to acquire the screen frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CaptureEngine {
    Gdi,
}

/// Integer pixel rectangle in virtual screen coordinates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RectI {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl RectI {
    /// Clamps this rectangle to `bounds`.
    #[must_use]
    pub fn clamp_to(self, bounds: ScreenBounds) -> Self {
        let left = self.x.max(bounds.x);
        let top = self.y.max(bounds.y);
        let right = (self.x + self.width).min(bounds.x + bounds.width);
        let bottom = (self.y + self.height).min(bounds.y + bounds.height);
        Self {
            x: left,
            y: top,
            width: (right - left).max(0),
            height: (bottom - top).max(0),
        }
    }

    /// Returns true if `(px, py)` lies inside this rectangle.
    #[must_use]
    pub const fn contains(self, px: i32, py: i32) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.width && py < self.y + self.height
    }
}

/// Full virtual desktop screenshot in straight-alpha BGRA format (`alpha = 255`).
pub struct CapturedFrame {
    pub bounds: ScreenBounds,
    pub bgra: Vec<u8>,
    pub capture_ms: f64,
    pub engine: CaptureEngine,
}

impl CapturedFrame {
    /// Crops a sub-rectangle (in virtual screen coordinates) into a new straight-alpha BGRA buffer.
    #[must_use]
    pub fn crop_bgra(&self, rect: RectI) -> (Vec<u8>, u32, u32) {
        let clamped = rect.clamp_to(self.bounds);
        let w = clamped.width.max(1) as u32;
        let h = clamped.height.max(1) as u32;
        let mut out = vec![0_u8; (w as usize) * (h as usize) * 4];

        let src_stride = (self.bounds.width as usize) * 4;
        let dst_stride = (w as usize) * 4;
        let offset_x = (clamped.x - self.bounds.x).max(0) as usize;
        let offset_y = (clamped.y - self.bounds.y).max(0) as usize;

        for row in 0..(h as usize) {
            let src_start = (offset_y + row) * src_stride + offset_x * 4;
            let dst_start = row * dst_stride;
            if src_start + dst_stride <= self.bgra.len() {
                out[dst_start..dst_start + dst_stride]
                    .copy_from_slice(&self.bgra[src_start..src_start + dst_stride]);
            }
        }
        for px in out.as_chunks_mut::<4>().0 {
            px[3] = 255;
        }

        (out, w, h)
    }

    /// Samples a single pixel `[B, G, R, A]` at virtual screen coordinates `(vx, vy)`.
    #[must_use]
    pub fn sample_bgra(&self, vx: i32, vy: i32) -> [u8; 4] {
        let lx = (vx - self.bounds.x).clamp(0, (self.bounds.width - 1).max(0)) as usize;
        let ly = (vy - self.bounds.y).clamp(0, (self.bounds.height - 1).max(0)) as usize;
        let idx = (ly * (self.bounds.width as usize) + lx) * 4;
        if idx + 4 <= self.bgra.len() {
            [
                self.bgra[idx],
                self.bgra[idx + 1],
                self.bgra[idx + 2],
                self.bgra[idx + 3],
            ]
        } else {
            [0, 0, 0, 255]
        }
    }
}

/// Captures the entire virtual screen directly via GDI `BitBlt` (~6-10ms, multi-monitor native).
pub fn capture_virtual_screen(bounds: ScreenBounds) -> Result<CapturedFrame, String> {
    gdi::capture_gdi(bounds)
}

/// Applies an anti-aliased SDF rounded-rectangle alpha mask to a straight-alpha BGRA buffer.
///
/// Corners outside the rounded region are cleared to `[0, 0, 0, 0]` with smooth 1px edge AA.
pub fn apply_rounded_mask_bgra(bgra: &mut [u8], width: u32, height: u32, radius: f32) {
    if radius <= 0.5 || width == 0 || height == 0 {
        return;
    }
    let w = width as f32;
    let h = height as f32;
    let r = radius.min(w * 0.5).min(h * 0.5);
    let half_w = w * 0.5;
    let half_h = h * 0.5;
    let inner_w = half_w - r;
    let inner_h = half_h - r;

    // Only process pixels within the corner bounding boxes for maximum speed.
    let corner_limit_x = (r.ceil() as u32 + 2).min(width);
    let corner_limit_y = (r.ceil() as u32 + 2).min(height);

    for y in 0..height {
        let in_top_or_bottom = y < corner_limit_y || y >= height.saturating_sub(corner_limit_y);
        if !in_top_or_bottom {
            continue;
        }
        let py = (y as f32 + 0.5 - half_h).abs();
        let dy = (py - inner_h).max(0.0);

        for x in 0..width {
            if x >= corner_limit_x && x < width.saturating_sub(corner_limit_x) {
                continue;
            }
            let px = (x as f32 + 0.5 - half_w).abs();
            let dx = (px - inner_w).max(0.0);
            let dist = (dx * dx + dy * dy).sqrt() - r;
            let cov = (0.5 - dist).clamp(0.0, 1.0);

            let idx = ((y as usize) * (width as usize) + (x as usize)) * 4;
            if cov <= 0.0 {
                bgra[idx] = 0;
                bgra[idx + 1] = 0;
                bgra[idx + 2] = 0;
                bgra[idx + 3] = 0;
            } else if cov < 1.0 {
                let new_alpha = (f32::from(bgra[idx + 3]) * cov).round() as u8;
                bgra[idx + 3] = new_alpha;
            }
        }
    }
}

/// Saves a straight-alpha BGRA buffer as an RGBA PNG file on disk.
pub fn save_bgra_png(path: &Path, bgra: &[u8], width: u32, height: u32) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|err| format!("failed to create output directory: {err}"))?;
    }
    let expected = (width as usize) * (height as usize) * 4;
    if bgra.len() != expected {
        return Err("PNG save buffer size mismatch".to_owned());
    }

    let mut rgba = vec![0_u8; bgra.len()];
    for (src, dst) in bgra
        .as_chunks::<4>()
        .0
        .iter()
        .zip(rgba.as_chunks_mut::<4>().0.iter_mut())
    {
        dst[0] = src[2];
        dst[1] = src[1];
        dst[2] = src[0];
        dst[3] = src[3];
    }

    let file = File::create(path).map_err(|err| format!("failed to create PNG file: {err}"))?;
    let writer = BufWriter::new(file);
    let mut encoder = png::Encoder::new(writer, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut png_writer = encoder
        .write_header()
        .map_err(|err| format!("PNG header failed: {err}"))?;
    png_writer
        .write_image_data(&rgba)
        .map_err(|err| format!("PNG write failed: {err}"))?;
    Ok(())
}

/// Saves a BGRA buffer with forced opaque alpha (`255`) as an RGBA PNG file on disk.
pub fn save_opaque_bgra_png(
    path: &Path,
    bgra: &[u8],
    width: u32,
    height: u32,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|err| format!("failed to create output directory: {err}"))?;
    }
    let expected = (width as usize) * (height as usize) * 4;
    if bgra.len() != expected {
        return Err("PNG save buffer size mismatch".to_owned());
    }

    let mut rgba = vec![0_u8; bgra.len()];
    for (src, dst) in bgra
        .as_chunks::<4>()
        .0
        .iter()
        .zip(rgba.as_chunks_mut::<4>().0.iter_mut())
    {
        dst[0] = src[2];
        dst[1] = src[1];
        dst[2] = src[0];
        dst[3] = 255;
    }

    let file = File::create(path).map_err(|err| format!("failed to create PNG file: {err}"))?;
    let writer = BufWriter::new(file);
    let mut encoder = png::Encoder::new(writer, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut png_writer = encoder
        .write_header()
        .map_err(|err| format!("PNG header failed: {err}"))?;
    png_writer
        .write_image_data(&rgba)
        .map_err(|err| format!("PNG write failed: {err}"))?;
    Ok(())
}

/// Generates a unique timestamped PNG path inside `dir`.
#[must_use]
pub fn timestamped_png_path(dir: &Path) -> PathBuf {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    dir.join(format!("Snniip_{millis}.png"))
}
