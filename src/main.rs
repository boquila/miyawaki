struct Test;
impl eframe::App for Test {
fn ui(&mut self,ui:&mut egui::Ui,_:&mut eframe::Frame){ui.label("Test");ui.ctx().request_screenshot(|img| eprintln!("{:?}",img.size)); ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);}
}
fn main()->eframe::Result {eframe::run_native("Test",eframe::NativeOptions{depth_buffer:24,multisampling:4,..Default::default()},Box::new(|cc|{use eframe::glow::HasContext; eprintln!("{}",unsafe {cc.gl.as_ref().unwrap().get_parameter_string(eframe::glow::VERSION)});Ok(Box::new(Test))}))}
