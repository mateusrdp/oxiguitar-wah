// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! Automation (mateusrdp/oxiguitar-ai#26): what the wah's windows do, run
//! with options by other plugins and the command line, without a window.
//! Nothing runs unless asked.
//!
//! - The palette's Closed and Open Wah-Wah, with options: the mark on the
//!   beats `where` names (the core's way of naming places: the
//!   selection, or a track, bars, beats, a voice), with its pedal curve
//!   and Q, as the editor's OK writes it.
//! - `remove`, hidden: takes the marks off those beats.
//! - Wah-Wah Pedal…, with options: the heel and the sweep every track
//!   plays, or a Cry Baby's again, as the window's OK keeps them.
//!
//! Each change to the score is one step Undo takes back.

use oxiguitar_plugin::automation::Where;
use oxiguitar_plugin::score::Wah;
use oxiguitar_plugin::serde_json::{Map, Value};
use oxiguitar_plugin::{Error, ErrorKind, Host};

use crate::editor::{Place, beat_at, mark_of, takes_a_mark, write_marks};
use crate::pedal::Pedals;
use crate::settings::{self, HEEL, Pedal, RANGE};
use crate::shape::{Q_RANGE, Shape};

fn invalid(why: impl Into<String>) -> Error {
    Error::new(ErrorKind::Invalid, why)
}

/// The options as an object holding only `keys`.
fn object<'a>(
    options: &'a Value,
    keys: &[&str],
    example: &str,
) -> Result<&'a Map<String, Value>, Error> {
    let Value::Object(map) = options else {
        return Err(invalid(format!(
            "the options are an object, such as {example}"
        )));
    };
    match map.keys().find(|k| !keys.contains(&k.as_str())) {
        Some(k) => Err(invalid(format!(
            "unknown option {k:?}; the options are {}",
            keys.join(", ")
        ))),
        None => Ok(map),
    }
}

/// The beats `where` names that take a mark, in the score as it is.
fn places(host: &Host, map: &Map<String, Value>) -> Result<Vec<Place>, Error> {
    let place = Where::of(map).map_err(invalid)?;
    let Some((_, score)) = host.score()? else {
        return Err(invalid("no score is open"));
    };
    let beats = place.beats(&score, host.selection()?).map_err(invalid)?;
    let out: Vec<Place> = beats
        .into_iter()
        .map(|b| [b.track, b.staff, b.bar, b.voice, b.beat])
        .filter(|p| beat_at(&score, *p).is_some_and(takes_a_mark))
        .collect();
    if out.is_empty() {
        return Err(invalid(
            "no beat there takes a mark: a wah-wah mark goes on a beat with notes, not a rest or a grace note",
        ));
    }
    Ok(out)
}

/// The curve as the options write it: points of [percent of the beat,
/// 0 to 100; the pedal, 0 heel to 100 toe], in time order.
fn curve(value: &Value) -> Result<Vec<(f64, f64)>, Error> {
    let bad = || {
        invalid(
            "\"curve\" is a list of [percent of the beat, pedal from 0 (heel) to 100 (toe)] points in time order, such as [[0, 0], [50, 100], [100, 100]]",
        )
    };
    let Value::Array(points) = value else {
        return Err(bad());
    };
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(points.len());
    for p in points {
        let Some([at, pedal]) = p.as_array().map(Vec::as_slice) else {
            return Err(bad());
        };
        let (Some(at), Some(pedal)) = (at.as_f64(), pedal.as_f64()) else {
            return Err(bad());
        };
        let in_order = out.last().is_none_or(|l| l.0 <= at / 100.0);
        if !(0.0..=100.0).contains(&at) || !(0.0..=100.0).contains(&pedal) || !in_order {
            return Err(bad());
        }
        out.push((at / 100.0, pedal));
    }
    if out.is_empty() {
        return Err(bad());
    }
    Ok(out)
}

