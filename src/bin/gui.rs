//! MacCleaner: window app. Scan, tick what to remove, click Clean.
use eframe::egui;
use mac_cleaner::{clean, human, review, scan, Found};
use std::sync::{Arc, Mutex};
use std::thread;

struct Row {
    found: Found,
    checked: bool,
}

enum State {
    Scanning,
    Ready,
    Cleaning,
}

struct Shared {
    state: State,
    rows: Vec<Row>,
    review: Vec<(&'static str, &'static str, u64)>,
    message: String,
}

struct App {
    shared: Arc<Mutex<Shared>>,
    confirm: bool,
}

fn start_scan(shared: &Arc<Mutex<Shared>>, ctx: &egui::Context, message: Option<String>) {
    {
        let mut s = shared.lock().unwrap();
        s.state = State::Scanning;
        if let Some(m) = message {
            s.message = m;
        }
    }
    let shared = shared.clone();
    let ctx = ctx.clone();
    thread::spawn(move || {
        let rows: Vec<Row> = scan(&[]).into_iter().map(|f| Row { found: f, checked: true }).collect();
        let rev = review();
        let mut s = shared.lock().unwrap();
        s.rows = rows;
        s.review = rev;
        s.state = State::Ready;
        drop(s);
        ctx.request_repaint();
    });
}

fn start_clean(shared: &Arc<Mutex<Shared>>, ctx: &egui::Context) {
    let picked: Vec<Found> = {
        let mut s = shared.lock().unwrap();
        s.state = State::Cleaning;
        s.rows
            .drain(..)
            .filter(|r| r.checked)
            .map(|r| r.found)
            .collect()
    };
    let shared = shared.clone();
    let ctx = ctx.clone();
    thread::spawn(move || {
        let (mut freed, mut errs) = (0u64, 0usize);
        for f in &picked {
            let (b, e) = clean(f);
            freed += b;
            errs += e.len();
        }
        let msg = if errs > 0 {
            format!("Freed {}. {} item(s) could not be deleted (in use or no permission).", human(freed), errs)
        } else {
            format!("Done. Freed {}.", human(freed))
        };
        let rows: Vec<Row> = scan(&[]).into_iter().map(|f| Row { found: f, checked: true }).collect();
        let mut s = shared.lock().unwrap();
        s.rows = rows;
        s.message = msg;
        s.state = State::Ready;
        drop(s);
        ctx.request_repaint();
    });
}

enum Action {
    Clean,
    Rescan,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut action: Option<Action> = None;
        let mut confirm = self.confirm;
        {
            let mut s = self.shared.lock().unwrap();
            egui::CentralPanel::default().show(ui, |ui| {
                ui.heading("Mac Cleaner");
                ui.label("Removes caches that apps rebuild by themselves. Your files are never touched.");
                ui.add_space(8.0);

                match s.state {
                    State::Scanning => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Scanning...");
                        });
                    }
                    State::Cleaning => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Cleaning...");
                        });
                    }
                    State::Ready => {
                        if !s.message.is_empty() {
                            ui.colored_label(egui::Color32::from_rgb(40, 150, 70), s.message.clone());
                            ui.add_space(4.0);
                        }
                        if s.rows.is_empty() {
                            ui.label("Nothing to clean. Your Mac is tidy.");
                        } else {
                            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                                egui::Grid::new("rows").striped(true).num_columns(3).spacing([16.0, 6.0]).show(ui, |ui| {
                                    for r in s.rows.iter_mut() {
                                        ui.checkbox(&mut r.checked, r.found.name);
                                        ui.label(human(r.found.size));
                                        ui.weak(r.found.note);
                                        ui.end_row();
                                    }
                                });
                            });
                            let total: u64 = s.rows.iter().filter(|r| r.checked).map(|r| r.found.size).sum();
                            ui.add_space(8.0);
                            ui.strong(format!("Selected: {}", human(total)));
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                if confirm {
                                    ui.colored_label(
                                        egui::Color32::from_rgb(200, 60, 40),
                                        format!("Permanently delete {}? This cannot be undone.", human(total)),
                                    );
                                    if ui.button("Yes, delete").clicked() {
                                        confirm = false;
                                        action = Some(Action::Clean);
                                    }
                                    if ui.button("Cancel").clicked() {
                                        confirm = false;
                                    }
                                } else if ui.add_enabled(total > 0, egui::Button::new("Clean selected")).clicked() {
                                    confirm = true;
                                }
                            });
                        }
                        ui.add_space(6.0);
                        if !confirm && ui.button("Rescan").clicked() {
                            action = Some(Action::Rescan);
                        }
                        if !s.review.is_empty() {
                            ui.add_space(10.0);
                            ui.separator();
                            ui.collapsing("Big folders to check yourself (never deleted)", |ui| {
                                for (name, what, size) in &s.review {
                                    ui.label(format!("{}  -  {}  ({})", name, human(*size), what));
                                }
                            });
                        }
                    }
                }
            });
        }
        self.confirm = confirm;
        match action {
            Some(Action::Clean) => start_clean(&self.shared, &ctx),
            Some(Action::Rescan) => start_scan(&self.shared, &ctx, Some(String::new())),
            None => {}
        }
    }
}

fn main() -> eframe::Result {
    // Same PNG the .app bundle uses, so the Dock/window icon matches the Finder icon.
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../packaging/icon.png"))
        .expect("valid icon png");
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([560.0, 520.0])
            .with_min_inner_size([460.0, 380.0])
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "Mac Cleaner",
        opts,
        Box::new(|cc| {
            let shared = Arc::new(Mutex::new(Shared { state: State::Scanning, rows: vec![], review: vec![], message: String::new() }));
            start_scan(&shared, &cc.egui_ctx, None);
            Ok(Box::new(App { shared, confirm: false }))
        }),
    )
}
