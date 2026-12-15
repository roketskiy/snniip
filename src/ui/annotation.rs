//! Vector annotation primitives, styles, and undo/redo history stack.

use super::theme::ANNOTATION_PALETTE;
use super::theme::Color;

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
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        block_size: f32,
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

fn is_meaningful(item: &Annotation) -> bool {
    match item {
        Annotation::Rect { x0, y0, x1, y1, .. }
        | Annotation::Ellipse { x0, y0, x1, y1, .. }
        | Annotation::Mosaic { x0, y0, x1, y1, .. } => {
            (x1 - x0).abs() >= 3.0 && (y1 - y0).abs() >= 3.0
        }
        Annotation::Arrow { x0, y0, x1, y1, .. } => {
            ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt() >= 6.0
        }
        Annotation::Pen { points, .. } => points.len() >= 2,
        Annotation::Step { .. } => true,
        Annotation::Text { text, .. } => !text.trim().is_empty(),
    }
}