/// Closed or Open Wah-Wah run as told: the mark, with its curve (the
/// kind's own when not given) and Q, on every beat named.
pub fn mark(host: &Host, kind: Wah, options: &Value) -> Result<String, Error> {
    let map = object(
        options,
        &["where", "curve", "q"],
        r#"{"where": {"track": "Lead", "bars": 3}, "q": 6}"#,
    )?;
    let mut shape = Shape::of(kind);
    if let Some(c) = map.get("curve") {
        shape.points = curve(c)?;
    }
    if let Some(q) = map.get("q") {
        match q.as_f64() {
            Some(q) if (Q_RANGE.0..=Q_RANGE.1).contains(&q) => shape.q = q,
            _ => {
                return Err(invalid(format!(
                    "\"q\" is a number from {} to {}",
                    Q_RANGE.0, Q_RANGE.1
                )));
            }
        }
    }
    let places = places(host, map)?;
    write_marks(host, &places, Some(&(kind, Some(shape))))?;
    let name = match kind {
        Wah::Open => "open",
        Wah::Closed => "closed",
    };
    Ok(format!("Wah-Wah: {name} on {} beat(s).", places.len()))
}

/// The tool `remove`: the marks off every beat named that has one.
#[derive(Debug)]
pub struct Remove {
    /// The host.
    pub host: Host,
}

impl oxiguitar_plugin::Tool for Remove {
    fn run(&self, options: Option<&Value>) -> Result<String, Error> {
        let empty = Value::Object(Map::new());
        let map = object(
            options.unwrap_or(&empty),
            &["where"],
            r#"{"where": {"track": 1}}"#,
        )?;
        let Some((_, score)) = self.host.score()? else {
            return Err(invalid("no score is open"));
        };
        let marked: Vec<Place> = places(&self.host, map)?
            .into_iter()
            .filter(|p| beat_at(&score, *p).and_then(mark_of).is_some())
            .collect();
        if marked.is_empty() {
            return Ok("Wah-Wah: no mark there to take off.".into());
        }
        write_marks(&self.host, &marked, None)?;
        Ok(format!("Wah-Wah: {} mark(s) taken off.", marked.len()))
    }
}

