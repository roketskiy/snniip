//! Clipboard writers for transparent PNG, compatible CF_DIB, and Unicode text.

use std::ptr;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Foundation::HGLOBAL;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::BI_RGB;
use windows::Win32::Graphics::Gdi::BITMAPINFOHEADER;
use windows::Win32::System::DataExchange::CloseClipboard;
use windows::Win32::System::DataExchange::EmptyClipboard;
use windows::Win32::System::DataExchange::GetClipboardData;
use windows::Win32::System::DataExchange::IsClipboardFormatAvailable;
use windows::Win32::System::DataExchange::OpenClipboard;
use windows::Win32::System::DataExchange::RegisterClipboardFormatW;
use windows::Win32::System::DataExchange::SetClipboardData;
use windows::Win32::System::Memory::GMEM_MOVEABLE;
use windows::Win32::System::Memory::GlobalAlloc;
use windows::Win32::System::Memory::GlobalLock;
use windows::Win32::System::Memory::GlobalUnlock;
use windows::Win32::System::Ole::CF_DIB;
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::core::w;

/// Diagnostic summary of image formats currently available on the system clipboard.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClipboardStatus {
    pub has_png: bool,
    pub has_dib: bool,
}

/// Copies a straight-alpha BGRA image to the system clipboard in both `"PNG"` (alpha-preserving)
/// and `CF_DIB` (white-composited bottom-up 32bpp for legacy Win32 apps).
pub fn copy_bgra_image(hwnd: HWND, bgra: &[u8], width: u32, height: u32) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err("cannot copy empty image".to_owned());
    }
    let expected = (width as usize) * (height as usize) * 4;
    if bgra.len() != expected {
        return Err("image buffer size mismatch".to_owned());
    }

    let png_bytes = encode_bgra_as_png_bytes(bgra, width, height)?;
    let dib_bytes = build_bottom_up_dib(bgra, width, height);
    let png_format = register_png_format()?;

    let _guard = ClipboardGuard::open(hwnd)?;
    // SAFETY: Clipboard is exclusively opened by `ClipboardGuard`.
    unsafe {
        EmptyClipboard().map_err(|err| format!("EmptyClipboard failed: {err}"))?;
    }

    set_global_clipboard_bytes(png_format, &png_bytes)?;
    set_global_clipboard_bytes(u32::from(CF_DIB.0), &dib_bytes)?;
    Ok(())
}

/// Copies UTF-16 text (e.g. a picked `#RRGGBB` color) to the system clipboard.
pub fn copy_unicode_text(hwnd: HWND, text: &str) -> Result<(), String> {
    let utf16: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: `utf16` is initialized and contiguous; viewing as bytes has exact length `len * 2`.
    let bytes = unsafe { std::slice::from_raw_parts(utf16.as_ptr().cast::<u8>(), utf16.len() * 2) };
    let _guard = ClipboardGuard::open(hwnd)?;
    // SAFETY: Clipboard is exclusively opened by `ClipboardGuard`.
    unsafe {
        EmptyClipboard().map_err(|err| format!("EmptyClipboard failed: {err}"))?;
    }
    set_global_clipboard_bytes(u32::from(CF_UNICODETEXT.0), bytes)
}

/// Checks whether `"PNG"` and `CF_DIB` are currently readable on the system clipboard.
pub fn read_clipboard_formats(hwnd: HWND) -> Result<ClipboardStatus, String> {
    let png_format = register_png_format()?;
    let _guard = ClipboardGuard::open(hwnd)?;
    // SAFETY: Clipboard is opened by `ClipboardGuard`; format queries do not retain pointers.
    unsafe {
        let has_png =
            IsClipboardFormatAvailable(png_format).is_ok() && GetClipboardData(png_format).is_ok();
        let has_dib = IsClipboardFormatAvailable(u32::from(CF_DIB.0)).is_ok()
            && GetClipboardData(u32::from(CF_DIB.0)).is_ok();
        Ok(ClipboardStatus { has_png, has_dib })
    }
}

struct ClipboardGuard;

