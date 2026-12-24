// Copyright 2026 Scale Invariant, Inc.
// SPDX-License-Identifier: Apache-2.0
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! The python family's palisade over uv's own answers: whether a collar's
//! environment still answers its declarations, the environment's own record of
//! its interpreter, the stations a project's lock declares away, and whether the
//! managed store holds the pinned interpreter.
//!
//! THESE ARE ANOTHER PROGRAM'S VERDICTS, READ AT ONE MEMBRANE. uv and the
//! interpreter it installs answer in their own words; each reading here names
//! the exact shape it accepts and refuses everything else, so a verdict the
//! kennel cannot read is never mistaken for one it can.

use crate::bkco_output::{
    bkco_call,
    BKCO_VERB_GANGLINE,
    BKCO_VERB_HEEL, //
};
use crate::bkcrs_seat::{
    bkcrs_Posture,
    bkcrs_Seat,
    bkcrs_borne,
    bkcrs_pinned,
    bkcrs_seat,
    bkcrs_stated, //
};
use crate::bkcx_python::bkcx_Collar;
use std::path::Path;

/// The file uv writes into an environment recording what built it.
///
/// READ RATHER THAN SPAWNED, which is what makes the verify posture cheap enough
/// to be routine. The alternative is starting the environment's interpreter to
/// ask its version, and a door that did that would be trusting a program to
/// answer honestly about itself while paying a process to hear it.
const ZBKCRA_MARQUE: &str = "pyvenv.cfg";

/// The key in that file carrying the interpreter's version.
const ZBKCRA_MARQUE_VERSION: &str = "version_info";

/// uv's own verb and flag for asking whether a lock still answers its manifest
/// WITHOUT authoring one.
///
/// The spelling is uv's own, declared as a xenonym spelling line under that
/// authority's carrier, which is where the ruling lives now; VOr_9ww honours the
/// carrier and stands the value down.
const ZBKCRA_UV_LOCK: &str = "lock";

const ZBKCRA_UV_CHECK: &str = "--check";

pub(crate) const ZBKCRA_UV_PROJECT: &str = "--project";

/// uv's own verb and flag for asking whether an environment still answers its
/// lock WITHOUT syncing it — the same `--check` riding a second verb, with the
/// lock flag beside it so the question is asked of the lock as it stands.
///
/// The spelling is uv's own, declared as a xenonym spelling line under that
/// authority's carrier.
const ZBKCRA_UV_SYNC: &str = "sync";

const ZBKCRA_UV_LOCKED: &str = "--locked";

/// What one python collar's environment does not answer, read by the verify
/// posture without converging anything.
///
/// A VERDICT RATHER THAN A SENTENCE, because two doors render it. The launch door
/// refuses with the whole account (`bkcra_refusal`), and the derby's preflight
/// gathers it among every other precondition the tree does not meet, as a plaint
/// beside the act that supplies it (`bkcra_plaint`, `bkcra_supply`). One reading
/// with two renderings is what keeps the two doors refusing the same things.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum bkcra_Unanswered {
    /// No environment stands: its marque is absent.
    Absent,
    /// A marque stands and carries no version line.
    Unmarqued,
    /// The interpreter has moved out from under the environment.
    Moved {
        /// The version the environment's own record carries.
        standing: String,
        /// The version the project pins.
        pinned: String,
    },
    /// The lock no longer answers the manifest. uv's own account rides.
    Unlocked {
        /// What uv said, verbatim.
        account: String,
    },
    /// The environment does not answer the lock that stands. uv's own account
    /// rides.
    Behind {
        /// What uv said, verbatim.
        account: String,
    },
}

