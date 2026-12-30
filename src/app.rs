use crate::{
    injector,
    loader::strategy::LoadMethod,
    process::{get_all_process, ProcessInfo},
};

use eframe::egui;
use std::path::PathBuf;

const APP_NAME: &str = "rInjector";
const LABEL_WIDTH: f32 = 80.0;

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
            selected_process: None,
            selected_method: LoadMethod::default(),
            selected_file: None,
            processes: get_all_process(),
            output: String::new(),
        }
    }

    fn is_valid(&self) -> bool {
        self.selected_process.is_some() && self.selected_file.is_some()
    }

    fn show_process_selector(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add_sized([LABEL_WIDTH, 20.0], egui::Label::new("Process"));

            egui::ComboBox::from_id_salt("process")
                .selected_text(
                    self.selected_process
                        .as_ref()
                        .map_or("Select process", |p| &p.name),
                )
                .width(220.0)
                .show_ui(ui, |ui| {
                    for process in &self.processes {
                        ui.selectable_value(
                            &mut self.selected_process,
                            Some(process.clone()),
                            format!("{} - (PID: {})", process.name, process.pid),
                        );
                    }
                });

            if ui.button("Refresh").clicked() {
                self.selected_process = None;
                self.processes = get_all_process();
            }
        });
    }

    fn show_method_selector(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add_sized([LABEL_WIDTH, 20.0], egui::Label::new("Method"));

            show_combo(ui, "", &mut self.selected_method, &METHODS);
        });
    }

    fn show_file_selector(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add_sized([LABEL_WIDTH, 20.0], egui::Label::new("DLL"));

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

            ui.label("Current:")
                .on_hover_text(
                    self.selected_file
                        .as_ref()
                        .map_or("None".to_string(), |p| p.display().to_string())
                );

            let path = self.selected_file
                .as_ref()
                .map_or("None".to_string(), |p| p.display().to_string());

            ui.add(
                egui::Label::new(path)
                    .truncate()
            );
        });
    }

    fn show_run_button(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();

        if ui.add_enabled(
            self.is_valid(),
            egui::Button::new("Inject")
                .min_size(egui::vec2(width, 45.0)),
        ).clicked() {
            if let (Some(process), Some(path)) =
                (&self.selected_process, &self.selected_file)
            {
                match injector::inject(
                    process.pid.as_u32(),
                    path.clone(),
                    self.selected_method,
                ) {
                    Ok(()) => self.output = "[SUCCESS]: Operation completed.".into(),
                    Err(error) => self.output = format!("[ERROR]: {:?}", error),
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

    fn show_credits(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);


        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("rInjector")
                    .strong()
                    .size(14.0)
            );

            ui.label(
                egui::RichText::new("Developed by MESDAF")
                    .size(11.0)
                    .color(egui::Color32::GRAY)
            );

            ui.hyperlink_to(
            "https://github.com/mesdaf/rinjector",
            "https://github.com/mesdaf/rinjector",
            );
        });
    }
}

fn show_combo<T>(
    ui: &mut egui::Ui,
    label: &str,
    selected: &mut T,
    items: &[T],
)
where
    T: Clone + PartialEq + std::fmt::Display,
{
    egui::ComboBox::from_id_salt(label)
        .selected_text(selected.to_string())
        .width(220.0)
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

            ui.add_space(8.0);

            self.show_run_button(ui);
            self.show_output(ui);

            self.show_credits(ui);
        });
    }
}

pub fn run() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([500.0, 300.0])
            .with_min_inner_size([400.0, 250.0])
            .with_resizable(false)
            .with_maximized(false)
            .with_fullscreen(false),
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|_cc| Ok(Box::new(MyApp::new()))),
    )
}
