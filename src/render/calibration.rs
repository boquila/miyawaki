//! A single real park draw for first-run setup. No fences or readbacks
//! are added to the interactive rendering path.
use super::*;
use std::time::Instant;

impl Renderer {
    pub(crate) fn adapter(gl: &gl::Context) -> String {
        // The native app creator has made this context current.
        unsafe {
            format!(
                "{} · {}×",
                gl.get_parameter_string(gl::RENDERER),
                gl.get_parameter_i32(gl::SAMPLES).max(1)
            )
        }
    }

    pub(crate) fn timed_draw(
        &self,
        rect: egui::Rect,
        scene: Arc<Scene>,
        view: View,
        result: Arc<Mutex<Option<f64>>>,
    ) -> egui::PaintCallback {
        let state = self.0.clone();
        let vp = view.camera.matrix(rect);
        egui::PaintCallback {
            rect,
            callback: Arc::new(eframe::egui_glow::CallbackFn::new(move |info, painter| {
                let mut device = state.lock().unwrap();
                let Some(dev) = device.as_mut() else { return };
                let gl = painter.gl();
                // Exclude the previous swap and the setup UI. Each sample
                // completes before returning, even on a deeply queued driver.
                let elapsed = unsafe {
                    gl.finish();
                    let start = Instant::now();
                    dev.paint(gl, &info, vp, &scene, &view, 0);
                    gl.finish();
                    start.elapsed()
                };
                *result.lock().unwrap() = Some(elapsed.as_secs_f64() * 1000.);
            })),
        }
    }
}
