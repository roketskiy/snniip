//! Mac floating frosted-glass toolbar and secondary micro-skeuomorphic property bar.

use super::annotation::AnnotationTool;
use super::annotation::StrokeWeight;
use super::theme::ANNOTATION_PALETTE;
use crate::config::Language;
use crate::win32::ScreenBounds;
use crate::win32::dpi::MonitorLayout;

/// Action identifier for each toolbar button.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToolbarButtonId {
    ToolRect,
    ToolEllipse,
    ToolArrow,
    ToolPen,
    ToolMosaic,
    ToolStep,
    ToolText,
    Undo,
    Redo,
    Pin,
    Save,
    Cancel,
    CopyConfirm,
}

/// Secondary property-bar action identifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PropertyHit {
    Weight(StrokeWeight),
    Color(usize),
}

/// Positioned button rectangle in overlay physical pixels.
#[derive(Clone, Copy, Debug)]
pub struct ToolbarButtonRect {
    pub id: ToolbarButtonId,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub is_divider_after: bool,
}

/// Layout result for the primary toolbar and optional secondary property bar.
#[derive(Clone, Debug)]
pub struct ToolbarLayout {
    pub screen: ScreenBounds,
    pub scale: f32,
    pub bar_x: f32,
    pub bar_y: f32,
    pub bar_w: f32,
    pub bar_h: f32,
    pub bar_radius: f32,
    pub buttons: Vec<ToolbarButtonRect>,
    pub prop_bar: Option<PropertyBarLayout>,
}

/// Layout for the secondary stroke-weight + color swatch pill.
#[derive(Clone, Debug)]
pub struct PropertyBarLayout {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub radius: f32,
    pub weights: [(StrokeWeight, f32, f32, f32, f32); 3],
    pub swatches: [(usize, f32, f32, f32); 6],
}

/// Interactive hover/press state for micro-animation feedback.
#[derive(Clone, Copy, Debug, Default)]
pub struct ToolbarInteraction {
    pub hovered_btn: Option<ToolbarButtonId>,
    pub pressed_btn: Option<ToolbarButtonId>,
    pub hovered_prop: Option<PropertyHit>,
}

const ORDERED_BUTTONS: [(ToolbarButtonId, bool); 13] = [
    (ToolbarButtonId::ToolRect, false),
    (ToolbarButtonId::ToolEllipse, false),
    (ToolbarButtonId::ToolArrow, false),
    (ToolbarButtonId::ToolPen, false),
    (ToolbarButtonId::ToolMosaic, false),
    (ToolbarButtonId::ToolStep, false),
    (ToolbarButtonId::ToolText, true),
    (ToolbarButtonId::Undo, false),
    (ToolbarButtonId::Redo, true),
    (ToolbarButtonId::Pin, false),
    (ToolbarButtonId::Save, true),
    (ToolbarButtonId::Cancel, false),
    (ToolbarButtonId::CopyConfirm, false),
];

