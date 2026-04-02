use eframe::egui;
use std::fs::File;
use std::io::BufReader;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1024.0, 768.0])
            .with_min_inner_size([640.0, 480.0]),
        ..Default::default()
    };
    
    eframe::run_native(
        "CSV Graph Tool",
        options,
        Box::new(|_cc| Ok(Box::new(MyApp::new()) )),
    )
}

struct DataPoint {
    x: f64,
    y: f64,
}

struct MyApp {
    data_points: Vec<DataPoint>,
    csv_path: Option<String>,
    error_message: Option<String>,
}

impl MyApp {
    fn new() -> Self {
        Self {
            data_points: Vec::new(),
            csv_path: None,
            error_message: None,
        }
    }
    
    fn load_csv(&mut self, path: &str) {
        self.error_message = None;
        
        match File::open(path) {
            Ok(file) => {
                let reader = BufReader::new(file);
                let mut csv_reader = csv::Reader::from_reader(reader);
                
                self.data_points.clear();
                
                for result in csv_reader.records() {
                    match result {
                        Ok(record) => {
                            if record.len() >= 2 {
                                let x: f64 = record.get(0).and_then(|s| s.parse().ok()).unwrap_or(0.0);
                                let y: f64 = record.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.0);
                                self.data_points.push(DataPoint { x, y });
                            }
                        }
                        Err(e) => {
                            self.error_message = Some(format!("CSV 読み込みエラー：{}", e));
                            break;
                        }
                    }
                }
                
                self.csv_path = Some(path.to_string());
            }
            Err(e) => {
                self.error_message = Some(format!("ファイル開けませんでした：{}", e));
            }
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("CSV Graph Tool");
            
            ui.separator();
            
            // ボタンで CSV ファイルを選択
            if ui.button("CSV ファイルを選択").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("CSV", &["csv"])
                    .pick_file()
                {
                    self.load_csv(path.to_string_lossy().as_ref());
                }
            }
            
            if let Some(ref path) = self.csv_path {
                ui.label(format!("ファイル：{}", path));
            }
            
            if let Some(ref error) = self.error_message {
                ui.colored_label(egui::Color32::RED, error);
            }
            
            ui.separator();
            
            // グラフ表示
            ui.label("グラフ表示（X 軸: 1 列目，Y 軸: 2 列目）");
            
            let mut points: Vec<[f64; 2]> = Vec::new();
            for point in &self.data_points {
                points.push([point.x, point.y]);
            }
            
            egui_plot::Plot::new("csv_plot")
                .view_aspect(16.0 / 9.0)
                .show(ui, |plot_ui| {
                    plot_ui.points(egui_plot::Points::new(points));
                });
            
            ui.label(format!("データポイント数：{}", self.data_points.len()));
        });
    }
}
