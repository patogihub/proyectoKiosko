use eframe::egui;
use shared::{Item, NuevoItem};

fn main() -> eframe::Result {
    let opciones = eframe::NativeOptions::default();
    eframe::run_native(
        "Sistema Kiosko - Rust",
        opciones,
        Box::new(|_cc| Ok(Box::new(AppKiosko::default()))),
    )
}

#[derive(Default)]
struct AppKiosko {
    nuevo_titulo: String,
    items: Vec<Item>,
    cargado_inicial: bool,
}

impl eframe::App for AppKiosko {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.cargado_inicial {
            self.cargar_items();
            self.cargado_inicial = true;
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Gestión de Kiosko");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Nuevo registro:");
                ui.text_edit_singleline(&mut self.nuevo_titulo);

                if ui.button("Agregar").clicked() && !self.nuevo_titulo.trim().is_empty() {
                    let cliente = reqwest::blocking::Client::new();
                    let _ = cliente
                        .post("http://127.0.0.1:3000/items")
                        .json(&NuevoItem {
                            titulo: self.nuevo_titulo.trim().to_string(),
                        })
                        .send();
                    self.nuevo_titulo.clear();
                    self.cargar_items();
                }

                if ui.button("Refrescar").clicked() {
                    self.cargar_items();
                }
            });

            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| {
                for item in &self.items {
                    ui.label(format!("#{} — {}", item.id, item.titulo));
                }
            });
        });
    }
}

impl AppKiosko {
    fn cargar_items(&mut self) {
        if let Ok(resp) = reqwest::blocking::get("http://127.0.0.1:3000/items") {
            if let Ok(lista) = resp.json::<Vec<Item>>() {
                self.items = lista;
            }
        }
    }
}