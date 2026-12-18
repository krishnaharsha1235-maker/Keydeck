#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager,
};

const HOTKEY_ID: u32 = 1;

struct KeyDeck {
    dark: bool,
    visible: bool,
    hotkey: HotKey,
    _hotkey_manager: GlobalHotKeyManager,
    enigo_error: Option<String>,
}

impl KeyDeck {
    fn new(cc: &eframe::CreationContext<'_>, manager: GlobalHotKeyManager, hotkey: HotKey) -> Self {
        let dark = cc.storage
            .and_then(|s| eframe::get_value::<bool>(s, eframe::APP_KEY))
            .unwrap_or(true);
        Self {
            dark,
            visible: true,
            hotkey,
            _hotkey_manager: manager,
            enigo_error: None,
        }
    }

    fn type_text(&mut self, text: &str) {
        match Enigo::new(&Settings::default()) {
            Ok(mut enigo) => {
                if let Err(e) = enigo.text(text) {
                    self.enigo_error = Some(format!("Could not type: {e}"));
                } else {
                    self.enigo_error = None;
                }
            }
            Err(e) => self.enigo_error = Some(format!("Keyboard access failed: {e}")),
        }
    }

    fn press_key(&mut self, key: Key) {
        match Enigo::new(&Settings::default()) {
            Ok(mut enigo) => {
                if let Err(e) = enigo.key(key, Direction::Click) {
                    self.enigo_error = Some(format!("Could not press key: {e}"));
                } else {
                    self.enigo_error = None;
                }
            }
            Err(e) => self.enigo_error = Some(format!("Keyboard access failed: {e}")),
        }
    }

    fn key_button(&mut self, ui: &mut egui::Ui, label: &str, width: f32, action: KeyAction) {
        let button = egui::Button::new(egui::RichText::new(label).size(15.0))
            .min_size(egui::vec2(width, 43.0))
            .corner_radius(7.0);
        if ui.add(button).clicked() {
            match action {
                KeyAction::Text(s) => self.type_text(s),
                KeyAction::Special(k) => self.press_key(k),
            }
        }
    }

    fn key_row(&mut self, ui: &mut egui::Ui, keys: &[(&str, f32, KeyAction)]) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            for (label, width, action) in keys {
                self.key_button(ui, label, *width, action.clone());
            }
        });
    }
}

