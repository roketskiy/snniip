//! Vector annotation primitives, styles, and undo/redo history stack.

use std::collections::HashSet;

use super::theme::ANNOTATION_PALETTE;
use super::theme::Color;
use crate::capture::CapturedFrame;

/// Active annotation drawing tool.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnnotationTool {
    Rect,
    Ellipse,
    Arrow,
    Pen,
    Mosaic,
    Step,
    Text,
}

/// 2D point in overlay physical-pixel coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointF {
    pub x: f32,
    pub y: f32,
}

/// Three tactile stroke thickness presets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StrokeWeight {
    Thin,
    Medium,
    Thick,
}

impl StrokeWeight {
    /// Returns stroke width in physical pixels.
    #[must_use]
    pub const fn px(self) -> f32 {
        match self {
            Self::Thin => 2.2,
            Self::Medium => 3.8,
            Self::Thick => 6.0,
        }
    }
}

/// Single world-aligned mosaic block with precomputed average RGB color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MosaicCell {
    pub col: i32,
    pub row: i32,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Returns `(cell_size, brush_radius)` in physical pixels for the given stroke weight and DPI scale.
#[must_use]
pub const fn mosaic_brush_params(weight: StrokeWeight, scale: f32) -> (f32, f32) {
    match weight {
        StrokeWeight::Thin => (8.0 * scale, 12.0 * scale),
        StrokeWeight::Medium => (10.0 * scale, 20.0 * scale),
        StrokeWeight::Thick => (14.0 * scale, 30.0 * scale),
    }
}

/// Individual vector annotation stored in overlay coordinates.
#[derive(Clone, Debug)]
pub enum Annotation {
    Rect {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        color: Color,
        stroke_width: f32,
    },
    Ellipse {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        color: Color,
        stroke_width: f32,
    },
    Arrow {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        color: Color,
        stroke_width: f32,
    },
    Pen {
        points: Vec<PointF>,
        color: Color,
        stroke_width: f32,
    },
    Mosaic {
        cell_size: f32,
        brush_radius: f32,
        last_x: f32,
        last_y: f32,
        cells: Vec<MosaicCell>,
    },
    Step {
        x: f32,
        y: f32,
        index: u32,
        color: Color,
        radius: f32,
    },
    Text {
        x: f32,
        y: f32,
        text: String,
        color: Color,
        font_size: f32,
    },
}

/// Manages committed annotations, in-progress draft, and unlimited undo/redo stacks.
#[derive(Debug)]
pub struct AnnotationStore {
    pub items: Vec<Annotation>,
    pub redo_stack: Vec<Annotation>,
    pub draft: Option<Annotation>,
    pub active_tool: Option<AnnotationTool>,
    pub color_index: usize,
    pub weight: StrokeWeight,
    pub next_step: u32,
}

impl Default for AnnotationStore {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            redo_stack: Vec::new(),
            draft: None,
            active_tool: None,
            color_index: 0, // macOS Red by default
            weight: StrokeWeight::Medium,
            next_step: 1,
        }
    }
}

impl AnnotationStore {
    /// Returns the currently selected palette color.
    #[must_use]
    pub fn current_color(&self) -> Color {
        ANNOTATION_PALETTE[self.color_index % ANNOTATION_PALETTE.len()]
    }

    /// Commits an annotation and clears redo history.
    pub fn push(&mut self, item: Annotation) {
        if matches!(item, Annotation::Step { .. }) {
            self.next_step += 1;
        }
        self.items.push(item);
        self.redo_stack.clear();
    }

    /// Commits `self.draft` if present and non-degenerate.
    pub fn commit_draft(&mut self) {
        if let Some(draft) = self.draft.take()
            && is_meaningful(&draft)
        {
            self.push(draft);
        }
    }

    /// Undoes the most recent annotation.
    pub fn undo(&mut self) -> bool {
        if let Some(item) = self.items.pop() {
            if matches!(item, Annotation::Step { .. }) {
                self.next_step = self.next_step.saturating_sub(1).max(1);
            }
            self.redo_stack.push(item);
            true
        } else {
            false
        }
    }

    /// Redoes the most recently undone annotation.
    pub fn redo(&mut self) -> bool {
        if let Some(item) = self.redo_stack.pop() {
            if matches!(item, Annotation::Step { .. }) {
                self.next_step += 1;
            }
            self.items.push(item);
            true
        } else {
            false
        }
    }

