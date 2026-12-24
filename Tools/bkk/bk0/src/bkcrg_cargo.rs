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

//! Cargo's own messages, read under the voice: the build, lock, fetch and
//! launch roads composed with the message format, each artifact, diagnostic
//! and finished line read and said as the door's own, and the verdict a build
//! reaches.

use crate::bkcrj_journal::bkcrj_Record;
use crate::bkcv_voice::{
    zbkcv_Console,
    zbkcv_Throat,
    zbkcv_stdout, //
    BKCV_CADENCE,
};

/// The flag that asks cargo for its machine-readable account of a build.
///
/// THE JSON FORM AND NEVER THE SHORT ONE. Both name a diagnostic's file and
/// position, and only the JSON form carries the diagnostic's whole rendering
/// beside them — which is the depth a build with no record has nowhere else to
/// put, so the short form would leave such a build with one line and nothing
/// beneath it. The one console line is composed here from the record's fields
/// rather than taken from either rendering.
///
/// It spells cargo's own flag, on the lock flag's ground at the leash: cargo
/// owns the word.
pub const BKCRG_MESSAGE_FORMAT: &str = "--message-format=json";

/// The field every record of cargo's JSON form carries, and the values the
/// build reading parts by. Cargo's own words, quoted rather than minted.
const ZBKCRG_REASON: &str = "reason";

const ZBKCRG_REASON_ARTIFACT: &str = "compiler-artifact";

const ZBKCRG_REASON_MESSAGE: &str = "compiler-message";

const ZBKCRG_REASON_FINISHED: &str = "build-finished";

/// The two diagnostic levels that reach the console. Every other level — a
/// note, a help, the failure-note naming an explanation — stays in the record.
const ZBKCRG_LEVEL_ERROR: &str = "error";

const ZBKCRG_LEVEL_WARNING: &str = "warning";

/// How cargo's own prose opens an error or a warning of its own, off the JSON
/// form: a lock `--locked` refuses, a manifest that does not parse, a build
/// script's warning.
const ZBKCRG_PROSE_ERROR: &str = "error:";

const ZBKCRG_PROSE_WARNING: &str = "warning:";

/// Cargo's prose summary of a crate whose compiler errors it already reported.
///
/// ---- PALISADE MEMBRANE ----
///
/// FOREIGN SIGNATURE. A crate that failed to compile ends with cargo's own line
/// on stderr, beside the JSON records that already carried each error:
///
/// ```text
/// error: could not compile `frabblee` (bin "frabblee") due to 1 previous error
/// ```
///
/// ABSORB ONLY THE SURVEYED SIGNATURE, AND ONLY WHERE IT SUMMARIZES. Stepped
/// over where a compiler error has already spoken, since it then repeats what
/// the console just said; forwarded where none has, since it is then the only
/// line saying why the build failed. Every other prose `error:` is forwarded.
///
/// RETIREMENT CONDITION. Retire this membrane when cargo's JSON form carries its
/// own account of a failed crate as a record. The capture it was written
/// against is cargo 1.90.0 building a scratch crate planted with one mismatched
/// type under `--message-format=json`, whose stderr carried that line and the
/// Compiling line alone.
const ZBKCRG_COULD_NOT_COMPILE: &str = "error: could not compile ";

/// Which cargo act a cargo voice renders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum zbkcrg_Act {
    /// A build, read through the JSON form: each diagnostic one line, the
    /// progress to the record.
    Build,
    /// A lock's re-derivation. Cargo takes no message format for it, and its
    /// prose — the packages locked, added and updated — is what an operator
    /// reads to see what moved, so every line rides the console whole.
    Lock,
    /// A fetch of what a lock names. Cargo takes no message format for it and
    /// its prose is a download list, which is the depth and never the voice: the
    /// stream goes to the record, only an error or a warning of cargo's own
    /// reaches the console, and a fetch that lands is said in the verbose
    /// flavor alone. What the fetch laid is the caller's to measure in the store
    /// it laid into, since no line of this stream is read for it.
    Fetch,
}