impl bkcra_Unanswered {
    /// Why an environment that stands may not be presumed current, or `None`
    /// where nothing stands at all — the preflight's two shapes, said apart.
    ///
    /// THE KENNEL'S OWN WORDS AND NEVER UV'S. uv's account closes on advice to
    /// run its own sync or its own lock, which is the act this kennel reserves to
    /// its converge and its lock-authoring door, so a gathered report carrying it
    /// would hand its reader two remedies for one condition.
    pub fn bkcra_plaint(&self, collar: &bkcx_Collar, seat: &bkcrs_Seat) -> Option<String> {
        match self {
            bkcra_Unanswered::Absent => None,
            bkcra_Unanswered::Unmarqued => Some(format!(
                "its {} carries no '{}' line, so what interpreter built it cannot be read",
                ZBKCRA_MARQUE, ZBKCRA_MARQUE_VERSION, //
            )),
            bkcra_Unanswered::Moved { standing, pinned } => Some(format!(
                "it stands on CPython {}, and its project pins {}",
                standing, pinned, //
            )),
            bkcra_Unanswered::Unlocked { .. } => Some(format!(
                "the lock at the project '{}' no longer answers its manifest",
                collar.bkcx_project().display(), //
            )),
            bkcra_Unanswered::Behind { .. } => Some(format!(
                "it does not answer the lock the project '{}' carries — the lock moved after {} was \
                 synced, or the environment was changed beside it",
                collar.bkcx_project().display(),
                seat.environment.display(), //
            )),
        }
    }

    /// The acts that supply what is not answered, composed as a reader types
    /// them.
    ///
    /// THE CONVERGE, SAVE WHERE THE LOCK ITSELF HAS MOVED. A converge syncs to
    /// the lock that stands and refuses one that no longer answers its manifest,
    /// so a lock behind its manifest is supplied by the lock-authoring door first,
    /// the lock it writes committed — the door law's own remedy, since the
    /// converge refuses a tree carrying it uncommitted — and then converged.
    pub fn bkcra_supply(&self, collar: &bkcx_Collar, tabtargets: Option<&Path>) -> String {
        let converge = bkco_call(tabtargets, BKCO_VERB_HEEL, Some(&collar.name));

        match self {
            bkcra_Unanswered::Unlocked { .. } => format!(
                "{}, then a {} of the lock it writes, then {}",
                bkco_call(tabtargets, BKCO_VERB_GANGLINE, Some(&collar.name)),
                crate::bkcf_guard::BKCF_REMEDY,
                converge, //
            ),
            _ => converge,
        }
    }

    /// The collar a heel converges where that heel is the whole of the supply
    /// above, or `None` where it is not.
    ///
    /// A MOVED LOCK IS NOT A HEEL'S TO SUPPLY. Its first act writes a lock, and
    /// a written lock stands dirty for the operator to commit — no tool commits —
    /// so a verb that performed the heels a tree is owed would meet that lock's
    /// door-law refusal on its next act. The reading it is handed is the supply
    /// above, whole, and the operator's.
    pub fn bkcra_heel(&self, collar: &bkcx_Collar) -> Option<String> {
        match self {
            bkcra_Unanswered::Unlocked { .. } => None,
            _ => Some(collar.name.clone()),
        }
    }

