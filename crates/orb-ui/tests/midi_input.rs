//! The standalone app's MIDI input (task-373), headless, with a fake port backend: the
//! messages of the chosen input go through the Standard Mapping to the player and show on the
//! panel; the device and channel choice is saved at once; a named input that disappears
//! switches to Any with a warning on the status line; an input that cannot be opened warns; the
//! MIDI LED lights for 300 ms.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use eframe::egui::{self, Pos2, RawInput, Rect, Vec2};
use orb_engine::tables::Tables;
use orb_player::midi_in::{Backend, Connection, Device, Feed, Port};
use orb_player::{Audio, CALL_FRAMES};
use orb_ui::app::App;
use orb_ui::keys::KeyMode;
use orb_ui::layout::{PANEL_H, PANEL_W};
use orb_ui::link::Link;
use orb_ui::model::Panel;
use orb_ui::settings::{MidiChoice, Settings};

fn tables() -> Arc<Tables> {
    static T: OnceLock<Arc<Tables>> = OnceLock::new();
    T.get_or_init(|| Arc::new(Tables::new())).clone()
}

/// A platform of fake inputs: the test lists them and plays on the open ones.
#[derive(Clone, Default)]
struct Fake(Arc<Mutex<State>>);

#[derive(Default)]
struct State {
    ports: Vec<String>,
    refuse: BTreeSet<String>,
    open: Vec<(String, Arc<Mutex<Option<Feed>>>)>,
}

struct Conn(Arc<Mutex<Option<Feed>>>);

impl Drop for Conn {
    fn drop(&mut self) {
        *self.0.lock().unwrap() = None;
    }
}

impl Backend for Fake {
    fn ports(&mut self) -> Result<Vec<Port>, String> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .ports
            .iter()
            .map(|n| Port {
                id: n.clone(),
                name: n.clone(),
            })
            .collect())
    }

    fn connect(&mut self, port: &Port, feed: Feed) -> Result<Connection, String> {
        let mut s = self.0.lock().unwrap();
        if s.refuse.contains(&port.name) {
            return Err("the device is busy".into());
        }
        let slot = Arc::new(Mutex::new(Some(feed)));
        s.open.push((port.name.clone(), slot.clone()));
        Ok(Box::new(Conn(slot)))
    }
}

impl Fake {
    fn set_ports(&self, names: &[&str]) {
        self.0.lock().unwrap().ports = names.iter().map(|n| n.to_string()).collect();
    }

    /// Plays `bytes` on the input `name`, one message each driver callback as midir delivers
    /// them; false when it is not open.
    fn play(&self, name: &str, messages: &[&[u8]]) -> bool {
        let s = self.0.lock().unwrap();
        let mut sent = false;
        for (n, slot) in &s.open {
            if n == name
                && let Some(f) = slot.lock().unwrap().as_mut()
            {
                for m in messages {
                    f.message(m);
                }
                sent = true;
            }
        }
        sent
    }
}

struct Harness {
    ctx: egui::Context,
    app: App,
    audio: Audio,
    time: f64,
    fake: Fake,
    _dir: tempfile::TempDir,
}

impl Harness {
    /// The app with the inputs `ports` and the settings file `settings` (TOML) saved before.
    fn new(ports: &[&str], settings: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("OpenRB-338.toml");
        std::fs::write(&file, settings).unwrap();
        let (link, audio) = Link::new(tables(), Some(rbm::standard::builtin_samples()));
        let mut app = App::with_link(Panel::new(), link, None);
        app.settings = Settings::load_from(&file);
        let fake = Fake::default();
        fake.set_ports(ports);
        app.start_midi(Box::new(fake.clone()), None);
        let mut h = Harness {
            ctx: egui::Context::default(),
            app,
            audio,
            time: 0.0,
            fake,
            _dir: dir,
        };
        h.calls(2);
        h
    }

    fn frame(&mut self) {
        self.time += 0.016;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(PANEL_W, PANEL_H))),
            time: Some(self.time),
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        out.textures_delta.clear();
    }

    /// `n` engine calls, then a frame.
    fn calls(&mut self, n: usize) {
        let mut out = vec![0i16; 2 * CALL_FRAMES];
        for _ in 0..n {
            self.audio.render_i16(&mut out);
        }
        self.frame();
    }

    /// Plays `messages` on `port`, then a frame that takes them, two engine calls and the frames
    /// that show the result.
    fn play(&mut self, port: &str, messages: &[&[u8]]) {
        assert!(self.fake.play(port, messages), "{port} is open");
        self.frame();
        self.calls(2);
        self.calls(1);
    }

    fn saved(&self) -> MidiChoice {
        Settings::load_from(self.app.settings.file.as_ref().unwrap()).midi
    }
}