/// The rendering of one cargo act other than a suite: the record written, the
/// console spoken, the diagnostics counted.
///
/// A BUILD SOUNDS LIKE A TEST. The console carries the launch mark, the
/// heartbeat, one line per diagnostic and the verdict, whatever the compiler
/// said underneath; cargo's per-crate progress goes to the record and never to
/// the console, and a green build is quiet.
///
/// THE BUILD READER IS THE VOICE'S OWN AND NO COLLAR'S. A suite's tongue is a
/// collar's declaration because a runner can be asked for another shape; the
/// shape a build is read in is the one this voice asks cargo for, so there is
/// nothing for a collar to declare and `bkcro_case` admits no build tongue.
pub struct bkcrg_Cargo {
    throat: zbkcv_Throat,
    act: zbkcrg_Act,
    /// Artifacts cargo reported built or found fresh — counted, never printed.
    artifacts: usize,
    errors: usize,
    warnings: usize,
    /// What cargo's own closing record said of the build, where it spoke one.
    finished: Option<bool>,
}

impl bkcrg_Cargo {
    /// Open the voice over one build, writing the invocation into the record.
    pub fn bkcrg_build(
        dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
        invocation: &str,
    ) -> Result<bkcrg_Cargo, String> {
        Ok(bkcrg_Cargo::zbkcrg_build_with(
            bkcrj_Record::bkcrj_open(dispatch, invocation)?,
            bkcrj_Record::bkcrj_hist_path(dispatch),
            BKCV_CADENCE,
            zbkcv_stdout(),
        ))
    }

    /// Open the voice over one lock's re-derivation.
    pub fn bkcrg_lock(
        dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
        invocation: &str,
    ) -> Result<bkcrg_Cargo, String> {
        Ok(bkcrg_Cargo::zbkcrg_cargo(
            zbkcrg_Act::Lock,
            bkcrj_Record::bkcrj_open(dispatch, invocation)?,
            bkcrj_Record::bkcrj_hist_path(dispatch),
            BKCV_CADENCE,
            zbkcv_stdout(),
        ))
    }

    /// Open the voice over one fetch of what a manifest's lock names.
    pub fn bkcrg_fetch(
        dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
        invocation: &str,
    ) -> Result<bkcrg_Cargo, String> {
        Ok(bkcrg_Cargo::zbkcrg_cargo(
            zbkcrg_Act::Fetch,
            bkcrj_Record::bkcrj_open(dispatch, invocation)?,
            bkcrj_Record::bkcrj_hist_path(dispatch),
            BKCV_CADENCE,
            zbkcv_stdout(),
        ))
    }

    /// A build voice over a record, cadence and console the caller holds.
    ///
    /// THE HURDLE'S SEAM, on `bkcv_Voice::zbkcv_with`'s ground: nothing here
    /// reads the environment or writes the process's stdout, so a hurdle reads
    /// what the voice said at a cadence it can wait out.
    pub(crate) fn zbkcrg_build_with(
        record: Option<bkcrj_Record>,
        hist: Option<String>,
        cadence: std::time::Duration,
        console: zbkcv_Console,
    ) -> bkcrg_Cargo {
        bkcrg_Cargo::zbkcrg_cargo(zbkcrg_Act::Build, record, hist, cadence, console)
    }

    fn zbkcrg_cargo(
        act: zbkcrg_Act,
        record: Option<bkcrj_Record>,
        hist: Option<String>,
        cadence: std::time::Duration,
        console: zbkcv_Console,
    ) -> bkcrg_Cargo {
        bkcrg_Cargo {
            throat: zbkcv_Throat::zbkcv_new(record, hist, cadence, console),
            act,
            artifacts: 0,
            errors: 0,
            warnings: 0,
            finished: None,
        }
    }

