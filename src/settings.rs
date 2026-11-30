// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The pedal, one for every track (mateusrdp/oxiguitar#353: Heel and Sweep
//! are shared by all tracks), kept in the plugin's settings under
//! `oxiguitar.wah`:
//!
//! ```json
//! {"heel": 450, "range": 2.3}
//! ```
//!
//! `heel` the resonance with the heel down in Hz, `range` how many octaves
//! the toe takes it up. Missing or unreadable, they are a Cry Baby's. Every
//! track plays its marks while the plugin is on; what each mark does (its
//! curve and its Q) is the score's, not a setting. The per-track `on`,
//! `heel` and `range` that 0.5 kept beside a score are no longer read.

use oxiguitar_plugin::serde_json::{Map, Value, json};

use crate::wah::Voice;

/// The lowest and highest heel frequency, in Hz.
pub const HEEL: (f32, f32) = (200.0, 800.0);

/// The shortest and longest sweep, in octaves.
pub const RANGE: (f32, f32) = (1.0, 3.5);

/// The pedal's make.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pedal {
    /// The resonance with the heel down, in Hz, on the ten.
    pub heel: f32,
    /// The sweep in octaves, on the tenth.
    pub range: f32,
}

impl Default for Pedal {
    fn default() -> Pedal {
        Pedal {
            heel: Voice::CRY_BABY.heel as f32,
            range: Voice::CRY_BABY.range as f32,
        }
    }
}

/// A heel frequency as kept: on the ten, within [`HEEL`].
pub fn heel(value: f64) -> f32 {
    if !value.is_finite() {
        return Pedal::default().heel;
    }
    (((value / 10.0).round() * 10.0) as f32).clamp(HEEL.0, HEEL.1)
}

/// A sweep as kept: on the tenth of an octave, within [`RANGE`].
pub fn range(value: f64) -> f32 {
    if !value.is_finite() {
        return Pedal::default().range;
    }
    (((value * 10.0).round() / 10.0) as f32).clamp(RANGE.0, RANGE.1)
}

impl Pedal {
    /// Reads the plugin's settings; anything missing or of the wrong type
    /// keeps its default.
    pub fn from_map(map: &Map<String, Value>) -> Pedal {
        let d = Pedal::default();
        Pedal {
            heel: map.get("heel").and_then(Value::as_f64).map_or(d.heel, heel),
            range: map
                .get("range")
                .and_then(Value::as_f64)
                .map_or(d.range, range),
        }
    }

    /// Writes it into `map`, keeping keys a later version added.
    pub fn write(&self, map: &mut Map<String, Value>) {
        map.insert("heel".into(), json!(self.heel));
        // As typed (2.3), not as the nearest f32 (2.299999952316284).
        map.insert(
            "range".into(),
            json!((f64::from(self.range) * 10.0).round() / 10.0),
        );
    }

    /// The pedal's make, as the filter takes it.
    pub fn voice(&self) -> Voice {
        Voice {
            heel: f64::from(self.heel),
            range: f64::from(self.range),
        }
    }

    /// The resonance with the toe down, in Hz.
    pub fn toe(&self) -> f64 {
        f64::from(self.heel) * f64::from(self.range).exp2()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(text: &str) -> Map<String, Value> {
        match oxiguitar_plugin::serde_json::from_str::<Value>(text) {
            Ok(Value::Object(map)) => map,
            _ => Map::new(),
        }
    }

    #[test]
    fn missing_or_unreadable_settings_are_a_cry_baby() {
        for text in ["", "{}", "not json", "[1]", r#"{"heel": "x", "range": []}"#] {
            assert_eq!(Pedal::from_map(&map(text)), Pedal::default(), "{text}");
        }
        assert_eq!(
            Pedal::default().voice(),
            Voice {
                heel: 450.0,
                range: f64::from(2.3f32)
            }
        );
        assert!((Pedal::default().toe() - 2216.0).abs() < 2.0);
    }

    #[test]
    fn values_are_kept_in_step_and_in_range_and_written_as_typed() {
        let mut m = map(r#"{"heel": 1234.5, "range": 1.76, "later": 1}"#);
        let p = Pedal::from_map(&m);
        assert_eq!(
            p,
            Pedal {
                heel: 800.0,
                range: 1.8
            }
        );
        assert_eq!(heel(444.0), 440.0);
        assert_eq!(range(0.2), 1.0);
        p.write(&mut m);
        assert_eq!(
            Value::Object(m).to_string(),
            r#"{"heel":800.0,"later":1,"range":1.8}"#
        );
    }
}
