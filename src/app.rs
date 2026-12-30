use crate::loader::strategy::LoadMethod;

use super::process::get_all_process_name;

use eframe::egui;

const APP_NAME: &str = "rInjector - MESDAF";
const METHODS: [LoadMethod; 2] = [
    LoadMethod::NaiveLoadLibrary,
    LoadMethod::RobustLoadLibrary,
];


#[derive(Default)]
struct MyApp {
    selected_process: String,
    selected_method: LoadMethod,
    processes: Vec<String>,
}

impl MyApp {
    fn new() -> Self {
        Self {
            selected_process: String::new(),
            selected_method: LoadMethod::default(),
            processes: get_all_process_name(),
        }
    }
}

fn show_combo<T>(ui: &mut egui::Ui, label: &str, selected: &mut T, items: &[T])
where
    T: Clone + PartialEq + std::fmt::Display,
{
    egui::ComboBox::from_label(label)
        .selected_text(selected.to_string())
        .show_ui(ui, |ui| {
            for item in items {
                ui.selectable_value(selected, item.clone(), item.to_string());
            }
        });
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                show_combo(ui, "Process", &mut self.selected_process, &self.processes);

                if ui.button("🔄").clicked() {
                    self.selected_process = String::new();
                    self.processes = get_all_process_name();
                }
            });

            ui.horizontal(|ui| {
                show_combo(ui, "Method", &mut self.selected_method, &METHODS);
            });
        });
    }
}

pub fn run() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|_cc| Ok(Box::new(MyApp::new()))),
    )
}