    /// The launch mark: what is about to run, onto the console and into the
    /// record alike, so a quiet build still says what it is building.
    ///
    /// A FETCH'S MARK REACHES THE CONSOLE IN THE VERBOSE FLAVOR ALONE. A door
    /// fetching for many manifests says its plan once, before the first, and a
    /// mark per manifest at the quiet dial would be the narration that plan
    /// replaces; the record keeps every mark whatever the dial.
    pub fn bkcrg_launch(&mut self, line: &str) -> Result<(), String> {
        self.throat.zbkcv_write(line)?;
        if self.act != zbkcrg_Act::Fetch || self.throat.verbose {
            self.throat.zbkcv_say(line);
        }
        Ok(())
    }

    /// Take one thing heard from the child.
    pub fn bkcrg_heed(&mut self, heard: crate::bkcl_leash::bkcl_Heard) -> Result<(), String> {
        if let crate::bkcl_leash::bkcl_Heard::Said(line) = &heard {
            // INTO THE RECORD GOES THE CHILD'S WHOLE STREAM, the JSON records
            // and cargo's prose alike, whatever the console is shown.
            self.throat.zbkcv_write(line)?;

            match self.act {
                zbkcrg_Act::Build => self.zbkcrg_build_said(line)?,
                zbkcrg_Act::Lock => {
                    if !line.trim().is_empty() {
                        self.throat.zbkcv_say(line);
                    }
                }
                zbkcrg_Act::Fetch => self.zbkcrg_prose(line.trim_start()),
            }
        }

        self.throat.zbkcv_pulse();

        Ok(())
    }

    /// Read one line of a build: a JSON record by its reason, or cargo's prose.
    fn zbkcrg_build_said(&mut self, line: &str) -> Result<(), String> {
        let trimmed = line.trim_start();

        // A LINE THAT IS NOT A RECORD IS CARGO'S PROSE — the per-crate progress
        // above all, which is what the console is kept clear of. Only an error
        // or a warning of cargo's own reaches the console, since a build that
        // failed with no compiler message must still say why.
        let record = if trimmed.starts_with('{') {
            crate::bkcj_json::bkcj_read(trimmed).ok()
        } else {
            None
        };

        let Some(record) = record else {
            if trimmed.starts_with(ZBKCRG_COULD_NOT_COMPILE) && self.errors > 0 {
                return Ok(());
            }
            self.zbkcrg_prose(trimmed);
            return Ok(());
        };

        match record
            .bkcj_field(ZBKCRG_REASON)
            .and_then(|reason| reason.bkcj_string())
        {
            Some(ZBKCRG_REASON_ARTIFACT) => {
                self.artifacts += 1;
                // THE VERBOSE FLAVOR'S PER-CASE LINE, which for a build is the
                // target each artifact was built for. Quiet, it is counted only.
                if self.throat.verbose {
                    let name = record
                        .bkcj_field("target")
                        .and_then(|target| target.bkcj_field("name"))
                        .and_then(|name| name.bkcj_string())
                        .unwrap_or("?");
                    self.throat.zbkcv_say(&format!(
                        "  built {}",
                        name, //
                    ));
                }
            }
            Some(ZBKCRG_REASON_MESSAGE) => {
                if let Some(message) = record.bkcj_field("message") {
                    self.zbkcrg_diagnostic(message)?;
                }
            }
            Some(ZBKCRG_REASON_FINISHED) => {
                self.finished = match record.bkcj_field("success") {
                    Some(crate::bkcj_json::bkcj_Value::Bool(success)) => Some(*success),
                    _ => None,
                };
            }
            // A build script's report and every reason this reading does not
            // part stand in the record already, and say nothing on the console.
            _ => {}
        }

        Ok(())
    }

    /// One line of cargo's own prose: an error or a warning rides the console,
    /// indented beneath whatever the door said, with the record's path beside
    /// it and counted; every other line stays in the record alone.
    fn zbkcrg_prose(&mut self, trimmed: &str) {
        let error = trimmed.starts_with(ZBKCRG_PROSE_ERROR);
        if error || trimmed.starts_with(ZBKCRG_PROSE_WARNING) {
            if error {
                self.errors += 1;
            } else {
                self.warnings += 1;
            }
            let said = format!(
                "  {}  {}",
                trimmed,
                self.throat.zbkcv_beside(), //
            );
            self.throat.zbkcv_say(&said);
        }
    }