impl ToolbarLayout {
    /// Anchors both rows on the monitor containing most of the selection.
    #[must_use]
    pub fn compute(
        sel_x: f32,
        sel_y: f32,
        sel_w: f32,
        sel_h: f32,
        monitors: &MonitorLayout,
        scale: f32,
        active_tool: Option<AnnotationTool>,
    ) -> Self {
        let screen = monitors.screen_for(sel_x, sel_y, sel_w, sel_h);
        let left = screen.x as f32;
        let top = screen.y as f32;
        let right = left + screen.width as f32;
        let bottom = top + screen.height as f32;

        // Fit the complete row on narrow portrait screens even at high desktop scale.
        let pad_x = 7.0;
        let btn_w = 27.0;
        let btn_h = 26.0;
        let pad_y = 4.5;
        let bar_h = btn_h + 2.0 * pad_y;
        let prop_h = 28.0;
        let prop_gap = 6.0;
        let gap = 2.5;
        let div_gap = 9.0;
        let margin = 12.0;
        let mut content_w = pad_x * 2.0 + btn_w * ORDERED_BUTTONS.len() as f32;
        for &(_, divider) in &ORDERED_BUTTONS[..ORDERED_BUTTONS.len() - 1] {
            content_w += if divider { div_gap } else { gap };
        }
        let s = scale
            .max(1.0)
            .min(screen.width as f32 / (content_w + 2.0 * margin))
            .min(screen.height as f32 / (bar_h + prop_gap + prop_h + 2.0 * margin));
        let content_w = content_w * s;
        let margin = margin * s;
        let pad_x = pad_x * s;
        let pad_y = pad_y * s;
        let btn_w = btn_w * s;
        let btn_h = btn_h * s;
        let bar_h = bar_h * s;
        let desired_x = sel_x + (sel_w - content_w) * 0.5;
        let bar_x = desired_x.clamp(
            left + margin,
            (right - content_w - margin).max(left + margin),
        );

        let show_props = active_tool.is_some();
        let prop_h = prop_h * s;
        let prop_gap = prop_gap * s;
        let total_h = bar_h + if show_props { prop_gap + prop_h } else { 0.0 };
        let below_y = sel_y + sel_h + 8.0 * s;
        let above_y = sel_y - total_h - 8.0 * s;
        let min_y = top + margin;
        let max_y = (bottom - total_h - margin).max(min_y);
        let bar_y = if below_y <= max_y {
            below_y.max(min_y)
        } else if above_y >= min_y {
            above_y.min(max_y)
        } else {
            (sel_y + sel_h - total_h - 10.0 * s).clamp(min_y, max_y)
        };

        let mut buttons = Vec::with_capacity(ORDERED_BUTTONS.len());
        let mut cursor_x = bar_x + pad_x;
        let btn_y = bar_y + pad_y;
        for (idx, &(id, has_div)) in ORDERED_BUTTONS.iter().enumerate() {
            buttons.push(ToolbarButtonRect {
                id,
                x: cursor_x,
                y: btn_y,
                w: btn_w,
                h: btn_h,
                is_divider_after: has_div,
            });
            cursor_x += btn_w;
            if idx + 1 < ORDERED_BUTTONS.len() {
                cursor_x += if has_div { div_gap * s } else { gap * s };
            }
        }

        let prop_bar = if show_props {
            let prop_w = 222.0 * s;
            let prop_x = (bar_x + (content_w - prop_w) * 0.5)
                .clamp(left + margin, (right - prop_w - margin).max(left + margin));
            let prop_y = bar_y + bar_h + prop_gap;
            let wt_w = 22.0 * s;
            let wt_h = 20.0 * s;
            let wt_y = prop_y + (prop_h - wt_h) * 0.5;
            let mut wx = prop_x + 8.0 * s;
            let weights = [
                (StrokeWeight::Thin, wx, wt_y, wt_w, wt_h),
                {
                    wx += wt_w + 3.0 * s;
                    (StrokeWeight::Medium, wx, wt_y, wt_w, wt_h)
                },
                {
                    wx += wt_w + 3.0 * s;
                    (StrokeWeight::Thick, wx, wt_y, wt_w, wt_h)
                },
            ];

            let swatch_r = 6.6 * s;
            let swatch_cy = prop_y + prop_h * 0.5;
            let swatch_start_x = prop_x + 94.0 * s;
            let swatch_step = 21.5 * s;
            let mut swatches = [(0, 0.0, 0.0, 0.0); 6];
            for (i, slot) in swatches.iter_mut().enumerate() {
                let _ = ANNOTATION_PALETTE[i];
                *slot = (
                    i,
                    swatch_start_x + (i as f32) * swatch_step,
                    swatch_cy,
                    swatch_r,
                );
            }

            Some(PropertyBarLayout {
                x: prop_x,
                y: prop_y,
                w: prop_w,
                h: prop_h,
                radius: 9.0 * s,
                weights,
                swatches,
            })
        } else {
            None
        };

        Self {
            screen,
            scale: s,
            bar_x,
            bar_y,
            bar_w: content_w,
            bar_h,
            bar_radius: 10.5 * s,
            buttons,
            prop_bar,
        }
    }

    /// Hit-tests primary toolbar buttons.
    #[must_use]
    pub fn hit_button(&self, px: f32, py: f32) -> Option<ToolbarButtonId> {
        for btn in &self.buttons {
            if px >= btn.x && px <= btn.x + btn.w && py >= btn.y && py <= btn.y + btn.h {
                return Some(btn.id);
            }
        }
        None
    }

    /// Hit-tests the secondary property bar if visible.
    #[must_use]
    pub fn hit_property(&self, px: f32, py: f32) -> Option<PropertyHit> {
        let prop = self.prop_bar.as_ref()?;
        for &(weight, x, y, w, h) in &prop.weights {
            if px >= x && px <= x + w && py >= y && py <= y + h {
                return Some(PropertyHit::Weight(weight));
            }
        }
        for &(idx, cx, cy, r) in &prop.swatches {
            let dist = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
            if dist <= r + 4.0 {
                return Some(PropertyHit::Color(idx));
            }
        }
        None
    }

    /// Returns `true` if `(px, py)` lies inside either the primary toolbar or the property bar.
    #[must_use]
    pub fn contains_point(&self, px: f32, py: f32) -> bool {
        let in_main = px >= self.bar_x
            && px <= self.bar_x + self.bar_w
            && py >= self.bar_y
            && py <= self.bar_y + self.bar_h;
        if in_main {
            return true;
        }
        if let Some(prop) = &self.prop_bar {
            return px >= prop.x && px <= prop.x + prop.w && py >= prop.y && py <= prop.y + prop.h;
        }
        false
    }

