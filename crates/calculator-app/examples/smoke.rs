use eframe::{App, egui};
struct Smoke {
    app: calculator::CalculatorApp,
    frames: u8,
}
impl App for Smoke {
    fn ui(&mut self, root: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = &root.ctx().clone();
        self.app.ui(root, frame);
        self.frames += 1;
        if self.frames >= 3 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else {
            ctx.request_repaint();
        }
    }
}
fn main() -> eframe::Result {
    eframe::run_native(
        "Calculator smoke",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            let state = cc.wgpu_render_state.as_ref().expect("wgpu renderer");
            let info = state.adapter.get_info();
            println!(
                "Renderer: {:?} / {} ({:?})",
                info.backend, info.name, info.device_type
            );
            Ok(Box::new(Smoke {
                app: calculator::CalculatorApp::new(cc),
                frames: 0,
            }))
        }),
    )
}