    /// One compiler diagnostic: one console line naming its level, file,
    /// position and message, and its rendering wherever the depth must go.
    ///
    /// WHERE NO RECORD STANDS THE RENDERING RIDES THE CONSOLE WHOLE beneath its
    /// line, errors and warnings alike. A kennel called bare inside a dispatch
    /// that composed it no family writes the depth nowhere, and the caller's own
    /// record is the console it tees; a build failing there would otherwise
    /// leave one line and no account. Where a record stands, the line stays one
    /// line and the rendering goes into the record beside the raw record it came
    /// in, readable rather than escaped.
    fn zbkcrg_diagnostic(&mut self, message: &crate::bkcj_json::bkcj_Value) -> Result<(), String> {
        let text = |field: &str| {
            message
                .bkcj_field(field)
                .and_then(|value| value.bkcj_string())
        };

        let level = text("level").unwrap_or("");
        if level == ZBKCRG_LEVEL_ERROR || level.starts_with(ZBKCRG_PROSE_ERROR) {
            self.errors += 1;
        } else if level == ZBKCRG_LEVEL_WARNING {
            self.warnings += 1;
        } else {
            return Ok(());
        }

        let code = message
            .bkcj_field("code")
            .and_then(|code| code.bkcj_field("code"))
            .and_then(|code| code.bkcj_string())
            .map(|code| {
                format!(
                    "[{}]",
                    code, //
                )
            })
            .unwrap_or_default();

        // THE PRIMARY SPAN IS THE POSITION. A diagnostic carries every span it
        // points at, and the one the compiler marks primary is where it says the
        // fault stands; a diagnostic with none — a link failure — names no
        // position rather than borrowing one.
        let position = message
            .bkcj_field("spans")
            .and_then(|spans| spans.bkcj_array())
            .and_then(|spans| {
                spans.iter().find(|span| {
                    span.bkcj_field("is_primary") == Some(&crate::bkcj_json::bkcj_Value::Bool(true))
                })
            })
            .map(|span| {
                let number = |field: &str| {
                    span.bkcj_field(field)
                        .and_then(|value| value.bkcj_number())
                        .map(|value| value as u64)
                        .unwrap_or(0)
                };
                format!(
                    "{}:{}:{} ",
                    span.bkcj_field("file_name")
                        .and_then(|file| file.bkcj_string())
                        .unwrap_or("?"),
                    number("line_start"),
                    number("column_start"), //
                )
            })
            .unwrap_or_default();

        let said = text("message")
            .and_then(|said| said.lines().next())
            .unwrap_or("");

        let line = format!(
            "  {}{} {}{}  {}",
            level,
            code,
            position,
            said,
            self.throat.zbkcv_beside(), //
        );
        self.throat.zbkcv_say(&line);

        if let Some(rendered) = text("rendered") {
            for depth in rendered.trim_end().lines() {
                if self.throat.record.is_some() {
                    self.throat.zbkcv_write(depth)?;
                } else {
                    self.throat.zbkcv_say(depth);
                }
            }
        }

        Ok(())
    }