    /// The launch door's refusal: the condition, why nothing here repairs it, the
    /// converge named, and uv's own account beneath where uv gave one.
    pub fn bkcra_refusal(
        &self,
        collar: &bkcx_Collar,
        seat: &bkcrs_Seat,
        tabtargets: Option<&Path>,
    ) -> String {
        let converge = bkco_call(tabtargets, BKCO_VERB_HEEL, Some(&collar.name));

        match self {
            bkcra_Unanswered::Absent => format!(
                "no environment stands for the python collar '{}': {} carries no {}. The \
                 environment is built by the converge and by no other door, and it stands outside \
                 the source tree by ruling — so there is nothing beside the project to find. \
                 Converge it: {}",
                collar.name,
                seat.environment.display(),
                ZBKCRA_MARQUE,
                converge, //
            ),
            bkcra_Unanswered::Unmarqued => format!(
                "{} carries no '{}' line, so what interpreter built this environment cannot be \
                 read. The file is uv's own and its shape is not this kennel's to restate; what is \
                 missing is the line itself rather than a version, so the environment is rebuilt rather \
                 than inspected: {}",
                seat.environment.join(ZBKCRA_MARQUE).display(),
                ZBKCRA_MARQUE_VERSION,
                converge, //
            ),
            bkcra_Unanswered::Moved { standing, pinned } => {
                format!(
                "the environment for the python collar '{}' stands on CPython {}, and its project \
                 pins {} — the interpreter has moved out from under it. Nothing here rebuilds it: \
                 the one door that writes an environment is the converge, run deliberately: {}",
                collar.name, standing, pinned, converge, //
            )
            }
            bkcra_Unanswered::Unlocked { account } => zbkcra_accounted(
                format!(
                    "the lock at the project '{}' no longer answers its manifest, so the \
                     environment for the python collar '{}' was built from a resolution the \
                     declarations have moved past. Re-deriving a lock is the lock-authoring door's \
                     act and never this one's; converging to a lock that stands is the converge's: \
                     {}",
                    collar.bkcx_project().display(),
                    collar.name,
                    converge, //
                ),
                account,
            ),
            bkcra_Unanswered::Behind { account } => zbkcra_accounted(
                format!(
                    "the environment for the python collar '{}' at {} does not answer the lock its \
                     project carries — the lock moved after the environment was synced, or the \
                     environment was changed beside it. Nothing here syncs it: the one door that \
                     writes an environment is the converge, run deliberately: {}",
                    collar.name,
                    seat.environment.display(),
                    converge, //
                ),
                account,
            ),
        }
    }
}

/// A refusal with uv's own account beneath it, where uv gave one — the listing
/// refusal's own shape (`bkcry_recite`).
fn zbkcra_accounted(said: String, account: &str) -> String {
    let account = account.trim();

    if account.is_empty() {
        said
    } else {
        format!(
            "{}\n{}",
            said,
            account, //
        )
    }
}

/// The sentence uv states, at the sealed check, where the station stands outside
/// the environments the project declares in `[tool.uv] environments` — read
/// from uv 0.11.30, the uv kibble's pin.
///
/// A PALISADE MEMBRANE, DATED TO THE KIBBLE'S PIN. uv reports a station outside
/// the lock's supported environments in prose alone, at the same exit it gives
/// every other refusal of the check, so the sentence is the only signature
/// there is. It is recognized here and nowhere else, absorbed only where uv
/// says exactly this, and any other refusal at that reading stays a refusal.
/// Retired when uv gives the verdict a structured form; re-read at every bump
/// of the kibble's pin.
///
/// The sentence is uv's own prose, named beside that authority's carrier; a
/// spelling line holds one token and never a sentence.
const ZBKCRA_UV_UNHITCHED: &str =
    "The current Python platform is not compatible with the lockfile's supported environments";

/// A python collar whose project declares environments this station stands
/// outside: its courses are unhitched here.
///
/// A VERDICT AND NEVER A CONDITION TO REPAIR. Neither red nor skip: the project
/// itself said which stations its lock covers, so no door here has anything to
/// supply, and every door reads it the same way — the walks name the course and
/// launch nothing, heel and mush refuse naming the declaration, tattoo reports
/// it beside a clean verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct bkcra_Unhitched {
    /// The environments the project declares, in the words uv repeated from
    /// its lock — the project's own words, never the kennel's.
    pub environments: String,
}

impl bkcra_Unhitched {
    /// The declaration as one clause, naming the collar.
    pub fn bkcra_said(&self, collar: &bkcx_Collar) -> String {
        format!(
            "the python collar '{}' is unhitched on this station: its project at {} declares the \
             environments {}, and this station stands outside them",
            collar.name,
            collar.bkcx_project().display(),
            self.environments, //
        )
    }

    /// The refusal a door that would build or run the collar gives: the
    /// declaration, and why nothing here supplies what it lacks.
    pub fn bkcra_refusal(&self, collar: &bkcx_Collar) -> String {
        format!(
            "{}. No environment is built for it here and nothing of it runs: the declaration is \
             the project's own, in its manifest's uv table, and no door of this kennel overrides \
             it",
            self.bkcra_said(collar), //
        )
    }
}

