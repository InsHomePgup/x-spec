use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{PhysicalSize, PlatformError, Rgb8Pixel, SharedPixelBuffer};

struct ShotPlatform {
    window: Rc<MinimalSoftwareWindow>,
    clock_ms: Arc<AtomicU64>,
}

impl Platform for ShotPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.window.clone())
    }

    fn duration_since_start(&self) -> Duration {
        Duration::from_millis(self.clock_ms.load(Ordering::Relaxed))
    }
}

pub struct HeadlessHandle {
    window: Rc<MinimalSoftwareWindow>,
    clock_ms: Arc<AtomicU64>,
}

pub fn init_headless_platform() -> Result<HeadlessHandle, PlatformError> {
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let clock_ms = Arc::new(AtomicU64::new(1000));
    let platform = ShotPlatform {
        window: window.clone(),
        clock_ms: clock_ms.clone(),
    };
    slint::platform::set_platform(Box::new(platform))
        .map_err(|e| PlatformError::Other(e.to_string()))?;
    Ok(HeadlessHandle { window, clock_ms })
}

impl HeadlessHandle {
    pub fn capture_png(&self, path: &Path, width: u32, height: u32) -> Result<(), String> {
        self.window.set_size(PhysicalSize::new(width, height));
        self.clock_ms.fetch_add(300, Ordering::Relaxed);
        slint::platform::update_timers_and_animations();
        self.clock_ms.fetch_add(300, Ordering::Relaxed);
        slint::platform::update_timers_and_animations();
        self.window.request_redraw();

        let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(width, height);
        self.window.draw_if_needed(|renderer| {
            renderer.render(buf.make_mut_slice(), width as usize);
        });

        let file = File::create(path).map_err(|e| e.to_string())?;
        let w = BufWriter::new(file);
        let mut encoder = png::Encoder::new(w, width, height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(buf.as_bytes()).map_err(|e| e.to_string())?;
        Ok(())
    }
}