    /// Returns the tooltip text and anchor bounds `(text, x, y, w, h)` for the currently hovered item.
    #[must_use]
    pub fn hovered_tooltip(
        &self,
        interaction: ToolbarInteraction,
        language: Language,
    ) -> Option<(&'static str, f32, f32, f32, f32)> {
        if let Some(btn_id) = interaction.hovered_btn
            && let Some(btn) = self.buttons.iter().find(|b| b.id == btn_id)
        {
            return Some((button_tooltip(btn_id, language), btn.x, btn.y, btn.w, btn.h));
        }
        if let Some(prop_hit) = interaction.hovered_prop
            && let Some(prop) = &self.prop_bar
        {
            match prop_hit {
                PropertyHit::Weight(target_w) => {
                    for &(w, x, y, bw, bh) in &prop.weights {
                        if w == target_w {
                            return Some((property_tooltip(prop_hit, language), x, y, bw, bh));
                        }
                    }
                }
                PropertyHit::Color(target_idx) => {
                    for &(idx, cx, cy, r) in &prop.swatches {
                        if idx == target_idx {
                            return Some((
                                property_tooltip(prop_hit, language),
                                cx - r,
                                cy - r,
                                r * 2.0,
                                r * 2.0,
                            ));
                        }
                    }
                }
            }
        }
        None
    }
}

/// Returns a concise localized tooltip label (with shortcut) for each toolbar button.
#[must_use]
pub const fn button_tooltip(id: ToolbarButtonId, language: Language) -> &'static str {
    match language {
        Language::Zh => match id {
            ToolbarButtonId::ToolRect => "矩形",
            ToolbarButtonId::ToolEllipse => "椭圆",
            ToolbarButtonId::ToolArrow => "箭头",
            ToolbarButtonId::ToolPen => "画笔",
            ToolbarButtonId::ToolMosaic => "马赛克",
            ToolbarButtonId::ToolStep => "序号",
            ToolbarButtonId::ToolText => "文字",
            ToolbarButtonId::Undo => "撤销 (Ctrl+Z)",
            ToolbarButtonId::Redo => "重做 (Ctrl+Y)",
            ToolbarButtonId::Pin => "贴图置顶 (Ctrl+T)",
            ToolbarButtonId::Save => "另存为 (Ctrl+S)",
            ToolbarButtonId::Cancel => "取消 (Esc)",
            ToolbarButtonId::CopyConfirm => "复制到剪贴板 (Enter)",
        },
        Language::En => match id {
            ToolbarButtonId::ToolRect => "Rectangle",
            ToolbarButtonId::ToolEllipse => "Ellipse",
            ToolbarButtonId::ToolArrow => "Arrow",
            ToolbarButtonId::ToolPen => "Pen",
            ToolbarButtonId::ToolMosaic => "Mosaic",
            ToolbarButtonId::ToolStep => "Step",
            ToolbarButtonId::ToolText => "Text",
            ToolbarButtonId::Undo => "Undo (Ctrl+Z)",
            ToolbarButtonId::Redo => "Redo (Ctrl+Y)",
            ToolbarButtonId::Pin => "Pin to Desktop (Ctrl+T)",
            ToolbarButtonId::Save => "Save As (Ctrl+S)",
            ToolbarButtonId::Cancel => "Cancel (Esc)",
            ToolbarButtonId::CopyConfirm => "Copy to Clipboard (Enter)",
        },
    }
}

/// Returns a concise localized tooltip label for secondary property controls.
#[must_use]
pub const fn property_tooltip(hit: PropertyHit, language: Language) -> &'static str {
    match language {
        Language::Zh => match hit {
            PropertyHit::Weight(StrokeWeight::Thin) => "细线条",
            PropertyHit::Weight(StrokeWeight::Medium) => "中线条",
            PropertyHit::Weight(StrokeWeight::Thick) => "粗线条",
            PropertyHit::Color(0) => "苹果红",
            PropertyHit::Color(1) => "活力橙",
            PropertyHit::Color(2) => "明黄色",
            PropertyHit::Color(3) => "翡翠绿",
            PropertyHit::Color(4) => "经典蓝",
            PropertyHit::Color(_) => "陶瓷白",
        },
        Language::En => match hit {
            PropertyHit::Weight(StrokeWeight::Thin) => "Thin",
            PropertyHit::Weight(StrokeWeight::Medium) => "Medium",
            PropertyHit::Weight(StrokeWeight::Thick) => "Thick",
            PropertyHit::Color(0) => "Red",
            PropertyHit::Color(1) => "Orange",
            PropertyHit::Color(2) => "Yellow",
            PropertyHit::Color(3) => "Green",
            PropertyHit::Color(4) => "Blue",
            PropertyHit::Color(_) => "White",
        },
    }
}

/// Maps a toolbar button to its corresponding annotation tool, if any.
#[must_use]
pub const fn button_to_tool(id: ToolbarButtonId) -> Option<AnnotationTool> {
    match id {
        ToolbarButtonId::ToolRect => Some(AnnotationTool::Rect),
        ToolbarButtonId::ToolEllipse => Some(AnnotationTool::Ellipse),
        ToolbarButtonId::ToolArrow => Some(AnnotationTool::Arrow),
        ToolbarButtonId::ToolPen => Some(AnnotationTool::Pen),
        ToolbarButtonId::ToolMosaic => Some(AnnotationTool::Mosaic),
        ToolbarButtonId::ToolStep => Some(AnnotationTool::Step),
        ToolbarButtonId::ToolText => Some(AnnotationTool::Text),
        _ => None,
    }
}
