// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The Track tab's section "Wah-wah" (`WahSection` in `ui/wah.slint`): the
//! Wah-Wah window's mark editor on the caret's beat (or the selected
//! beats), changed in place, and a Remove button that takes the mark off
//! (mateusrdp/oxiguitar#353). Each change is one Undo step. The pedal's
//! Heel and Sweep are every track's, in the pedal's window (`pedal.rs`).
//!
//! The section follows the selection and the score through the plugin's
//! events. It asks for the score only when it changed since it last
//! looked, and only once the section has been shown.

use std::sync::{Mutex, MutexGuard, PoisonError};

use oxiguitar_plugin::score::Score;
use oxiguitar_plugin::{Error, Event, Host, Selection, Value};

use crate::SECTION;
use crate::editor::{self, Place, beat_at, mark_of, on_form, write_marks};
use crate::form::Form;

/// The section: what it was last shown on.
#[derive(Debug)]
pub struct Section {
    host: Host,
    state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
    /// The Track tab has shown the section: from then on it follows.
    shown: bool,
    /// The score as last asked for, and whether it changed since.
    score: Option<Score>,
    stale: bool,
    /// The selection as the editor has it; `None` when no score is open.
    selection: Option<Selection>,
    /// The beats the section is for, and their mark (`None`: they take
    /// none, or no score is open).
    places: Vec<Place>,
    form: Option<Form>,
}

/// What the section shows for `form` on `count` beats.
pub fn properties(form: Option<&Form>, count: usize) -> Vec<(String, Value)> {
    let mut p = editor::mark_properties(form, count);
    p.push((
        "can-remove".into(),
        Value::Bool(form.is_some_and(|f| f.kind != 0)),
    ));
    p
}

/// The beats `selection` names in `score`, and the first one's mark.
fn mark_at(score: Option<&Score>, selection: Option<&Selection>) -> (Vec<Place>, Option<Form>) {
    let (Some(score), Some(selection)) = (score, selection) else {
        return (Vec::new(), None);
    };
    let places = editor::places(score, selection);
    let form = places
        .first()
        .and_then(|p| beat_at(score, *p))
        .map(|b| Form::of(mark_of(b)));
    (places, form)
}