#[test]
fn a_port_drives_the_standard_mapping_on_the_chosen_channel() {
    let mut h = Harness::new(&["Keys", "Pads"], "");
    // the default: Any, channel 1
    assert_eq!(h.app.settings.midi, MidiChoice::default());
    assert!(!h.app.doc.modified);
    // a 303 knob and a mixer fader from one input, the delay's on switch from the other
    h.play("Keys", &[&[0xB0, 25, 100], &[0xB0, 14, 90]]);
    assert_eq!(h.app.panel.value("tb303_1.cutoff"), Some(100));
    assert_eq!(h.app.panel.value("mixer2.level"), Some(90));
    assert!(
        h.app.doc.modified,
        "a MIDI change edits the song as a mouse change"
    );
    let on = h.app.panel.value("delay.on").unwrap();
    h.play("Pads", &[&[0x90, 75, 100]]);
    assert_eq!(h.app.panel.value("delay.on"), Some(1 - on));
    // another channel is ignored
    h.play("Keys", &[&[0xB1, 25, 10]]);
    assert_eq!(h.app.panel.value("tb303_1.cutoff"), Some(100));
    // channel 2 chosen: saved at once, and its messages map
    h.app.midi_choose(MidiChoice {
        device: Device::Any,
        channel: 2,
    });
    assert_eq!(h.saved().channel, 2);
    h.play("Keys", &[&[0xB1, 25, 10]]);
    assert_eq!(h.app.panel.value("tb303_1.cutoff"), Some(10));
    h.play("Keys", &[&[0xB0, 25, 50]]);
    assert_eq!(h.app.panel.value("tb303_1.cutoff"), Some(10));
}

#[test]
fn notes_follow_the_keyboard_mode_and_the_banks() {
    let mut h = Harness::new(&["Keys"], "");
    h.app.key_mode = KeyMode::Patterns;
    // the 808: bank C (note 41), pattern 4 (note 46) = 19
    h.play("Keys", &[&[0x90, 41, 100], &[0x90, 46, 100]]);
    assert_eq!(h.app.panel.rows[2].pattern, 19);
    assert_eq!(h.app.panel.rows[2].bank, 2);
    // a bank shown by the panel is the bank the next pattern note takes (bank B, pattern 1)
    h.app.panel.rows[2].bank = 1;
    h.play("Keys", &[&[0x90, 43, 100]]);
    assert_eq!(h.app.panel.rows[2].pattern, 8);
    // Program Synth: the pattern notes select nothing (step programming is task-189's)
    h.app.key_mode = KeyMode::Synth;
    h.play("Keys", &[&[0x90, 44, 100]]);
    assert_eq!(h.app.panel.rows[2].pattern, 8);
    // note 96 sets Select Patterns, 95 Program Synth, as the Options menu
    // (docs/standard_midi_mapping.md section 6)
    h.play("Keys", &[&[0x90, 96, 100]]);
    assert_eq!(h.app.key_mode, KeyMode::Patterns);
    h.play("Keys", &[&[0x90, 95, 100]]);
    assert_eq!(h.app.key_mode, KeyMode::Synth);
    h.play("Keys", &[&[0x90, 96, 100]]);
    // the focus (note 67: the 808) is the panel's
    h.play("Keys", &[&[0x90, 67, 100]]);
    assert_eq!(h.app.panel.focus, 2);
    // the transport: Play (note 69) starts the song, Stop (70) stops it
    h.play("Keys", &[&[0x90, 69, 100]]);
    assert!(h.app.panel.transport.playing);
    h.play("Keys", &[&[0x90, 70, 100]]);
    assert!(!h.app.panel.transport.playing);
}