/// Whether the project declares environments this station stands outside,
/// read ahead of every environment reading.
///
/// THE SEALED CHECK, WHICH RUNS BEFORE ANY ENVIRONMENT STANDS. uv reads the
/// lock's supported environments against the interpreter it would build on and
/// refuses there, creating nothing, where the real sync creates the environment
/// first and leaves it standing hollow — so this reading is the check's and
/// never the sync's. `None` where uv's account is anything but the declared
/// sentence, the readings behind it then answering for what it is.
pub fn bkcra_unhitched_at(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    collar: &bkcx_Collar,
    seat: &bkcrs_Seat,
) -> Result<Option<bkcra_Unhitched>, String> {
    let project = repository.join(collar.bkcx_project());
    let stated = bkcrs_stated(seat, bkcrs_Posture::Sealed);

    let checked = crate::bkcru_uv::bkcru_uv_recall(
        repository,
        dispatch,
        &project,
        [
            std::ffi::OsStr::new(ZBKCRA_UV_SYNC),
            std::ffi::OsStr::new(ZBKCRA_UV_LOCKED),
            std::ffi::OsStr::new(ZBKCRA_UV_CHECK),
            std::ffi::OsStr::new(ZBKCRA_UV_PROJECT),
            project.as_os_str(),
        ],
        &bkcrs_borne(&stated),
    )?;

    if checked.run.bkcl_landed() {
        return Ok(None);
    }

    Ok(zbkcra_unhitched(&checked.grievance))
}

/// The declared sentence found in uv's account, and the environments uv names
/// after it, or `None` where the account says anything else.
///
/// THE ENVIRONMENTS ARE TAKEN AS UV REPEATS THEM FROM THE LOCK, which carries
/// them as the project declared them: they are the project's own words, and the
/// kennel reports them without reading what they say.
fn zbkcra_unhitched(account: &str) -> Option<bkcra_Unhitched> {
    account.lines().find_map(|line| {
        let (_, after) = line.split_once(ZBKCRA_UV_UNHITCHED)?;

        Some(bkcra_Unhitched {
            environments: after.trim_start_matches(':').trim().to_string(),
        })
    })
}

/// Whether one python collar's environment still answers its declarations.
///
/// THE VERIFY POSTURE, AND IT VERIFIES RATHER THAN CONVERGING. Every door but the
/// converge asks this question and stops, naming the converge where the answer is
/// no — the routine-download ruling's own shape. Nothing here downloads, nothing
/// here writes, and the sealed posture is what makes that true of the spawn as
/// well as of the reads.
pub fn bkcra_verify(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    collar: &bkcx_Collar,
) -> Result<(), String> {
    let seat = bkcrs_seat(dispatch, collar)?;

    bkcra_verify_at(repository, dispatch, collar, &seat)
}

/// The verify posture taken against a NAMED seat, so a hurdle can pose one
/// without writing an environment its parallel neighbours also read.
pub fn bkcra_verify_at(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    collar: &bkcx_Collar,
    seat: &bkcrs_Seat,
) -> Result<(), String> {
    // THE DECLARATION AHEAD OF THE ENVIRONMENT. On a station the project
    // declares itself out of, no environment stands or ever will, so a reading
    // of the environment first would send its reader to a converge that refuses.
    if let Some(unhitched) = bkcra_unhitched_at(repository, dispatch, collar, seat)? {
        return Err(unhitched.bkcra_refusal(collar));
    }

    match bkcra_unanswered_at(repository, dispatch, collar, seat)? {
        None => Ok(()),
        Some(unanswered) => {
            Err(unanswered.bkcra_refusal(collar, seat, dispatch.bkcrd_tabtargets()))
        }
    }
}