    /// Run the act under this voice: the leash attended through `attend`, every
    /// line heeded, the verdict spoken, and whether the act landed answered
    /// beside the run.
    ///
    /// THE CALLER NAMES THE LEASH FACE AND THIS HOLDS THE WIRING, so a build and
    /// a lock attend the same way. The face is handed the cadence the voice
    /// marks silence on, so the lull that wakes the voice and the cadence it
    /// measures are one value.
    ///
    /// A HEED THAT CANNOT REFUSE, on the launch seam's own ground: a record write
    /// that fails mid-stream is held and surfaced after the close, where the run
    /// still exists to be reported, rather than abandoning a child whose output
    /// is gone the moment it is not taken.
    ///
    /// WHAT LANDED IS THE VOICE'S VERDICT, and the exit stays the child's on the
    /// run: a door acting on the build reads the first, a door relaying cargo
    /// relays the second.
    pub fn bkcrg_ride<A>(mut self, attend: A) -> Result<(crate::bkcl_leash::bkcl_Run, bool), String>
    where
        A: FnOnce(
            std::time::Duration,
            &mut dyn FnMut(crate::bkcl_leash::bkcl_Heard),
        ) -> Result<crate::bkcl_leash::bkcl_Run, String>,
    {
        let cadence = self.throat.cadence;
        let mut grievance: Option<String> = None;

        let attended = {
            let mut heed = |heard: crate::bkcl_leash::bkcl_Heard| {
                if let Err(err) = self.bkcrg_heed(heard) {
                    grievance.get_or_insert(err);
                }
            };
            attend(cadence, &mut heed)
        };

        let run = match attended {
            Ok(run) => run,
            Err(err) => return Err(self.throat.zbkcv_abandon(err)),
        };

        let (verdict, landed) = self.zbkcrg_verdict(&run);
        // A FETCH THAT LANDED IS QUIET, on the launch mark's own ground: the
        // door says what the fetches laid once they have all run.
        let spoken = !(self.act == zbkcrg_Act::Fetch && landed) || self.throat.verbose;
        self.throat.zbkcv_close(&verdict, spoken)?;

        if let Some(err) = grievance {
            return Err(err);
        }

        Ok((run, landed))
    }

    /// The verdict line the act closes on, and whether it landed.
    ///
    /// THE BUILD'S OWN CLOSING RECORD IS THE GROUND, the exit beside it. A build
    /// landed where cargo exited clean, the stream was heard whole, and the
    /// build-finished record — where cargo spoke one — did not say otherwise.
    /// A RUN THAT DID NOT FINISH IS SAID AS SUCH and never as a count of what
    /// was built, on `bkcv_unfinished`'s honesty rule.
    pub(crate) fn zbkcrg_verdict(&self, run: &crate::bkcl_leash::bkcl_Run) -> (String, bool) {
        let depth = match self.throat.hist.as_deref() {
            Some(path) => format!(
                "; the depth is at {}",
                path, //
            ),
            None => String::new(),
        };

        if let Some(cut) = run.cut.as_deref() {
            return (
                format!(
                    "RED: the stream was cut before cargo finished ({}){}",
                    cut,
                    depth, //
                ),
                false,
            );
        }

        let Some(code) = run.code else {
            return (
                format!(
                    "RED: a signal took cargo, which left no exit code{}",
                    depth, //
                ),
                false,
            );
        };

        match self.act {
            zbkcrg_Act::Build if code == 0 && self.finished != Some(false) => (
                format!(
                    "green: built, {} artifact(s), {} warning(s)",
                    self.artifacts,
                    self.warnings, //
                ),
                true,
            ),
            zbkcrg_Act::Build => (
                format!(
                    "RED: did not build, {} error(s), {} warning(s), cargo exited {}{}",
                    self.errors,
                    self.warnings,
                    code,
                    depth, //
                ),
                false,
            ),
            zbkcrg_Act::Fetch if code == 0 => (
                "green: cargo holds every package the lock names".to_string(),
                true,
            ),
            zbkcrg_Act::Fetch => (
                format!(
                    "RED: the fetch did not land, {} error(s), cargo exited {}{}",
                    self.errors,
                    code,
                    depth, //
                ),
                false,
            ),
            zbkcrg_Act::Lock if code == 0 => ("green: the lock was derived".to_string(), true),
            zbkcrg_Act::Lock => (
                format!(
                    "RED: the lock was not derived, cargo exited {}{}",
                    code,
                    depth, //
                ),
                false,
            ),
        }
    }
}

// eof