#[test]
fn the_device_choice_is_saved_and_restored() {
    let mut h = Harness::new(&["Keys", "Pads"], "");
    h.app.midi_choose(MidiChoice {
        device: Device::Named("Pads".into()),
        channel: 1,
    });
    assert_eq!(h.saved().device, Device::Named("Pads".into()));
    assert!(!h.fake.play("Keys", &[&[0xB0, 25, 1]]), "Keys is closed");
    h.play("Pads", &[&[0xB0, 25, 77]]);
    assert_eq!(h.app.panel.value("tb303_1.cutoff"), Some(77));
    // None: every input closed
    h.app.midi_choose(MidiChoice {
        device: Device::Off,
        channel: 1,
    });
    assert_eq!(h.saved().device, Device::Off);
    assert!(!h.fake.play("Pads", &[&[0xB0, 25, 1]]));
    // restored at the start
    let saved = std::fs::read_to_string(h.app.settings.file.as_ref().unwrap()).unwrap();
    let again = Harness::new(&["Keys", "Pads"], &saved);
    assert_eq!(again.app.settings.midi.device, Device::Off);
    assert!(!again.fake.play("Keys", &[&[0xB0, 25, 1]]));
    let named = "midi_input = \"device\"\nmidi_input_device = \"Keys\"\nmidi_channel = 3\n";
    let mut again = Harness::new(&["Keys", "Pads"], named);
    assert!(!again.fake.play("Pads", &[&[0xB2, 25, 1]]));
    again.play("Keys", &[&[0xB2, 25, 33]]);
    assert_eq!(again.app.panel.value("tb303_1.cutoff"), Some(33));
}

#[test]
fn a_gone_device_switches_to_any_with_a_warning() {
    let named = "midi_input = \"device\"\nmidi_input_device = \"Keys\"\n";
    let mut h = Harness::new(&["Keys", "Pads"], named);
    assert!(h.app.status.is_none());
    h.fake.set_ports(&["Pads"]);
    h.app.midi_rescan();
    h.frame();
    assert_eq!(h.app.settings.midi.device, Device::Any);
    assert_eq!(h.saved().device, Device::Any);
    assert_eq!(
        h.app.status.as_deref(),
        Some("MIDI input: Keys is not available; listening to any input")
    );
    assert!(h.app.errors.is_empty(), "no box");
    h.play("Pads", &[&[0xB0, 25, 5]]);
    assert_eq!(h.app.panel.value("tb303_1.cutoff"), Some(5));
    // missing at the start: the same
    let h = Harness::new(&["Pads"], named);
    assert_eq!(h.app.settings.midi.device, Device::Any);
    assert!(
        h.app
            .status
            .as_deref()
            .unwrap()
            .contains("Keys is not available")
    );
}

#[test]
fn an_input_that_cannot_be_opened_warns() {
    let fake_refuses = |h: &mut Harness| {
        h.fake.0.lock().unwrap().refuse.insert("Keys".into());
    };
    let mut h = Harness::new(&["Pads"], "");
    fake_refuses(&mut h);
    h.fake.set_ports(&["Pads", "Keys"]);
    h.app.midi_rescan();
    h.frame();
    assert_eq!(
        h.app.status.as_deref(),
        Some("MIDI input: Keys cannot be opened: the device is busy")
    );
    assert!(h.app.errors.is_empty(), "no box");
    h.play("Pads", &[&[0xB0, 25, 6]]);
    assert_eq!(h.app.panel.value("tb303_1.cutoff"), Some(6));
}

#[test]
fn the_midi_led_lights_for_300_ms_after_any_message() {
    let mut h = Harness::new(&["Keys"], "");
    let lit = |h: &Harness| h.app.panel.led_lit("transport.midi_led", h.time);
    assert!(!lit(&h));
    // a message on another channel, which maps to nothing, lights it too (the original stamps
    // every message before its tests, `sub_408FD4`)
    h.fake.play("Keys", &[&[0x95, 1, 1]]);
    h.frame();
    assert!(lit(&h));
    assert!(h.app.panel.midi_until <= h.time + 0.3);
    assert!(
        h.app.panel.next_change(h.time).is_some(),
        "a repaint turns it off"
    );
    std::thread::sleep(Duration::from_millis(320));
    h.frame();
    assert!(!lit(&h));
    // the classic skin draws 12041's green frame (1) for it, the dark one (0) otherwise
    let skin = orb_ui::skin::classic::ClassicSkin::builtin();
    let mut p = Panel::new();
    let dark = skin.compose_panel(&p, 0.0);
    p.midi_until = 1.0;
    let lit_img = skin.compose_panel(&p, 0.0);
    let at = |img: &egui::ColorImage| {
        let s = skin.scale();
        img.pixels[(2 + 5) * s * img.size[0] + (90 + 5) * s]
    };
    assert_ne!(at(&dark), at(&lit_img));
    assert!(
        at(&lit_img).g() > at(&lit_img).r(),
        "green: {:?}",
        at(&lit_img)
    );
}
