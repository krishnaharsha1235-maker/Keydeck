#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use eframe::egui;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use global_hotkey::{hotkey::{Code, HotKey, Modifiers}, GlobalHotKeyEvent, GlobalHotKeyManager};

struct KeyDeck {
    dark: bool,
    visible: bool,
    hotkey: HotKey,
    _manager: GlobalHotKeyManager,
    error: Option<String>,
}
impl KeyDeck {
    fn type_text(&mut self, text: &str) {
        match Enigo::new(&Settings::default()) {
            Ok(mut e) => match e.text(text) {
                Ok(()) => self.error = None,
                Err(err) => self.error = Some(format!("Could not type: {err}")),
            },
            Err(err) => self.error = Some(format!("Keyboard access failed: {err}")),
        }
    }
    fn press(&mut self, key: Key) {
        match Enigo::new(&Settings::default()) {
            Ok(mut e) => match e.key(key, Direction::Click) {
                Ok(()) => self.error = None,
                Err(err) => self.error = Some(format!("Could not press key: {err}")),
            },
            Err(err) => self.error = Some(format!("Keyboard access failed: {err}")),
        }
    }
    fn row(&mut self, ui: &mut egui::Ui, keys: &[(&str, &str)]) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (label, value) in keys {
                if ui.add_sized([42.0, 42.0], egui::Button::new(*label)).clicked() {
                    self.type_text(value);
                }
            }
        });
    }
}
impl eframe::App for KeyDeck {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.id == self.hotkey.id() {
                self.visible = !self.visible;
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(self.visible));
                if self.visible { ctx.send_viewport_cmd(egui::ViewportCommand::Focus); }
            }
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(self.visible));
        ctx.request_repaint_after(std::time::Duration::from_millis(120));
        ctx.set_visuals(if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("KeyDeck");
                ui.label("ON-SCREEN KEYBOARD");
                if ui.button(if self.dark { "Light" } else { "Dark" }).clicked() { self.dark = !self.dark; }
            });
            ui.label("Click a key to type into the active application.");
            ui.add_space(8.0);
            self.row(ui, &[("Esc",""),("1","1"),("2","2"),("3","3"),("4","4"),("5","5"),("6","6"),("7","7"),("8","8"),("9","9"),("0","0"),("-","-"),("=","=")]);
            self.row(ui, &[("Q","q"),("W","w"),("E","e"),("R","r"),("T","t"),("Y","y"),("U","u"),("I","i"),("O","o"),("P","p"),("[","["),("]","]")]);
            self.row(ui, &[("A","a"),("S","s"),("D","d"),("F","f"),("G","g"),("H","h"),("J","j"),("K","k"),("L","l"),(";",";"),("'","'")]);
            self.row(ui, &[("Z","z"),("X","x"),("C","c"),("V","v"),("B","b"),("N","n"),("M","m"),(",",","),(".","."),("/","/")]);
            ui.horizontal(|ui| {
                for (label,key) in [("Tab",Key::Tab),("Backspace",Key::Backspace),("Enter",Key::Return),("Space",Key::Space),("←",Key::LeftArrow),("↑",Key::UpArrow),("↓",Key::DownArrow),("→",Key::RightArrow)] {
                    if ui.button(label).clicked() { self.press(key); }
                }
            });
            ui.horizontal(|ui| {
                for (label,key) in [("Ctrl",Key::Control),("Shift",Key::Shift),("Alt",Key::Alt),("Caps",Key::CapsLock),("F1",Key::F1),("F2",Key::F2),("F3",Key::F3),("F4",Key::F4),("F5",Key::F5),("F6",Key::F6),("F7",Key::F7),("F8",Key::F8),("F9",Key::F9),("F10",Key::F10),("F11",Key::F11),("F12",Key::F12)] {
                    if ui.button(label).clicked() { self.press(key); }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Shortcut: Ctrl + Alt + K");
                if ui.button("Hide keyboard").clicked() { self.visible = false; }
                if ui.button("Close").clicked() { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
            });
            if let Some(err) = &self.error { ui.colored_label(egui::Color32::LIGHT_RED, err); }
        });
    }
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.dark);
    }
}
fn main() -> eframe::Result<()> {
    let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyK);
    let manager = GlobalHotKeyManager::new().expect("Could not initialize global shortcut manager");
    manager.register(hotkey).expect("Ctrl+Alt+K is already registered");
    let dark = true;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("KeyDeck — On-screen Keyboard")
            .with_inner_size([760.0, 390.0]).with_min_inner_size([650.0, 340.0])
            .with_always_on_top().with_resizable(true),
        ..Default::default()
    };
    eframe::run_native("KeyDeck", options, Box::new(move |cc| {
        let saved = cc.storage.and_then(|s| eframe::get_value::<bool>(s, eframe::APP_KEY)).unwrap_or(dark);
        Ok(Box::new(KeyDeck { dark: saved, visible: true, hotkey, _manager: manager, error: None }))
    }))
}
