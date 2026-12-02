// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The pedal's window (`PedalWindow` in `ui/wah.slint`), opened by the tool
//! Wah-Wah Pedal… in the Plugins menu: Heel and Sweep for every track, and
//! Cry Baby, which sets both back. OK keeps them in the plugin's settings,
//! Cancel forgets them (mateusrdp/oxiguitar#353: a plugin setting, not a
//! track's). A song that is playing keeps the pedal it started with.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use oxiguitar_plugin::{Error, Host, Tool, Value};

use crate::settings::{self, HEEL, Pedal, RANGE};

/// The window's id in the manifest.
pub const WINDOW: &str = "pedal";

/// A frequency as shown: "450 Hz", "2.2 kHz".
fn hertz(f: f64) -> String {
    if f >= 1000.0 {
        format!("{:.1} kHz", f / 1000.0)
    } else {
        format!("{f:.0} Hz")
    }
}

/// The pedal every track plays, and the one the open window edits.
#[derive(Debug, Default)]
pub struct Pedals {
    state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
    /// As the settings have it.
    kept: Pedal,
    /// The window's, while it is open.
    draft: Option<Pedal>,
}

impl Pedals {
    /// The pedals, starting from the plugin's settings.
    pub fn new(host: &Host) -> Pedals {
        let kept = Pedal::from_map(&host.settings().unwrap_or_default());
        Pedals {
            state: Mutex::new(State { kept, draft: None }),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The pedal the tracks play.
    pub fn kept(&self) -> Pedal {
        self.state().kept
    }

    /// Keeps `p` in the plugin's settings as the pedal every track plays.
    pub fn keep(&self, host: &Host, p: Pedal) -> Result<(), Error> {
        if p == self.kept() {
            return Ok(());
        }
        let mut map = host.settings().unwrap_or_default();
        p.write(&mut map);
        host.set_settings(&map)?;
        self.state().kept = p;
        Ok(())
    }
}

/// What the window shows for `p`.
pub fn properties(p: Pedal) -> Vec<(String, Value)> {
    let d = Pedal::default();
    let number = |n: f32| Value::Number(f64::from(n));
    vec![
        ("heel".into(), number(p.heel)),
        ("heel-minimum".into(), number(HEEL.0)),
        ("heel-maximum".into(), number(HEEL.1)),
        ("heel-text".into(), Value::String(hertz(f64::from(p.heel)))),
        ("sweep".into(), number(p.range)),
        ("sweep-minimum".into(), number(RANGE.0)),
        ("sweep-maximum".into(), number(RANGE.1)),
        (
            "sweep-text".into(),
            Value::String(format!("{:.1} oct, {}", p.range, hertz(p.toe()))),
        ),
        ("can-reset".into(), Value::Bool(p != d)),
    ]
}

/// What a callback makes of `p`; `None` for one it doesn't know or
/// without its value.
pub fn change(p: Pedal, callback: &str, args: &[Value]) -> Option<Pedal> {
    let number = || match args.first() {
        Some(Value::Number(n)) if n.is_finite() => Some(*n),
        _ => None,
    };
    let mut p = p;
    match callback {
        "heel-slid" => p.heel = settings::heel(number()?),
        "sweep-slid" => p.range = settings::range(number()?),
        "cry-baby" => p = Pedal::default(),
        _ => return None,
    }
    Some(p)
}

/// The tool that opens the window.
#[derive(Debug)]
pub struct PedalTool {
    /// The host.
    pub host: Host,
    /// The pedals it edits.
    pub pedals: Arc<Pedals>,
}

impl Tool for PedalTool {
    /// From its menu, the window; run as told, the heel and sweep given
    /// (`crate::automation::pedal`).
    fn run(&self, options: Option<&oxiguitar_plugin::serde_json::Value>) -> Result<String, Error> {
        if let Some(options) = options {
            return crate::automation::pedal(&self.host, &self.pedals, options);
        }
        let kept = {
            let mut s = self.pedals.state();
            s.draft = Some(s.kept);
            s.kept
        };
        self.host.set_view(WINDOW, properties(kept))?;
        self.host.show_view(WINDOW)?;
        Ok(String::new())
    }
}

impl PedalTool {
    /// A callback of the window but OK and Cancel.
    pub fn on(&self, callback: &str, args: &[Value]) -> Result<(), Error> {
        let now = {
            let mut s = self.pedals.state();
            let Some(draft) = s.draft else {
                return Ok(());
            };
            match change(draft, callback, args) {
                Some(now) if now != draft => s.draft = Some(now),
                _ => return Ok(()),
            }
            s.draft
        };
        match now {
            Some(p) => self.host.set_view(WINDOW, properties(p)),
            None => Ok(()),
        }
    }

    /// OK (`ok`) keeps the window's pedal; Cancel, or the window closed,
    /// forgets it.
    pub fn finish(&self, ok: bool) -> Result<(), Error> {
        let Some(draft) = self.pedals.state().draft.take() else {
            return Ok(());
        };
        if !ok {
            return Ok(());
        }
        self.pedals.keep(&self.host, draft)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get<'a>(p: &'a [(String, Value)], name: &str) -> &'a Value {
        &p.iter().find(|(n, _)| n == name).unwrap().1
    }

    #[test]
    fn it_shows_a_cry_baby_with_nothing_to_set_back() {
        let p = properties(Pedal::default());
        assert_eq!(get(&p, "heel-text"), &Value::String("450 Hz".into()));
        assert_eq!(
            get(&p, "sweep-text"),
            &Value::String("2.3 oct, 2.2 kHz".into())
        );
        assert_eq!(get(&p, "can-reset"), &Value::Bool(false));
    }

    #[test]
    fn its_sliders_set_the_pedal_and_cry_baby_sets_it_back() {
        let d = Pedal::default();
        let p = change(d, "heel-slid", &[Value::Number(613.0)]).unwrap();
        let p = change(p, "sweep-slid", &[Value::Number(9.0)]).unwrap();
        assert_eq!((p.heel, p.range), (610.0, 3.5));
        let shown = properties(p);
        assert_eq!(
            get(&shown, "sweep-text"),
            &Value::String("3.5 oct, 6.9 kHz".into())
        );
        assert_eq!(get(&shown, "can-reset"), &Value::Bool(true));
        assert_eq!(change(p, "cry-baby", &[]), Some(d));
        // A callback it doesn't know, or one without its value.
        assert_eq!(change(p, "other", &[]), None);
        assert_eq!(change(p, "heel-slid", &[Value::Number(f64::NAN)]), None);
    }

    #[test]
    fn cancel_forgets_the_window_s_pedal() {
        let host = Host::detached();
        let tool = PedalTool {
            pedals: Arc::new(Pedals::new(&host)),
            host,
        };
        tool.pedals.state().draft = Some(Pedal::default());
        tool.on("heel-slid", &[Value::Number(300.0)]).unwrap();
        assert_eq!(tool.pedals.state().draft.map(|p| p.heel), Some(300.0));
        tool.finish(false).unwrap();
        assert!(tool.pedals.state().draft.is_none());
        assert_eq!(tool.pedals.kept(), Pedal::default());
    }
}
