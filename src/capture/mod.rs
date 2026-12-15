//! Fast virtual-screen capture, frame masking, and rounded window detection.

pub mod frame;
pub mod gdi;
pub mod window_detector;

pub use frame::CaptureEngine;
pub use frame::CapturedFrame;
pub use frame::RectI;
pub use frame::apply_rounded_mask_bgra;
pub use frame::capture_virtual_screen;
pub use frame::save_bgra_png;
pub use frame::save_opaque_bgra_png;
pub use window_detector::DetectedWindow;
pub use window_detector::detect_windows;
pub use window_detector::window_corner_radius;
