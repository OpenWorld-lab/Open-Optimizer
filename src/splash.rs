//! The opening animation: the logo alone in the middle of the screen, in a window of its own
//! with real per-pixel transparency (a layered window), so it floats over the desktop whatever
//! the graphics driver does with OpenGL. The light tile pops up and the mark is revealed on it
//! along the diagonal. It plays while the app loads; once the app's window shows, the logo fades
//! out over it and the app's content fades in.
//!
//! The art is assets/splash.png (the same drawing as assets/icon.svg, at 512 px).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The logo is complete; the app may show from here on.
pub const DRAWN: f32 = 2.05;
/// How long the logo takes to fade out once the app shows.
const EXIT: f32 = 0.4;
/// Size of the logo's box, in points (the ring fills it like the icon fills its square).
const LOGO: f32 = 210.0;

#[derive(Default)]
struct Shared {
    drawn: AtomicBool,
    app_shown: AtomicBool,
}

pub struct Splash {
    shared: Arc<Shared>,
}

impl Splash {
    /// Opens the splash window and starts the animation on its own thread.
    pub fn start() -> Option<Splash> {
        let shared = Arc::new(Shared::default());
        let s = shared.clone();
        std::thread::Builder::new()
            .name("splash".into())
            .spawn(move || {
                #[cfg(windows)]
                win::run(&s);
                // whatever happened, never hold the app back
                s.drawn.store(true, Ordering::SeqCst);
            })
            .ok()?;
        Some(Splash { shared })
    }