    /// Returns whether undo is available.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.items.is_empty()
    }

    /// Returns whether redo is available.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

/// Stamps world-aligned average-color mosaic cells along the segment `(x0, y0) -> (x1, y1)`.
#[allow(clippy::too_many_arguments)]
pub fn stamp_mosaic_segment(
    frame: &CapturedFrame,
    cells: &mut Vec<MosaicCell>,
    cell_size: f32,
    brush_radius: f32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
) {
    let cs = cell_size.max(4.0);
    let r = brush_radius.max(cs * 0.5);
    let max_col = ((frame.bounds.width as f32) / cs).ceil() as i32;
    let max_row = ((frame.bounds.height as f32) / cs).ceil() as i32;

    let mut existing: HashSet<(i32, i32)> = cells.iter().map(|c| (c.col, c.row)).collect();

    let dx = x1 - x0;
    let dy = y1 - y0;
    let dist = (dx * dx + dy * dy).sqrt();
    let step_len = (cs * 0.5).max(3.0);
    let steps = (dist / step_len).ceil().max(1.0) as i32;

    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let cx = x0 + dx * t;
        let cy = y0 + dy * t;

        let min_c = ((cx - r) / cs).floor() as i32;
        let max_c = ((cx + r) / cs).floor() as i32;
        let min_r = ((cy - r) / cs).floor() as i32;
        let max_r = ((cy + r) / cs).floor() as i32;

        for row in min_r.max(0)..=max_r.min(max_row - 1) {
            for col in min_c.max(0)..=max_c.min(max_col - 1) {
                let cell_cx = (col as f32 + 0.5) * cs;
                let cell_cy = (row as f32 + 0.5) * cs;
                let d2 = (cell_cx - cx).powi(2) + (cell_cy - cy).powi(2);
                if d2 <= r * r && existing.insert((col, row)) {
                    let (avg_r, avg_g, avg_b) = sample_cell_average_rgb(frame, col, row, cs);
                    cells.push(MosaicCell {
                        col,
                        row,
                        r: avg_r,
                        g: avg_g,
                        b: avg_b,
                    });
                }
            }
        }
    }
}

fn sample_cell_average_rgb(frame: &CapturedFrame, col: i32, row: i32, cs: f32) -> (u8, u8, u8) {
    let x_start = (col as f32 * cs).floor() as i32;
    let y_start = (row as f32 * cs).floor() as i32;
    let x_end = ((col + 1) as f32 * cs).ceil() as i32;
    let y_end = ((row + 1) as f32 * cs).ceil() as i32;

    let mut sum_r = 0_u64;
    let mut sum_g = 0_u64;
    let mut sum_b = 0_u64;
    let mut count = 0_u64;

    // 4x4 stratified sampling inside the cell gives accurate average color in O(1) time.
    for sy_i in 0..4 {
        let py = y_start + ((y_end - y_start).max(1) * (sy_i * 2 + 1)) / 8;
        for sx_i in 0..4 {
            let px = x_start + ((x_end - x_start).max(1) * (sx_i * 2 + 1)) / 8;
            let bgra = frame.sample_bgra(frame.bounds.x + px, frame.bounds.y + py);
            sum_b += u64::from(bgra[0]);
            sum_g += u64::from(bgra[1]);
            sum_r += u64::from(bgra[2]);
            count += 1;
        }
    }

    (
        (sum_r / count) as u8,
        (sum_g / count) as u8,
        (sum_b / count) as u8,
    )
}

fn is_meaningful(item: &Annotation) -> bool {
    match item {
        Annotation::Rect { x0, y0, x1, y1, .. } | Annotation::Ellipse { x0, y0, x1, y1, .. } => {
            (x1 - x0).abs() >= 3.0 && (y1 - y0).abs() >= 3.0
        }
        Annotation::Mosaic { cells, .. } => !cells.is_empty(),
        Annotation::Arrow { x0, y0, x1, y1, .. } => {
            ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt() >= 6.0
        }
        Annotation::Pen { points, .. } => points.len() >= 2,
        Annotation::Step { .. } => true,
        Annotation::Text { text, .. } => !text.trim().is_empty(),
    }
}
