use std::collections::HashMap;
use std::fs;
use std::path::Path;

use eframe::egui;
use egui::{Pos2, Vec2, ColorImage, TextureHandle, Mesh};
use egui_extras;
use image;
use roundable::{Roundable, Tie};
use log::debug;

struct LogicRsApp {
    and_texture: TextureHandle,
    and_pos: Vec2,
    grid_spacing: f32,
    grid_stroke: egui::Stroke,
    background_color: egui::Color32,
}

impl LogicRsApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let bytes = include_bytes!("and_gate.png");
        let img = image::load_from_memory(bytes).unwrap().to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let color_image = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
        let tex = cc.egui_ctx.load_texture("and_gate",
                                           color_image,
                                           egui::TextureOptions::LINEAR);
        Self {
            and_texture: tex,
            and_pos: Vec2::new(50., 50.),
            grid_spacing: 50.,
            grid_stroke: egui::Stroke::new(5., egui::Color32::GRAY),
            background_color: egui::Color32::WHITE
        }
    }
}

impl eframe::App for LogicRsApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let panel = egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(self.background_color))
            .show(ctx, |ui| {
                let panel_rect = ui.min_rect();
                let size = self.and_texture.size_vec2();
                let rounded_and = Vec2::new(self.and_pos.x.round_to(self.grid_spacing, Tie::Up),
                                                      self.and_pos.y.round_to(self.grid_spacing, Tie::Up));
                let rect = egui::Rect::from_min_size(panel_rect.min + rounded_and, size);
                let resp = ui.allocate_rect(rect, egui::Sense::drag());
                if resp.dragged() {
                    self.and_pos += resp.drag_delta();
                }

                let mut mesh = Mesh::with_texture(self.and_texture.id());
                mesh.add_rect_with_uv(
                    rect,
                    egui::Rect::from_min_max(Pos2::new(0., 0.), Pos2::new(1., 1.)),
                    egui::Color32::WHITE

                );
                let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, ui.id()));

                let mut x = panel_rect.min.x;
                while x < panel_rect.max.x {
                    let mut y = panel_rect.min.y;
                    while y < panel_rect.max.y {
                        // painter.line_segment([Pos2::new(x-2.0, y), Pos2::new(x+2.0, y)], self.grid_stroke);
                        // painter.line_segment([Pos2::new(x, y-2.0), Pos2::new(x, y+2.0)], self.grid_stroke);
                        painter.circle_filled(egui::Pos2::new(x, y), 2.0, egui::Color32::GRAY);
                        y += self.grid_spacing;
                    }
                    x += self.grid_spacing;
                }
                painter.add(egui::Shape::mesh(mesh));
        });

    }
}

fn main() {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native("Logic Rs",
                       native_options,
                       Box::new(|cc|{
                           egui_extras::install_image_loaders(&cc.egui_ctx);
                           Ok(Box::new(LogicRsApp::new(cc)))
                       }));
}