/// The verify posture's reading: `None` where the environment answers every
/// declaration, the first thing it does not answer otherwise, and `Err` only
/// where the reading itself could not be taken.
///
/// THREE READINGS, BECAUSE THREE THINGS CAN HAVE MOVED. The interpreter is read
/// from the environment's own record against the pin the project declares; the
/// lock is read against the manifest; and the environment is read against the
/// lock. A door that read the first two and not the third passed a lock that had
/// moved past its environment — and the launch's own `uv run`, which syncs the
/// environment it is handed, then installed the difference from the wheel cache
/// under the sealed posture, which is a converge performed by a door that is not
/// the converge.
///
/// THE LOCK AND ENVIRONMENT READINGS ARE UV'S AND ARE NOT REIMPLEMENTED HERE.
/// Whether a lock answers a manifest is a resolver's judgment, and whether an
/// environment answers a lock is an installer's; a second implementation of
/// either here would be a second answer free to disagree with the converge's.
///
/// UV IS HEARD AND NOT HANDED THE TERMINAL, on the listing step's own ground: this
/// is a program reading an answer, run ahead of every python course a walk takes,
/// and uv's own lines on the console would stand between the verdicts the quiet
/// flavor keeps. What uv said rides the verdict, and the launch door's refusal
/// carries it whole.
pub fn bkcra_unanswered_at(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    collar: &bkcx_Collar,
    seat: &bkcrs_Seat,
) -> Result<Option<bkcra_Unanswered>, String> {
    if let Some(unanswered) = bkcra_marque_at(repository, collar, seat)? {
        return Ok(Some(unanswered));
    }

    let project = repository.join(collar.bkcx_project());
    let stated = bkcrs_stated(seat, bkcrs_Posture::Sealed);

    // THE LOCK BEFORE THE ENVIRONMENT, because the second reading spells the
    // lock flag and so refuses a lock behind its manifest too: asked first, it
    // would name the environment for a condition the lock-authoring door repairs.
    let locked = crate::bkcru_uv::bkcru_uv_recall(
        repository,
        dispatch,
        &project,
        [
            std::ffi::OsStr::new(ZBKCRA_UV_LOCK),
            std::ffi::OsStr::new(ZBKCRA_UV_CHECK),
            std::ffi::OsStr::new(ZBKCRA_UV_PROJECT),
            project.as_os_str(),
        ],
        &bkcrs_borne(&stated),
    )?;

    if !locked.run.bkcl_landed() {
        return Ok(Some(bkcra_Unanswered::Unlocked {
            account: locked.grievance,
        }));
    }

    let synced = crate::bkcru_uv::bkcru_uv_recall(
        repository,
        dispatch,
        &project,
        [
            std::ffi::OsStr::new(ZBKCRA_UV_SYNC),
            std::ffi::OsStr::new(ZBKCRA_UV_LOCKED),
            std::ffi::OsStr::new(ZBKCRA_UV_CHECK),
            std::ffi::OsStr::new(ZBKCRA_UV_PROJECT),
            project.as_os_str(),
        ],
        &bkcrs_borne(&stated),
    )?;

    if !synced.run.bkcl_landed() {
        return Ok(Some(bkcra_Unanswered::Behind {
            account: synced.grievance,
        }));
    }

    Ok(None)
}

/// The verify posture's first half: the environment's own record against the
/// pin, read from the file and spawning nothing.
///
/// STANDING APART SO A READER WITH NO UV CAN STILL TAKE IT. The derby's preflight
/// gathers an unplaced uv as a precondition of its own, and every later reading
/// reaches uv through its residence; this half needs none, so a cold seat is
/// told in one report both that uv is owed and which environments stand nowhere.
pub fn bkcra_marque_at(
    repository: &Path,
    collar: &bkcx_Collar,
    seat: &bkcrs_Seat,
) -> Result<Option<bkcra_Unanswered>, String> {
    let pinned = bkcrs_pinned(repository, collar)?;

    let marque = seat.environment.join(ZBKCRA_MARQUE);

    if !marque.is_file() {
        return Ok(Some(bkcra_Unanswered::Absent));
    }

    let said = std::fs::read_to_string(&marque).map_err(|err| {
        format!(
            "could not read {}: {}",
            marque.display(),
            err, //
        )
    })?;

    let Some(standing) = zbkcra_marqued(&said) else {
        return Ok(Some(bkcra_Unanswered::Unmarqued));
    };

    // COMPARED ON THE PIN'S OWN COMPONENTS AND NOT AS TEXT. Python spells a
    // version_info with a release qualifier at some interpreters and without one
    // at others, so an equality test over the whole string would refuse a
    // correct environment on a station whose python spells more than three
    // components. The pin is exact by the validation above, so its components
    // are the honest thing to require.
    if !zbkcra_answers(standing, &pinned) {
        return Ok(Some(bkcra_Unanswered::Moved {
            standing: standing.to_string(),
            pinned,
        }));
    }

    Ok(None)
}