#[derive(Clone)]
enum KeyAction {
    Text('?static str),
    Special(Key),
}

impl eframe::App for KeyDeck {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.id == self.hotkey.id() {
                self.visible = !self.visible;
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(self.visible));
                if self.visible {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
            }
        }

        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(self.visible));
        ctx.request_repaint_after(std::time::Duration::from_millis(120));

        if self.dark {
            ctx.set_visuals(egui::Visuals::dark());
        } else {
            ctx.set_visuals(egui::Visuals::light());
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new("KeyDeck").size(23.0).strong());
                    ui.label(egui::RichText::new("ON-SCREEN KEYBOARD").small().weak());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.selectable_label(!self.dark, "☀ Light").clicked() {
                            self.dark = false;
                        }
                        if ui.selectable_label(self.dark, "☾ Dark").clicked() {
                            self.dark = true;
                        }
                    });
                });
                ui.add_space(5.0);
                ui.label(egui::RichText::new("Click a key to type into the active application").small().weak());
                ui.add_space(12.0);

                self.key_row(ui, &[
                    ("Esc", 48.0, KeyAction::Special(Key::Escape)),
                    ("F1", 42.0, KeyAction::Special(Key::F1)),
                    ("F2", 42.0, KeyAction::Special(Key::F2)),
                    ("F3", 42.0, KeyAction::Special(Key::F3)),
                    ("F4", 42.0, KeyAction::Special(Key::F4)),
                    ("F5", 42.0, KeyAction::Special(Key::F5)),
                    ("F6", 42.0, KeyAction::Special(Key::F6)),
                    ("F7", 42.0, KeyAction::Special(Key::F7)),
                    ("F8", 42.0, KeyAction::Special(Key::F8)),
                    ("F9", 42.0, KeyAction::Special(Key::F9)),
                    ("F10", 42.0, KeyAction::Special(Key::F10)),
                    ("F11", 42.0, KeyAction::Special(Key::F11)),
                    ("F12", 42.0, KeyAction::Special(Key::F12)),
                ]);
                ui.add_space(5.0);
                self.key_row(ui, &[
                    ("`", 42.0, KeyAction::Text("`")), ("1", 42.0, KeyAction::Text("1")),
                    ("2", 42.0, KeyAction::Text("2")), ("3", 42.0, KeyAction::Text("3")),
                    ("4", 42.0, KeyAction::Text("4")), ("5", 42.0, KeyAction::Text("5")),
                    ("6", 42.0, KeyAction::Text("6")), ("7", 42.0, KeyAction::Text("7")),
                    ("8", 42.0, KeyAction::Text("8")), ("9", 42.0, KeyAction::Text("9")),
                    ("0", 42.0, KeyAction::Text("0")), ("-", 42.0, KeyAction::Text("-")),
                    ("=", 42.0, KeyAction::Text("=")),
                    ("⌫", 65.0, KeyAction::Special(Key::Backspace)),
                ]);
                self.key_row(ui, &[
                    ("Tab", 65.0, KeyAction::Special(Key::Tab)),
                    ("Q", 42.0, KeyAction::Text("q")), ("W", 42.0, KeyAction::Text("w")),
                    ("E", 42.0, KeyAction::Text("e")), ("R", 42.0, KeyAction::Text("r")),
                    ("T", 42.0, KeyAction::Text("t")), ("Y", 42.0, KeyAction::Text("y")),
                    ("U", 42.0, KeyAction::Text("u")), ("I", 42.0, KeyAction::Text("i")),
                    ("O", 42.0, KeyAction::Text("o")), ("P", 42.0, KeyAction::Text("p")),
                    ("[", 42.0, KeyAction::Text("[")), ("]", 42.0, KeyAction::Text("]")),
                    ("\\", 52.0, KeyAction::Text("\\")),
                ]);
                self.key_row(ui, &[
                    ("Caps", 76.0, KeyAction::Special(Key::CapsLock)),
                    ("A", 42.0, KeyAction::Text("a")), ("S", 42.0, KeyAction::Text("s")),
                    ("D", 42.0, KeyAction::Text("d")), ("F", 42.0, KeyAction::Text("f")),
                    ("G", 42.0, KeyAction::Text("g")), ("H", 42.0, KeyAction::Text("h")),
                    ("J", 42.0, KeyAction::Text("j")), ("K", 42.0, KeyAction::Text("k")),
                    ("L", 42.0, KeyAction::Text("l")), (";", 42.0, KeyAction::Text(";")),
                    ("'", 42.0, KeyAction::Text("'")),
                    ("Enter", 85.0, KeyAction::Special(Key::Return)),
                ]);
                self.key_row(ui, &[
                    ("Shift", 95.0, KeyAction::Special(Key::Shift)),
                    ("Z", 42.0, KeyAction::Text("z")), ("X", 42.0, KeyAction::Text("x")),
                    ( C", 42.0, KeyAction::Text("c")), ("V", 42.0, KeyAction::Text("v")),
                    ("B", 42.0, KeyAction::Text("b")), ("N", 42.0, KeyAction::Text("n")),
                    ("M", 42.0, KeyAction::Text("m")), (",", 42.0, KeyAction:",")),
                    (".", 42.0, KeyAction::Text(".")), ("/", 42.0, KeyAction::Text("/")),
                    ("Shift", 95.0, KeyAction::Special(Key::Shift)),
                ]);
                self.key_row(ui, &[
                    ("Ctrl", 62.0, KeyAction::Special(Key::Control)),
                    ("Win", 55.0, KeyAction::Special(Key::Meta)),
                    ("Alt", 55.0, KeyAction::Special(Key::Alt)),
                    ("Space", 300.0, KeyAction::Special(Key::Space)),
                    ("Alt", 55.0, KeyAction::Special(Key::Alt)),
                    ("←", 42.0, KeyAction::Special(Key::LeftArrow)),
                    ("↓", 42.0, KeyAction::Special(Key::DownArrow)),
                    ("↑", 42.0, KeyAction::Special(Key::UpArrow)),
                    ("→", 42.0, KeyAction::Special(Key::RightArrow)),
                ]);
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Shortcut").strong());
                    ui.label("Ctrl + Alt + K");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Hide keyboard").clicked() {
                            self.visible = false;
                        }
                        if ui.button("Close").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                });
                if let Some(err) = &self.enigo_error {
                    ui.colored_label(egui::Color32::LIGHT_RED, err);
                }
            });
        });
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.dark);
    }
}

fn main() -> eframe::Result<()> {
    let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyK);
    let manager = GlobalHotKeyManager::new().expect("Could not initialize global shortcut manager");
    manager.register(hotkey).expect("Ctrl+Alt+K is already registered by another app");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("KeyDeck — On-screen Keyboard")
            .with_inner_size([760.0, 390.0])
            .with_min_inner_size([650.0, 340.0])
            .with_always_on_top()
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "KeyDeck",
        options,
        Box::new(move |cc| Ok(Box::new(KeyDeck::new(cc, manager, hotkey)))),
    )
}
