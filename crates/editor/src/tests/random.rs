//! A crash would lose the user's work, so whatever comes in must be survived.
use super::*;
use egui::ImeEvent;

/// Repeatable, so that a failure can be looked into.
struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        // The generator known as xorshift.
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % end as u64) as usize
    }

    fn pick<T: Clone>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())].clone()
    }
}

/// Letters that belong together, change their length or break lines.
const PARTS: [&str; 16] = [
    "a",
    " ",
    "{",
    "}",
    "(",
    "\"",
    "'",
    "\n",
    "\r\n",
    "\r",
    "\t",
    "e\u{301}",
    "\u{301}",
    "👩‍🚀",
    "İ",
    "/* 漢",
];

const KEYS: [Key; 18] = [
    Key::ArrowLeft,
    Key::ArrowRight,
    Key::ArrowUp,
    Key::ArrowDown,
    Key::Home,
    Key::End,
    Key::PageUp,
    Key::PageDown,
    Key::Backspace,
    Key::Delete,
    Key::Enter,
    Key::Tab,
    Key::Escape,
    Key::Z,
    Key::A,
    Key::D,
    Key::L,
    Key::I,
];

fn event(random: &mut Random) -> Vec<Event> {
    let keys = [
        Modifiers::NONE,
        Modifiers::SHIFT,
        Modifiers::ALT,
        Modifiers::COMMAND | Modifiers::MAC_CMD,
        Modifiers::COMMAND | Modifiers::CTRL,
        Modifiers::ALT | Modifiers::SHIFT,
        Modifiers::ALT | Modifiers::COMMAND | Modifiers::MAC_CMD,
        Modifiers::SHIFT | Modifiers::COMMAND | Modifiers::MAC_CMD,
    ];
    let modifiers = random.pick(&keys);
    let point = egui::pos2(random.below(520) as f32, random.below(270) as f32);
    let text = random.pick(&PARTS).to_owned() + random.pick(&PARTS);
    match random.below(14) {
        0..=3 => vec![pressed(random.pick(&KEYS), modifiers)],
        4 | 5 => vec![Event::Text(random.pick(&PARTS).into())],
        6 => vec![Event::Paste(text)],
        7 => vec![random.pick(&[Event::Copy, Event::Cut])],
        8 => click(point, modifiers),
        9 => vec![Event::PointerMoved(point), button(point, true, modifiers)],
        10 => vec![Event::PointerMoved(point)],
        11 => vec![button(point, false, modifiers)],
        12 => vec![Event::Ime(ImeEvent::Preedit {
            text,
            active_range_chars: None,
        })],
        _ => vec![Event::Ime(random.pick(&[
            ImeEvent::Commit(text),
            ImeEvent::DeleteSurrounding {
                before_chars: 1,
                after_chars: 2,
            },
        ]))],
    }
}

fn survives(seed: u64) {
    let mut random = Random(seed);
    let parts: Vec<_> = (0..200).map(|_| random.pick(&PARTS)).collect();
    let mut window = Window::new(&parts.concat());
    if random.below(2) == 0 {
        window.ctx.enable_accesskit();
    }
    window.editor.options.language = random.pick(&[Language::Rust, Language::Python]);
    for _ in 0..400 {
        if random.below(8) == 0 {
            window.focus(NAME);
        }
        if random.below(20) == 0 {
            let end = window.buffer.text().len() + 2;
            window.editor.reveal(random.below(end));
        }
        let mut events = event(&mut random);
        events.extend(event(&mut random));
        let geometry = window.frame(events).geometry;
        let text = window.buffer.text();
        for one in window.buffer.selections().all() {
            for byte in [one.anchor, one.head] {
                assert_eq!(crate::text::snap_back(text, byte), byte);
                geometry.caret(byte);
            }
        }
    }
}

#[test]
fn no_input_makes_it_crash() {
    std::thread::scope(|threads| {
        for seed in 1..=8 {
            threads.spawn(move || {
                for round in 0..5 {
                    survives(seed * 7919 + round);
                }
            });
        }
    });
}