impl ClipboardGuard {
    fn open(hwnd: HWND) -> Result<Self, String> {
        // SAFETY: Opens clipboard associated with `hwnd`; paired with `CloseClipboard` in `Drop`.
        unsafe {
            OpenClipboard(Some(hwnd)).map_err(|err| format!("OpenClipboard failed: {err}"))?;
        }
        Ok(Self)
    }
}

impl Drop for ClipboardGuard {
    fn drop(&mut self) {
        // SAFETY: Closes the clipboard opened in `ClipboardGuard::open`.
        unsafe {
            let _ = CloseClipboard();
        }
    }
}

fn register_png_format() -> Result<u32, String> {
    // SAFETY: `"PNG"` is a null-terminated static UTF-16 string.
    let fmt = unsafe { RegisterClipboardFormatW(w!("PNG")) };
    if fmt == 0 {
        Err("RegisterClipboardFormatW(\"PNG\") failed".to_owned())
    } else {
        Ok(fmt)
    }
}

fn set_global_clipboard_bytes(format: u32, data: &[u8]) -> Result<(), String> {
    // SAFETY: Allocates moveable global memory, copies `data`, unlocks, and transfers ownership to clipboard on success.
    unsafe {
        let hglobal: HGLOBAL = GlobalAlloc(GMEM_MOVEABLE, data.len())
            .map_err(|err| format!("GlobalAlloc failed: {err}"))?;
        let dst = GlobalLock(hglobal);
        if dst.is_null() {
            return Err("GlobalLock returned null".to_owned());
        }
        ptr::copy_nonoverlapping(data.as_ptr(), dst.cast::<u8>(), data.len());
        let _ = GlobalUnlock(hglobal);
        SetClipboardData(format, Some(HANDLE(hglobal.0)))
            .map_err(|err| format!("SetClipboardData({format}) failed: {err}"))?;
    }
    Ok(())
}

fn encode_bgra_as_png_bytes(bgra: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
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
    let mut out = Vec::with_capacity(rgba.len() / 2);
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|err| format!("PNG header error: {err}"))?;
        writer
            .write_image_data(&rgba)
            .map_err(|err| format!("PNG write error: {err}"))?;
    }
    Ok(out)
}

fn build_bottom_up_dib(bgra: &[u8], width: u32, height: u32) -> Vec<u8> {
    let header_size = size_of::<BITMAPINFOHEADER>();
    let row_bytes = (width as usize) * 4;
    let mut dib = vec![0_u8; header_size + row_bytes * (height as usize)];

    let header = BITMAPINFOHEADER {
        biSize: header_size as u32,
        biWidth: width as i32,
        biHeight: height as i32,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        biSizeImage: (row_bytes * (height as usize)) as u32,
        ..Default::default()
    };
    // SAFETY: `header` is POD and fits within the first `header_size` bytes of `dib`.
    unsafe {
        ptr::copy_nonoverlapping(
            (&raw const header).cast::<u8>(),
            dib.as_mut_ptr(),
            header_size,
        );
    }

    // Composite straight alpha over white for legacy apps that ignore alpha in CF_DIB.
    for y in 0..(height as usize) {
        let src_row = &bgra[y * row_bytes..(y + 1) * row_bytes];
        let dst_y = (height as usize) - 1 - y;
        let dst_row =
            &mut dib[header_size + dst_y * row_bytes..header_size + (dst_y + 1) * row_bytes];
        for (src_px, dst_px) in src_row
            .as_chunks::<4>()
            .0
            .iter()
            .zip(dst_row.as_chunks_mut::<4>().0.iter_mut())
        {
            let a = u16::from(src_px[3]);
            let inv_a = 255 - a;
            dst_px[0] = ((u16::from(src_px[0]) * a + 255 * inv_a) / 255) as u8;
            dst_px[1] = ((u16::from(src_px[1]) * a + 255 * inv_a) / 255) as u8;
            dst_px[2] = ((u16::from(src_px[2]) * a + 255 * inv_a) / 255) as u8;
            dst_px[3] = 255;
        }
    }

    dib
}