impl Section {
    /// The section, showing nothing yet.
    pub fn new(host: Host) -> Section {
        Section {
            host,
            state: Mutex::new(State {
                stale: true,
                ..State::default()
            }),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The Track tab shows the section: it starts following the caret.
    pub fn shown(&self) -> Result<(), Error> {
        let selection = self.host.selection()?;
        {
            let mut s = self.state();
            s.shown = true;
            s.selection = selection;
        }
        self.refresh()
    }

    /// An event the manifest subscribes to.
    pub fn event(&self, event: &Event) -> Result<(), Error> {
        {
            let mut s = self.state();
            match event {
                Event::ScoreOpened { .. } | Event::ScoreChanged { .. } => s.stale = true,
                Event::ScoreClosed => {
                    s.score = None;
                    s.stale = false;
                    s.selection = None;
                }
                Event::Selection(selection) => s.selection = *selection,
                Event::Playback(_) => return Ok(()),
            }
            if !s.shown {
                return Ok(());
            }
        }
        self.refresh()
    }

    /// Looks at the beats again, asking for the score if it changed, and
    /// shows what it finds. No lock is held while the host is asked.
    fn refresh(&self) -> Result<(), Error> {
        let stale = self.state().stale;
        let fresh = if stale {
            Some(self.host.score()?.map(|(_, score)| score))
        } else {
            None
        };
        let shown = {
            let mut s = self.state();
            if let Some(score) = fresh {
                s.score = score;
                s.stale = false;
            }
            let (places, form) = mark_at(s.score.as_ref(), s.selection.as_ref());
            let shown = properties(form.as_ref(), places.len());
            (s.places, s.form) = (places, form);
            shown
        };
        self.host.set_view(SECTION, shown)
    }

    /// The user changed something: the drawing follows the pointer, and a
    /// kind or Q picked, a point let go after a move, or Remove writes the
    /// mark on the beats.
    pub fn callback(&self, callback: &str, args: &[Value]) -> Result<(), Error> {
        let (write, shown) = {
            let mut guard = self.state();
            let s = &mut *guard;
            let Some(form) = s.form.as_mut() else {
                return Ok(());
            };
            let write = if callback == "remove" {
                *form = Form::none();
                Some(None)
            } else {
                let moved = on_form(form, callback, args);
                let commits =
                    matches!(callback, "kind-chosen" | "q-chosen" | "released") && form.changed;
                if !moved && !commits {
                    return Ok(());
                }
                commits.then(|| {
                    form.changed = false;
                    form.mark()
                })
            };
            let write = write.map(|mark| (s.places.clone(), mark));
            (write, properties(s.form.as_ref(), s.places.len()))
        };
        self.host.set_view(SECTION, shown)?;
        match write {
            Some((places, mark)) => write_marks(&self.host, &places, mark.as_ref()),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use oxiguitar_plugin::score::{Bar, Beat, BeatKind, Clef, Staff, Track, Voice, Wah};

    use super::*;

    fn get<'a>(p: &'a [(String, Value)], name: &str) -> &'a Value {
        &p.iter().find(|(n, _)| n == name).unwrap().1
    }

    /// One bar: a beat with an open mark, one with notes and none, a rest.
    fn score() -> Score {
        let notes = Beat {
            kind: BeatKind::Notes,
            ..Beat::default()
        };
        let mut marked = notes.clone();
        marked.effects.wah = Some(Wah::Open);
        let rest = Beat {
            kind: BeatKind::Rest,
            ..Beat::default()
        };
        Score {
            tracks: vec![Track {
                staves: vec![Staff {
                    bars: vec![Bar {
                        clef: Clef::Treble,
                        voices: vec![Voice {
                            beats: vec![marked, notes, rest],
                        }],
                        ..Bar::default()
                    }],
                    ..Staff::default()
                }],
                ..Track::default()
            }],
            ..Score::default()
        }
    }

    fn caret(beat: u32) -> Selection {
        Selection::Caret {
            track: 0,
            staff: 0,
            voice: 0,
            bar: 0,
            beat,
            string: 1,
        }
    }

    #[test]
    fn it_shows_the_caret_s_mark_or_none_and_nothing_on_a_rest() {
        let score = score();
        let (places, form) = mark_at(Some(&score), Some(&caret(0)));
        assert_eq!(places, [[0, 0, 0, 0, 0]]);
        let p = properties(form.as_ref(), places.len());
        assert_eq!(get(&p, "can-mark"), &Value::Bool(true));
        assert_eq!(get(&p, "kind"), &Value::Number(1.0));
        assert_eq!(get(&p, "can-remove"), &Value::Bool(true));
        // A beat without a mark: "No wah-wah", nothing to remove, no curve.
        let (_, form) = mark_at(Some(&score), Some(&caret(1)));
        let p = properties(form.as_ref(), 1);
        assert_eq!(get(&p, "kind"), &Value::Number(0.0));
        assert_eq!(get(&p, "can-remove"), &Value::Bool(false));
        assert_eq!(get(&p, "curve"), &Value::String(String::new()));
        // A rest, or no score: nothing can be marked.
        for (score, selection) in [(Some(&score), Some(caret(2))), (None, Some(caret(0)))] {
            let (places, form) = mark_at(score, selection.as_ref());
            assert!(places.is_empty() && form.is_none());
            let p = properties(None, 0);
            assert_eq!(get(&p, "can-mark"), &Value::Bool(false));
            assert_eq!(get(&p, "can-remove"), &Value::Bool(false));
        }
    }

    #[test]
    fn a_pick_or_a_point_let_go_is_written_and_a_drag_only_shown() {
        let section = Section::new(Host::detached());
        let score = score();
        {
            let mut s = section.state();
            (s.places, s.form) = mark_at(Some(&score), Some(&caret(1)));
        }
        // Picking a kind writes the mark (the detached host has no score, so
        // nothing is there to change), and the change is used up.
        section
            .callback("kind-chosen", &[Value::Number(1.0)])
            .unwrap();
        let form = section.state().form.clone().unwrap();
        assert_eq!((form.kind, form.changed), (1, false));
        // Pressing and dragging a point only redraws.
        let point = |col: f32, row: f32| {
            [
                Value::Number(f64::from(38.0 + col * 30.0)),
                Value::Number(f64::from(12.0 + (10.0 - row) * 24.0)),
            ]
        };
        section.callback("pressed", &point(12.0, 10.0)).unwrap();
        section.callback("dragged", &point(12.0, 5.0)).unwrap();
        assert!(section.state().form.as_ref().unwrap().changed);
        // Letting go writes it.
        section.callback("released", &[]).unwrap();
        assert!(!section.state().form.as_ref().unwrap().changed);
        // Remove takes the mark off.
        section.callback("remove", &[]).unwrap();
        assert_eq!(section.state().form.as_ref().map(|f| f.kind), Some(0));
        // On a beat that takes no mark, nothing happens.
        section.state().form = None;
        section.callback("remove", &[]).unwrap();
    }
}
