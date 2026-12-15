//! Reliable GDI virtual-screen capture (`BitBlt` with `SRCCOPY | CAPTUREBLT`).

use std::ptr;
use std::time::Instant;

use windows::Win32::Graphics::Gdi::BI_RGB;
use windows::Win32::Graphics::Gdi::BITMAPINFO;
use windows::Win32::Graphics::Gdi::BITMAPINFOHEADER;
use windows::Win32::Graphics::Gdi::BitBlt;
use windows::Win32::Graphics::Gdi::CAPTUREBLT;
use windows::Win32::Graphics::Gdi::CreateCompatibleDC;
use windows::Win32::Graphics::Gdi::CreateDIBSection;
use windows::Win32::Graphics::Gdi::DIB_RGB_COLORS;
use windows::Win32::Graphics::Gdi::DeleteDC;
use windows::Win32::Graphics::Gdi::DeleteObject;
use windows::Win32::Graphics::Gdi::GetDC;
use windows::Win32::Graphics::Gdi::ReleaseDC;
use windows::Win32::Graphics::Gdi::SRCCOPY;
use windows::Win32::Graphics::Gdi::SelectObject;

use super::frame::CaptureEngine;
use super::frame::CapturedFrame;
use crate::win32::ScreenBounds;

/// Captures the full virtual desktop via GDI `BitBlt` into a top-down BGRA buffer.
pub fn capture_gdi(bounds: ScreenBounds) -> Result<CapturedFrame, String> {
    let start = Instant::now();
    let width = bounds.width.max(1);
    let height = bounds.height.max(1);

    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        bmiColors: [Default::default(); 1],
    };

    // SAFETY: Acquires screen DC, creates a top-down 32bpp DIB section, blits the virtual screen,
    // copies pixels into owned Vec<u8>, and releases every GDI handle before returning.
    unsafe {
        let screen_dc = GetDC(None);
        if screen_dc.is_invalid() {
            return Err("GetDC(None) failed".to_owned());
        }
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        if mem_dc.is_invalid() {
            let _ = ReleaseDC(None, screen_dc);
            return Err("CreateCompatibleDC failed".to_owned());
        }

        let mut bits_ptr: *mut core::ffi::c_void = ptr::null_mut();
        let bmp = match CreateDIBSection(Some(mem_dc), &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0)
        {
            Ok(bmp) => bmp,
            Err(err) => {
                let _ = DeleteDC(mem_dc);
                let _ = ReleaseDC(None, screen_dc);
                return Err(format!("CreateDIBSection failed: {err}"));
            }
        };

        if bits_ptr.is_null() {
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mem_dc);
            let _ = ReleaseDC(None, screen_dc);
            return Err("CreateDIBSection returned null pixel pointer".to_owned());
        }

        let old_obj = SelectObject(mem_dc, bmp.into());
        let blit_res = BitBlt(
            mem_dc,
            0,
            0,
            width,
            height,
            Some(screen_dc),
            bounds.x,
            bounds.y,
            SRCCOPY | CAPTUREBLT,
        );
        let _ = SelectObject(mem_dc, old_obj);

        let byte_len = (width as usize) * (height as usize) * 4;
        let mut bgra = Vec::with_capacity(byte_len);
        if blit_res.is_ok() {
            // SAFETY: `bgra` has capacity `byte_len` and `bits_ptr` points to `byte_len` valid bytes
            // written by `BitBlt`; `set_len` immediately initializes the full slice.
            ptr::copy_nonoverlapping(bits_ptr.cast::<u8>(), bgra.as_mut_ptr(), byte_len);
            bgra.set_len(byte_len);
        }

        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);

        blit_res.map_err(|err| format!("BitBlt failed: {err}"))?;

        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        Ok(CapturedFrame {
            bounds,
            bgra,
            capture_ms: elapsed,
            engine: CaptureEngine::Gdi,
        })
    }
}