/// The version one environment's own record carries.
///
/// READ DEFENSIVELY, THE FILE BEING PYTHON'S RATHER THAN OURS. This is the
/// Palisade: a shape nobody here elected, so an absent key produces a refusal
/// naming what was missing rather than a default that would read as agreement.
fn zbkcra_marqued(said: &str) -> Option<&str> {
    for line in said.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };

        if key.trim() == ZBKCRA_MARQUE_VERSION {
            let value = value.trim();
            if !value.is_empty() {
                return Some(value);
            }
        }
    }

    None
}

/// Whether a standing version answers an exact pin, compared component-wise over
/// the pin's own length.
fn zbkcra_answers(standing: &str, pinned: &str) -> bool {
    let mut held = standing.split('.');

    for want in pinned.split('.') {
        match held.next() {
            Some(found) if found == want => continue,
            _ => return false,
        }
    }

    true
}

/// Whether the interpreter this collar's project pins stands in the managed
/// store, refusing by name where it does not.
///
/// THE GUARD BELONGS TO EVERY DOOR THAT RESOLVES AND NEVER CONVERGES. The
/// lock-authoring door stands in the reaching posture, which may reach an index
/// and may NOT fetch an interpreter, so a cold store makes uv refuse for a
/// reason that reads as a resolution fault. This says the true thing first and
/// names the one door entitled to install one.
///
/// IT REFUSES AHEAD OF THE SPAWN, deliberately: uv is handed this process's
/// streams, so its own account goes to the operator's terminal and never into a
/// refusal a caller could enrich afterwards. A sentence owed to the reader has
/// to be composed before the child runs or not at all.
pub fn bkcra_interpreter_stands(
    repository: &Path,
    collar: &bkcx_Collar,
    seat: &bkcrs_Seat,
    tabtargets: Option<&Path>,
) -> Result<(), String> {
    let pinned = bkcrs_pinned(repository, collar)?;

    match zbkcra_stored(&seat.store, &pinned) {
        None | Some(true) => Ok(()),
        Some(false) => Err(format!(
            "the interpreter the python collar '{}' pins ({}) stands nowhere in the managed store \
             at {}. Nothing here downloads one: the converge is the only door in this kennel \
             entitled to fetch an interpreter, and this one resolves against what it finds. \
             Converge it first: {}",
            collar.name,
            pinned,
            seat.store.display(),
            bkco_call(tabtargets, BKCO_VERB_HEEL, Some(&collar.name)), //
        )),
    }
}

/// Whether the store holds an interpreter at this pin — and `None` where the
/// store's own shape could not be read at all.
///
/// THE PALISADE, MARKED AS ONE. The store's layout is uv's and nobody here
/// elected it; what this reads of it is the narrowest signature that answers the
/// question — the pin standing as one whole hyphen-separated field of an entry's
/// name, which is how uv spells `cpython-3.12.7-<triple>` — contained in this
/// one function so no other reader comes to hold an idea of the layout.
///
/// AND IT STANDS ASIDE RATHER THAN REFUSING where the directory cannot be walked.
/// This guard exists to compose a better sentence than uv's, never to be a second
/// authority over what uv can do, so a shape it fails to recognize must let the
/// drive through to uv's own answer. An absent store is not that case: nothing
/// standing anywhere is a reading rather than a failure to read.
fn zbkcra_stored(store: &Path, pinned: &str) -> Option<bool> {
    if !store.exists() {
        return Some(false);
    }

    for entry in std::fs::read_dir(store).ok()? {
        let entry = entry.ok()?;

        if entry
            .file_name()
            .to_string_lossy()
            .split('-')
            .any(|field| field == pinned)
        {
            return Some(true);
        }
    }

    Some(false)
}

// eof
