use crate::{injector, loader::strategy::LoadMethod, process::{ProcessInfo, get_all_process}};

use eframe::egui;
use std::path::PathBuf;

const APP_NAME: &str = "rInjector - MESDAF";
const METHODS: [LoadMethod; 2] = [
    LoadMethod::NaiveLoadLibrary,
    LoadMethod::RobustLoadLibrary,
];


#[derive(Default)]
struct MyApp {
    selected_process: Option<ProcessInfo>,
    selected_method: LoadMethod,
    selected_file: Option<PathBuf>,
    processes: Vec<ProcessInfo>,
    output: String,
}

impl MyApp {
    fn new() -> Self {
    Self {
        selected_file: None,
        selected_process: None,
        selected_method: LoadMethod::default(),
        processes: get_all_process(),
        output: String::new()
        }
    }

    fn is_valid(&self) -> bool {
        self.selected_process.is_some()
            && self.selected_file.is_some()
    }

    fn show_process_selector(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            egui::ComboBox::from_label("Process")
                .selected_text(
                    self.selected_process
                        .as_ref()
                        .map_or("Select process", |p| &p.name)
                )
                .show_ui(ui, |ui| {
                    for process in &self.processes {
                        ui.selectable_value(
                            &mut self.selected_process,
                            Some(process.clone()),
                            format!("{} ({})", process.name, process.pid),
                        );
                    }
                });

            if ui.button("🔄").clicked() {
                self.selected_process = None;
                self.processes = get_all_process();
            }
        });
    }

    fn show_method_selector(&mut self, ui: &mut egui::Ui) {
        show_combo(
            ui,
            "Method",
            &mut self.selected_method,
            &METHODS,
        );
    }

    fn show_file_selector(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Select DLL").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Dynamic Library", &["dll"])
                    .pick_file()
                {
                    self.selected_file = Some(path);
                }
            }

            let current = self.selected_file
                .as_ref()
                .map_or("None".to_string(), |p| p.display().to_string());

            ui.label(format!("Current: {current}"));
        });
    }

    fn show_run_button(&mut self, ui: &mut egui::Ui) {
        if ui.add_enabled(
            self.is_valid(),
            egui::Button::new("▶ Inject"),
        ).clicked() {
            if let (Some(process), Some(path)) =
                (&self.selected_process, &self.selected_file)
            {
               match injector::inject(
                    process.pid.as_u32(),
                    path.clone(),
                    self.selected_method,
                ) {
                    Ok(()) => {
                        self.output = String::from("[SUCCESS]: Operation completed.");
                    }
                    Err(error) => {
                        self.output = format!("[ERROR]: {:?}", error);
                    }
                }
            }
        }
    }

    fn show_output(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        ui.label("Output:");

        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(&self.output);
        });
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

            self.show_process_selector(ui);
            self.show_method_selector(ui);
            self.show_file_selector(ui);
            self.show_run_button(ui);

            self.show_output(ui);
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