/// Wah-Wah Pedal… run as told: the heel and the sweep every track plays,
/// or a Cry Baby's again, kept in the plugin's settings.
pub fn pedal(host: &Host, pedals: &Pedals, options: &Value) -> Result<String, Error> {
    let map = object(
        options,
        &["heel", "sweep", "cry_baby"],
        r#"{"heel": 450, "sweep": 2.3}"#,
    )?;
    let mut p = if map.get("cry_baby").and_then(Value::as_bool) == Some(true) {
        Pedal::default()
    } else {
        pedals.kept()
    };
    if map.get("cry_baby").is_some_and(|v| !v.is_boolean()) {
        return Err(invalid("\"cry_baby\" is true or false"));
    }
    let number = |key: &str, (low, high): (f32, f32), unit: &str| -> Result<Option<f64>, Error> {
        match map.get(key) {
            None => Ok(None),
            Some(v) => match v.as_f64() {
                Some(n) if (f64::from(low)..=f64::from(high)).contains(&n) => Ok(Some(n)),
                _ => Err(invalid(format!("{key:?} is {low} to {high} {unit}"))),
            },
        }
    };
    if let Some(h) = number("heel", HEEL, "Hz")? {
        p.heel = settings::heel(h);
    }
    if let Some(s) = number("sweep", RANGE, "octaves")? {
        p.range = settings::range(s);
    }
    if map.is_empty() {
        return Err(invalid("the pedal needs heel, sweep or cry_baby"));
    }
    pedals.keep(host, p)?;
    Ok(format!(
        "Wah-Wah Pedal: heel {} Hz, sweep {:.1} octaves.",
        p.heel, p.range
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxiguitar_plugin::api::message::{HostAnswer, HostRequest};
    use oxiguitar_plugin::score::{Beat, BeatKind, Score};
    use oxiguitar_plugin::serde_json::json;
    use oxiguitar_plugin::{HostServices, Selection};
    use std::sync::{Arc, Mutex};

    /// A core with one track, "Lead", of two bars of two beats with notes
    /// and a rest, keeping what is applied and the plugin's settings.
    #[derive(Default)]
    struct Core {
        score: Mutex<Option<Score>>,
        settings: Mutex<String>,
    }

    fn song() -> Score {
        use oxiguitar_plugin::score::{Bar, MasterBar, Staff, Track, Voice};
        let notes = Beat {
            kind: BeatKind::Notes,
            ..Beat::default()
        };
        let bar = || Bar {
            voices: vec![Voice {
                beats: vec![
                    notes.clone(),
                    notes.clone(),
                    Beat {
                        kind: BeatKind::Rest,
                        ..Beat::default()
                    },
                ],
            }],
            ..Bar::default()
        };
        Score {
            master_bars: vec![MasterBar::default(); 2],
            tracks: vec![Track {
                name: "Lead".into(),
                staves: vec![Staff {
                    bars: vec![bar(), bar()],
                    ..Staff::default()
                }],
                ..Track::default()
            }],
            ..Score::default()
        }
    }

    impl HostServices for Core {
        fn request(&self, request: HostRequest<'_>) -> Result<HostAnswer<'static>, Error> {
            Ok(match request {
                HostRequest::Score => HostAnswer::Score {
                    revision: 1,
                    score: self.score.lock().unwrap().clone().map(Box::new),
                },
                HostRequest::Apply { score, .. } => {
                    *self.score.lock().unwrap() = Some(*score);
                    HostAnswer::Done
                }
                HostRequest::Selection => HostAnswer::Selection(Some(Selection::Caret {
                    track: 0,
                    staff: 0,
                    voice: 0,
                    bar: 1,
                    beat: 0,
                    string: 1,
                })),
                HostRequest::Settings => {
                    HostAnswer::Settings(self.settings.lock().unwrap().clone())
                }
                HostRequest::SetSettings { json } => {
                    *self.settings.lock().unwrap() = json;
                    HostAnswer::Done
                }
                _ => return Err(Error::not_found("not here")),
            })
        }
    }

    fn host() -> (Host, Arc<Core>) {
        let core = Arc::new(Core {
            score: Mutex::new(Some(song())),
            settings: Mutex::new("{}".into()),
        });
        (Host::new(core.clone()), core)
    }

    fn marks(core: &Core) -> Vec<Option<(Wah, Option<Shape>)>> {
        let score = core.score.lock().unwrap().clone().unwrap();
        score.tracks[0].staves[0]
            .bars
            .iter()
            .flat_map(|b| b.voices[0].beats.iter().map(mark_of))
            .collect()
    }

    #[test]
    fn marks_go_where_asked_with_their_curve_and_q_and_come_off() {
        let (host, core) = host();
        let report = mark(
            &host,
            Wah::Open,
            &json!({"where": {"track": "lead"}, "curve": [[0, 20], [100, 80]], "q": 8}),
        )
        .unwrap();
        assert_eq!(report, "Wah-Wah: open on 4 beat(s).");
        let m = marks(&core);
        assert!(m[2].is_none(), "a rest takes no mark");
        let (kind, shape) = m[0].clone().unwrap();
        let shape = shape.unwrap();
        assert_eq!(kind, Wah::Open);
        assert_eq!(shape.points, [(0.0, 20.0), (1.0, 80.0)]);
        assert_eq!(shape.q, 8.0);
        // The caret's beat when no place is named.
        mark(&host, Wah::Closed, &json!({})).unwrap();
        assert_eq!(marks(&core)[3].as_ref().map(|m| m.0), Some(Wah::Closed));
        let remove = Remove { host: host.clone() };
        use oxiguitar_plugin::Tool;
        let report = remove.run(Some(&json!({"where": {"bars": 1}}))).unwrap();
        assert_eq!(report, "Wah-Wah: 2 mark(s) taken off.");
        assert!(marks(&core)[0].is_none() && marks(&core)[3].is_some());
        for (o, says) in [
            (json!({"q": 40}), "\"q\" is a number"),
            (json!({"curve": [[50, 0], [10, 1]]}), "in time order"),
            (json!({"where": {"track": "Bass"}}), "no track is named"),
            (
                json!({"where": {"track": 1, "bars": 1, "beats": 3}}),
                "takes a mark",
            ),
            (json!({"pedal": 1}), "unknown option"),
        ] {
            let why = mark(&host, Wah::Open, &o).unwrap_err().to_string();
            assert!(why.contains(says), "{o}: {why}");
        }
    }

    #[test]
    fn the_pedal_is_set_as_its_window_keeps_it() {
        let (host, core) = host();
        let pedals = Pedals::new(&host);
        let report = pedal(&host, &pedals, &json!({"heel": 600, "sweep": 3})).unwrap();
        assert_eq!(report, "Wah-Wah Pedal: heel 600 Hz, sweep 3.0 octaves.");
        assert_eq!(pedals.kept().heel, 600.0);
        assert!(core.settings.lock().unwrap().contains("600"));
        pedal(&host, &pedals, &json!({"cry_baby": true})).unwrap();
        assert_eq!(pedals.kept(), Pedal::default());
        assert!(pedal(&host, &pedals, &json!({"heel": 50})).is_err());
        assert!(pedal(&host, &pedals, &json!({})).is_err());
    }
}