    /// Blocks until the logo has been drawn (at most a few seconds), so the app never shows
    /// before the animation has played. Called while the app's window is still hidden.
    pub fn wait_until_drawn(&self) {
        let until = Instant::now() + Duration::from_secs(4);
        while !self.shared.drawn.load(Ordering::SeqCst) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// The app's window is on screen: the logo fades out.
    pub fn app_shown(&self) {
        self.shared.app_shown.store(true, Ordering::SeqCst);
    }
}

/// One frame as premultiplied BGRA (the layout a layered window takes), `n` × `n` pixels.
/// `t` is the time since the start, `exit` goes 0 → 1 as the logo fades out.
pub fn render(buf: &mut [u8], n: usize, l: f32, t: f32, exit: f32) {
    let art = art();
    let c = n as f32 / 2.0;
    let pop = ease_out_back(seg(t, 0.0, 0.6));
    let sweep = ease_in_out(seg(t, 0.6, 1.7));
    let ex = ease_in_out(exit);
    let fade = (1.0 - ex) * seg(t, 0.0, 0.2);
    let m = l * 0.94 * (0.6 + 0.4 * pop) * (1.0 - 0.12 * ex);
    const TILE: [f32; 3] = [249.0, 248.0, 244.0];

    buf[..n * n * 4].fill(0);
    let (w, h) = (art.width() as usize, art.height() as usize);
    let px_of = |x: usize, y: usize| art.get_pixel(x as u32, y as u32).0;
    for py in 0..n {
        for px in 0..n {
            let u = (px as f32 + 0.5 - c) / m + 0.5;
            let v = (py as f32 + 0.5 - c) / m + 0.5;
            if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                continue;
            }
            let (fx, fy) = (u * (w - 1) as f32, v * (h - 1) as f32);
            let (x0, y0) = (fx as usize, fy as usize);
            let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
            let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
            // bilinear, in premultiplied alpha so the rounded corners stay clean
            let mut rgba = [0.0f32; 4];
            for (p, k) in [
                (px_of(x0, y0), (1.0 - tx) * (1.0 - ty)),
                (px_of(x1, y0), tx * (1.0 - ty)),
                (px_of(x0, y1), (1.0 - tx) * ty),
                (px_of(x1, y1), tx * ty),
            ] {
                let a = p[3] as f32 / 255.0 * k;
                for ch in 0..3 {
                    rgba[ch] += p[ch] as f32 * a;
                }
                rgba[3] += a;
            }
            let cover = ((sweep * 2.3 - (u + v)) / 0.15).clamp(0.0, 1.0);
            let i = (py * n + px) * 4;
            for (k, ch) in [2usize, 1, 0].into_iter().enumerate() {
                let val = (TILE[ch] * rgba[3] * (1.0 - cover) + rgba[ch] * cover) * fade;
                buf[i + k] = val.round().clamp(0.0, 255.0) as u8;
            }
            buf[i + 3] = (rgba[3] * fade * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
}

fn art() -> &'static image::RgbaImage {
    static ART: std::sync::OnceLock<image::RgbaImage> = std::sync::OnceLock::new();
    ART.get_or_init(|| image::load_from_memory(include_bytes!("../assets/splash.png")).expect("assets/splash.png").to_rgba8())
}

/// Developer aid: OO_SPLASH_FRAMES=folder writes the whole animation as PNGs at 30 frames a
/// second (drawing, a short hold, then the fade out) and exits. Used for the README's GIF.
pub fn write_frames(dir: &str) {
    let n = 400usize;
    let mut buf = vec![0u8; n * n * 4];
    let _ = std::fs::create_dir_all(dir);
    let fps = 30.0;
    let hold = 2.6;
    let mut frames: Vec<(f32, f32)> = (0..(hold * fps) as usize).map(|i| (i as f32 / fps, 0.0)).collect();
    frames.extend((0..=(EXIT * fps) as usize).map(|i| (hold + i as f32 / fps, i as f32 / (EXIT * fps))));
    for (k, (t, e)) in frames.into_iter().enumerate() {
        render(&mut buf, n, 230.0, t, e);
        // back to straight RGBA for the PNG
        let mut rgba = vec![0u8; n * n * 4];
        for i in 0..n * n {
            let a = buf[i * 4 + 3] as f32 / 255.0;
            for k in 0..3 {
                rgba[i * 4 + k] = if a > 0.0 { (buf[i * 4 + 2 - k] as f32 / a).min(255.0) as u8 } else { 0 };
            }
            rgba[i * 4 + 3] = buf[i * 4 + 3];
        }
        let _ = image::save_buffer(format!("{dir}/{k:03}.png"), &rgba, n as u32, n as u32, image::ExtendedColorType::Rgba8);
    }
}

fn seg(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

pub fn ease_in_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x < 0.5 { 4.0 * x * x * x } else { 1.0 - (-2.0 * x + 2.0).powi(3) / 2.0 }
}

fn ease_out_back(x: f32) -> f32 {
    let (c1, c3) = (1.70158, 2.70158);
    1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2)
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::{POINT, RECT, SIZE};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::HiDpi::{GetDpiForSystem, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn run(shared: &Shared) {
        unsafe {
            // sharp on high-DPI screens (the app's window asks for the same)
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let scale = GetDpiForSystem() as f32 / 96.0;
            let l = LOGO * scale;
            let n = (l * 1.7).ceil() as i32;

            let hinst = GetModuleHandleW(null());
            let class = wide("OpenOptimizerSplash");
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(DefWindowProcW),
                hInstance: hinst,
                lpszClassName: class.as_ptr(),
                ..std::mem::zeroed()
            };
            RegisterClassExW(&wc);
            // centered on the work area of the main screen
            let mut area: RECT = std::mem::zeroed();
            SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut RECT as *mut _, 0);
            let x = (area.left + area.right) / 2 - n / 2;
            let y = (area.top + area.bottom) / 2 - n / 2;
            let title = wide("Open Optimizer");
            // layered (per-pixel alpha), on top, no taskbar button, never takes focus or clicks
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
                class.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                x,
                y,
                n,
                n,
                null_mut(),
                null_mut(),
                hinst,
                null(),
            );
            if hwnd.is_null() {
                return;
            }
            let screen = GetDC(null_mut());
            let mem = CreateCompatibleDC(screen);
            let mut bmi: BITMAPINFO = std::mem::zeroed();
            bmi.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: n,
                biHeight: -n, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            };
            let mut bits: *mut core::ffi::c_void = null_mut();
            let dib = CreateDIBSection(mem, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if dib.is_null() || bits.is_null() {
                DestroyWindow(hwnd);
                return;
            }
            let old = SelectObject(mem, dib as _);
            let buf = std::slice::from_raw_parts_mut(bits as *mut u8, (n * n * 4) as usize);
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let (pos, size, src) = (POINT { x, y }, SIZE { cx: n, cy: n }, POINT { x: 0, y: 0 });

            let start = Instant::now();
            let mut exit_at: Option<Instant> = None;
            let mut shown = false;
            loop {
                let mut msg: MSG = std::mem::zeroed();
                while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                let t = start.elapsed().as_secs_f32();
                if t >= DRAWN {
                    shared.drawn.store(true, Ordering::SeqCst);
                }
                // the app is on screen (or never came: give up after a while)
                if exit_at.is_none() && t >= DRAWN && (shared.app_shown.load(Ordering::SeqCst) || t > 20.0) {
                    exit_at = Some(Instant::now());
                }
                let exit = exit_at.map_or(0.0, |e| e.elapsed().as_secs_f32() / EXIT);
                if exit >= 1.0 {
                    break;
                }
                render(buf, n as usize, l, t, exit);
                GdiFlush();
                UpdateLayeredWindow(hwnd, screen, &pos, &size, mem, &src, 0, &blend, ULW_ALPHA);
                if !shown {
                    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    shown = true;
                }
                std::thread::sleep(Duration::from_millis(6));
            }
            SelectObject(mem, old);
            DeleteObject(dib as _);
            DeleteDC(mem);
            ReleaseDC(null_mut(), screen);
            DestroyWindow(hwnd);
        }
    }
}
