#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, RichText};
use std::{fs, path::{Path, PathBuf}, process::Command};

const YELLOW: Color32 = Color32::from_rgb(255, 204, 0);
const BLACK: Color32 = Color32::from_rgb(12, 12, 12);

// (папка игры в Steam, ID игры в Steam)
const STEAM_GAMES: [(&str, u32); 2] = [
    ("Grand Theft Auto V Enhanced", 3240220),
    ("Grand Theft Auto V", 271590),
];

struct Game {
    dir: PathBuf,
    steam_id: Option<u32>,
}

/// Ищет игру во всех библиотеках Steam.
fn find_steam_game() -> Option<Game> {
    let steam = PathBuf::from(std::env::var("ProgramFiles(x86)").ok()?).join("Steam");
    let mut libraries = vec![steam.clone()];
    if let Ok(vdf) = fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")) {
        for line in vdf.lines() {
            let parts: Vec<&str> = line.split('"').collect();
            if parts.len() > 3 && parts[1] == "path" {
                libraries.push(PathBuf::from(parts[3].replace("\\\\", "\\")));
            }
        }
    }
    for lib in libraries {
        for (name, id) in STEAM_GAMES {
            let dir = lib.join("steamapps/common").join(name);
            if dir.join("PlayGTAV.exe").exists() {
                return Some(Game { dir, steam_id: Some(id) });
            }
        }
    }
    None
}

/// Включает или выключает загрузчик модов (dinput8.dll).
fn set_mods(dir: &Path, enabled: bool) -> std::io::Result<()> {
    let on = dir.join("dinput8.dll");
    let off = dir.join("dinput8.dll.off");
    if enabled && !on.exists() && off.exists() {
        fs::rename(off, on)
    } else if !enabled && on.exists() {
        fs::rename(on, off)
    } else {
        Ok(())
    }
}

/// Запускает игру через официальный магазин.
fn launch(game: &Game) -> std::io::Result<()> {
    match game.steam_id {
        Some(id) => Command::new("cmd")
            .args(["/C", "start", "", &format!("steam://rungameid/{id}")])
            .spawn()?,
        None => Command::new(game.dir.join("PlayGTAV.exe"))
            .current_dir(&game.dir)
            .spawn()?,
    };
    Ok(())
}

struct App {
    game: Option<Game>,
    status: String,
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        let mut v = egui::Visuals::dark();
        v.panel_fill = BLACK;
        v.override_text_color = None;
        v.widgets.noninteractive.fg_stroke.color = YELLOW;
        v.widgets.inactive.fg_stroke.color = YELLOW;
        v.widgets.hovered.bg_stroke = egui::Stroke::new(2.0, YELLOW);
        cc.egui_ctx.set_visuals(v);

        let game = find_steam_game();
        let status = if game.is_some() {
            "Игра найдена".into()
        } else {
            "Игра не найдена, выберите папку".into()
        };
        Self { game, status }
    }

    fn play(&mut self, sandbox: bool) {
        let Some(game) = &self.game else { return };
        if sandbox
            && !game.dir.join("dinput8.dll").exists()
            && !game.dir.join("dinput8.dll.off").exists()
        {
            self.status = "Сначала установите моды".into();
            return;
        }
        self.status = match set_mods(&game.dir, sandbox).and_then(|_| launch(game)) {
            Ok(()) => "Запускаю...".into(),
            Err(e) => format!("Ошибка: {e}"),
        };
    }

    fn pick_folder(&mut self) {
        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
            if dir.join("PlayGTAV.exe").exists() {
                self.game = Some(Game { dir, steam_id: None });
                self.status = "Папка выбрана".into();
            } else {
                self.status = "В этой папке нет PlayGTAV.exe".into();
            }
        }
    }

    fn install_mods(&mut self) {
        let Some(game) = &self.game else { return };
        let Some(files) = rfd::FileDialog::new()
            .add_filter("Моды", &["asi", "dll"])
            .pick_files()
        else {
            return;
        };
        let result = files.iter().try_for_each(|f| {
            let name = f.file_name().unwrap_or_default();
            fs::copy(f, game.dir.join(name)).map(|_| ())
        });
        self.status = match result {
            Ok(()) => format!("Установлено файлов: {}", files.len()),
            Err(e) => format!("Ошибка: {e}"),
        };
    }
}

fn big_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).size(22.0).strong().color(BLACK))
        .fill(YELLOW)
        .min_size(egui::vec2(320.0, 56.0))
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(30.0);
                ui.label(RichText::new("YELLOW LAUNCHER").size(36.0).strong().color(YELLOW));
                ui.add_space(30.0);

                let ready = self.game.is_some();
                if ui.add_enabled(ready, big_button("STORY MODE")).clicked() {
                    self.play(false);
                }
                ui.add_space(12.0);
                if ui.add_enabled(ready, big_button("SANDBOX")).clicked() {
                    self.play(true);
                }
                ui.add_space(30.0);

                if ui.add_enabled(ready, egui::Button::new("Установить моды")).clicked() {
                    self.install_mods();
                }
                if ui.button("Выбрать папку с игрой").clicked() {
                    self.pick_folder();
                }
                ui.add_space(20.0);
                ui.label(RichText::new(&self.status).color(YELLOW));
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Yellow Launcher",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
