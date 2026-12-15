//! Ultra-fast DXGI 1.2 Desktop Duplication capture for single-monitor setups.

use std::ptr;
use std::time::Instant;

use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::D3D11_CPU_ACCESS_READ;
use windows::Win32::Graphics::Direct3D11::D3D11_CREATE_DEVICE_BGRA_SUPPORT;
use windows::Win32::Graphics::Direct3D11::D3D11_MAP_READ;
use windows::Win32::Graphics::Direct3D11::D3D11_MAPPED_SUBRESOURCE;
use windows::Win32::Graphics::Direct3D11::D3D11_SDK_VERSION;
use windows::Win32::Graphics::Direct3D11::D3D11_TEXTURE2D_DESC;
use windows::Win32::Graphics::Direct3D11::D3D11_USAGE_STAGING;
use windows::Win32::Graphics::Direct3D11::D3D11CreateDevice;
use windows::Win32::Graphics::Direct3D11::ID3D11Device;
use windows::Win32::Graphics::Direct3D11::ID3D11DeviceContext;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::Win32::Graphics::Dxgi::CreateDXGIFactory1;
use windows::Win32::Graphics::Dxgi::DXGI_OUTDUPL_FRAME_INFO;
use windows::Win32::Graphics::Dxgi::IDXGIAdapter1;
use windows::Win32::Graphics::Dxgi::IDXGIFactory1;
use windows::Win32::Graphics::Dxgi::IDXGIOutput1;
use windows::Win32::Graphics::Dxgi::IDXGIOutputDuplication;
use windows::Win32::Graphics::Dxgi::IDXGIResource;
use windows::core::Interface;

use super::frame::CaptureEngine;
use super::frame::CapturedFrame;
use crate::win32::ScreenBounds;

/// Attempts to capture the primary display using DXGI Desktop Duplication within <= 15 ms.
///
/// Multi-monitor or static/unavailable frames return `Err`, allowing immediate GDI fallback.
pub fn capture_dxgi(bounds: ScreenBounds) -> Result<CapturedFrame, String> {
    let start = Instant::now();

    // SAFETY: Creates temporary DXGI factory, D3D11 device, and output duplication, releasing all on scope exit.
    unsafe {
        let factory: IDXGIFactory1 =
            CreateDXGIFactory1().map_err(|err| format!("CreateDXGIFactory1 failed: {err}"))?;
        let adapter: IDXGIAdapter1 = factory
            .EnumAdapters1(0)
            .map_err(|err| format!("EnumAdapters1(0) failed: {err}"))?;

        // If a second output exists, prefer GDI virtual-screen capture so multi-monitor stitching is seamless.
        if adapter.EnumOutputs(1).is_ok() {
            return Err("multi-output layout uses GDI virtual-screen capture".to_owned());
        }

        let output0 = adapter
            .EnumOutputs(0)
            .map_err(|err| format!("EnumOutputs(0) failed: {err}"))?;
        let output1: IDXGIOutput1 = output0
            .cast()
            .map_err(|err| format!("IDXGIOutput1 cast failed: {err}"))?;
        let desc = output1
            .GetDesc()
            .map_err(|err| format!("GetDesc failed: {err}"))?;
        let out_w = desc.DesktopCoordinates.right - desc.DesktopCoordinates.left;
        let out_h = desc.DesktopCoordinates.bottom - desc.DesktopCoordinates.top;
        if out_w != bounds.width || out_h != bounds.height {
            return Err("output dimensions differ from virtual screen bounds".to_owned());
        }

        let mut device: Option<ID3D11Device> = None;
        let mut context: Option<ID3D11DeviceContext> = None;
        D3D11CreateDevice(
            &adapter,
            D3D_DRIVER_TYPE_UNKNOWN,
            Default::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )
        .map_err(|err| format!("D3D11CreateDevice failed: {err}"))?;

        let device = device.ok_or_else(|| "D3D11CreateDevice returned null device".to_owned())?;
        let context =
            context.ok_or_else(|| "D3D11CreateDevice returned null context".to_owned())?;

        let duplication: IDXGIOutputDuplication = output1
            .DuplicateOutput(&device)
            .map_err(|err| format!("DuplicateOutput failed: {err}"))?;

        let mut frame_info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut desktop_resource: Option<IDXGIResource> = None;
        duplication
            .AcquireNextFrame(15, &mut frame_info, &mut desktop_resource)
            .map_err(|err| format!("AcquireNextFrame timed out or failed: {err}"))?;

        let result = (|| -> Result<CapturedFrame, String> {
            let resource = desktop_resource
                .ok_or_else(|| "AcquireNextFrame returned no resource".to_owned())?;
            let src_tex: ID3D11Texture2D = resource
                .cast()
                .map_err(|err| format!("resource to ID3D11Texture2D cast failed: {err}"))?;

            let mut tex_desc = D3D11_TEXTURE2D_DESC::default();
            src_tex.GetDesc(&mut tex_desc);
            if tex_desc.Format != DXGI_FORMAT_B8G8R8A8_UNORM {
                return Err("non-BGRA DXGI desktop format; falling back to GDI".to_owned());
            }

            let staging_desc = D3D11_TEXTURE2D_DESC {
                Width: tex_desc.Width,
                Height: tex_desc.Height,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags: 0,
            };

            let mut staging: Option<ID3D11Texture2D> = None;
            device
                .CreateTexture2D(&staging_desc, None, Some(&mut staging))
                .map_err(|err| format!("CreateTexture2D(staging) failed: {err}"))?;
            let staging = staging.ok_or_else(|| "CreateTexture2D returned null".to_owned())?;

            context.CopyResource(&staging, &src_tex);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            context
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .map_err(|err| format!("Map staging texture failed: {err}"))?;

            let width = tex_desc.Width as usize;
            let height = tex_desc.Height as usize;
            let dst_stride = width * 4;
            let mut bgra = vec![0_u8; dst_stride * height];
            let src_ptr = mapped.pData.cast::<u8>();
            let src_pitch = mapped.RowPitch as usize;

            for y in 0..height {
                let src_row = src_ptr.add(y * src_pitch);
                let dst_row = bgra.as_mut_ptr().add(y * dst_stride);
                ptr::copy_nonoverlapping(src_row, dst_row, dst_stride);
            }
            context.Unmap(&staging, 0);

            // Force opaque alpha and verify frame is not completely empty/all-zero.
            let mut has_non_zero = false;
            for px in bgra.as_chunks_mut::<4>().0 {
                if px[0] != 0 || px[1] != 0 || px[2] != 0 {
                    has_non_zero = true;
                }
                px[3] = 255;
            }
            if !has_non_zero && frame_info.LastPresentTime == 0 {
                return Err("DXGI frame has no desktop presentation yet".to_owned());
            }

            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            Ok(CapturedFrame {
                bounds,
                bgra,
                capture_ms: elapsed,
                engine: CaptureEngine::Dxgi,
            })
        })();

        let _ = duplication.ReleaseFrame();
        result
    }
}
