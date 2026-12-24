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
//! The voice — the tenant's streams consumed live and rendered as the door's
//! own: the heartbeat, one line per failing case, and the verdict.
//!
//! TWO DESTINATIONS, AND THE DIAL MOVES ONLY ONE. What goes onto the console is
//! the voice: a liveness mark while the run proceeds, a bounded line per
//! failure, and a verdict. What goes into the record is the child's WHOLE
//! stream interleaved with the door's own marks. The verbosity dial moves the
//! console and never the record, and the liveness mark is never written to the
//! record at all — a heartbeat is a fact about a terminal watching, and a
//! re-read log has nothing to be live about.
//!
//! THE RECORD IS THE SUBSTRATE'S LOG FAMILY AND THE KENNEL WRITES IT. A kennel
//! tabtarget declares the own-log mode, so the dispatch composes the three
//! names, writes them into its file, and creates nothing; all three members are
//! written here or none is. The three curation dicta are implemented from the
//! substrate's own words rather than by shelling to its curators: the kennel is
//! a coordinator that owns its stream, and a record assembled by calling back
//! into bash would put the mode's whole point behind the thing it replaces.
//!
//! WHY THE COUNTS ARE THE KENNEL'S AND THE VERDICT IS THE EXIT CODE. Parsing
//! yields the per-case lines and nothing else. A runner's summary is prose that
//! changes between versions, and the standard harness prints one summary PER
//! TEST BINARY — so a door reading a summary for its verdict would report the
//! last binary's opinion of the whole suite. The exit code is the verdict
//! because the kennel owns the invocation and no pipe stands in the way.

use crate::bkco_output;
use crate::bkcrj_journal::bkcrj_Record;
use crate::bkcro_tongue::{
    bkcro_Outcome,
    bkcro_Tally,
    bkcro_case,
    zbkcro_recapitulates, //
};

/// The three members the dispatch composed and wrote into its file. Composed by
/// nobody here, per the family's law that a writer downstream of dispatch writes
/// to the paths it was handed. The historical member stands in the file wherever
/// a log exists; the last and same members stand there under the own-log mode
/// alone, so the PAIR is the mode's declaration.
pub const BKCV_LOG_LAST_VAR: &str = "BURD_LOG_LAST";

pub const BKCV_LOG_SAME_VAR: &str = "BURD_LOG_SAME";

pub const BKCV_LOG_HIST_VAR: &str = "BURD_LOG_HIST";

/// The position line the historical member's second line carries, and the
/// ephemeral directory the normalized member replaces.
pub const BKCV_GIT_CONTEXT_VAR: &str = "BURD_GIT_CONTEXT";

pub const BKCV_TEMP_DIR_VAR: &str = "BURD_TEMP_DIR";

/// The dispatch's two readings of one instant: a LOCAL stamp and the epoch
/// seconds, taken from a single `date` call and written together.
pub const BKCV_NOW_STAMP_VAR: &str = "BURD_NOW_STAMP";

pub const BKCV_NOW_EPOCH_VAR: &str = "BURD_NOW_EPOCH";

/// The position line a record names where the dispatch wrote no git context.
pub(crate) const ZBKCV_GIT_UNAVAILABLE: &str = "git-unavailable";

/// The literal the normalized member puts where the ephemeral directory stood.
pub(crate) const ZBKCV_EPHEMERAL: &str = "BURD_EPHEMERAL_DIR";

/// The marker whose line the normalized member drops whole.
pub(crate) const ZBKCV_VOLATILE: &str = "VOLATILE";

/// The digest line that closes the historical member.
pub(crate) const ZBKCV_CHECKSUM_LEAD: &str = "Same log checksum: ";

/// Whether this process has already opened the log family once.
///
/// PROCESS-WIDE AND NOT PER DOOR, for the reason the open states: what must
/// happen once is the TRUNCATION of a family the dispatch composed for the
/// whole invocation, and only the process knows whether that has happened yet.
pub(crate) static ZBKCV_OPENED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// How often the voice marks that it is alive, absent anything to say.
pub const BKCV_CADENCE: std::time::Duration = std::time::Duration::from_secs(10);

/// Where a voice's console lines go: one line at a time, in the order spoken.
///
/// A VALUE AND NOT A CALL SITE, so a hurdle reads what a voice said without
/// capturing the process's own stdout, which every hurdle thread shares. The
/// doors hand the substrate's voice throat; nothing else is handed outside a
/// hurdle.
pub(crate) type zbkcv_Console = Box<dyn FnMut(&str)>;

/// The console every door's voice speaks onto: stdout, flushed per line.
pub(crate) fn zbkcv_stdout() -> zbkcv_Console {
    Box::new(|line: &str| bkco_output::bkco_voice(line))
}

/// What every voice holds whatever it is reading: the record, the console, and
/// the cadence the console's silence is measured on.
///
/// ONE THROAT FOR EVERY READER. A suite and a build read different shapes off
/// their child, and nothing else about them differs: both write the child's
/// whole stream into the record, both mark the console's silence on the same
/// cadence, and both send a reader to the same depth. Held once, the two cannot
/// come to keep the record or the heartbeat differently.
pub(crate) struct zbkcv_Throat {
    pub(crate) record: Option<bkcrj_Record>,
    pub(crate) hist: Option<String>,
    pub(crate) verbose: bool,
    began: std::time::Instant,
    /// When the CONSOLE last carried anything — a case line, a failure, a mark.
    /// The cadence is measured from here and never from the child.
    spoke: std::time::Instant,
    /// How long the console may stay silent before the voice marks that the run
    /// is alive.
    pub(crate) cadence: std::time::Duration,
    console: zbkcv_Console,
}

impl zbkcv_Throat {
    pub(crate) fn zbkcv_new(
        record: Option<bkcrj_Record>,
        hist: Option<String>,
        cadence: std::time::Duration,
        console: zbkcv_Console,
    ) -> zbkcv_Throat {
        zbkcv_Throat {
            record,
            hist,
            verbose: bkco_output::bkco_verbose(),
            began: std::time::Instant::now(),
            spoke: std::time::Instant::now(),
            cadence,
            console,
        }
    }

    /// One line into the record, where a record stands, and nowhere else.
    pub(crate) fn zbkcv_write(&mut self, line: &str) -> Result<(), String> {
        match self.record.as_mut() {
            Some(record) => record.bkcrj_write(line),
            None => Ok(()),
        }
    }

    pub(crate) fn zbkcv_say(&mut self, line: &str) {
        (self.console)(line);
        self.spoke = std::time::Instant::now();
    }

    /// The liveness mark, where the console has been silent a whole cadence.
    ///
    /// THE CADENCE IS MEASURED FROM THE CONSOLE AND NEVER FROM THE CHILD, and
    /// getting this backwards is the failure the mark exists to prevent. A
    /// green suite streams a line per case and a build a line per crate, so the
    /// CHILD is never silent — but in the quiet flavor none of that reaches the
    /// console, and what the operator has in front of them is a blank screen
    /// for as long as the run takes. A mark keyed on the child falling quiet is
    /// a mark that never fires on exactly the run that needed it. Fifty seconds
    /// of a green 1758-case suite is the specimen this was found on.
    pub(crate) fn zbkcv_pulse(&mut self) {
        if self.spoke.elapsed() >= self.cadence {
            self.zbkcv_mark();
        }
    }

    /// The liveness mark: a heartbeat on a cadence, never a per-case dot, every
    /// mark flushed.
    ///
    /// A RUN THAT IS TALKING IS NOT ALSO TOLD IT IS ALIVE. The mark answers the
    /// CONSOLE'S silence, so a verbose run rendering a line per case never
    /// carries one — there is nothing to reassure anybody about — while a quiet
    /// run carries one every cadence however loud its child is.
    ///
    /// IT IS NEVER WRITTEN TO THE RECORD. A heartbeat is a fact about a terminal
    /// watching rather than about the run, and a re-read log has nothing to be
    /// live about.
    fn zbkcv_mark(&mut self) {
        let mark = format!(
            "  · {}s",
            self.began.elapsed().as_secs(), //
        );
        self.zbkcv_say(&mark);
    }

    /// Where a line about a failure sends its reader: the record's path, or a
    /// clause saying none stands rather than an empty column.
    pub(crate) fn zbkcv_beside(&self) -> String {
        match self.hist.as_deref() {
            Some(path) => path.to_string(),
            None => "(no hist file: this dispatch composed none)".to_string(),
        }
    }

    /// Close the record over a run the leash could not attend, answering the
    /// refusal for the door to report.
    ///
    /// THE RECORD IS CLOSED EVEN HERE. What the child said before the leash
    /// lost it is already written, and a family left open carries no digest and
    /// no line saying why it stops. The console is the door's, which reports the
    /// refusal itself.
    pub(crate) fn zbkcv_abandon(mut self, refusal: String) -> String {
        if let Some(mut record) = self.record.take() {
            let closed = record
                .bkcrj_write(&format!(
                    "RED: the run could not be attended: {}",
                    refusal, //
                ))
                .and_then(|()| record.bkcrj_close());
            if let Err(err) = closed {
                return format!(
                    "{}; the three members could not be closed: {}",
                    refusal,
                    err, //
                );
            }
        }
        refusal
    }

    /// Close the throat: the verdict into the record, onto the console where
    /// `spoken`, and the record's digest onto the historical member.
    pub(crate) fn zbkcv_close(mut self, verdict: &str, spoken: bool) -> Result<(), String> {
        if spoken {
            (self.console)(verdict);
        }

        if let Some(mut record) = self.record.take() {
            record.bkcrj_write(verdict)?;
            record.bkcrj_close()?;
        }

        Ok(())
    }
}

/// The whole rendering of one suite launch: the record written, the console
/// spoken, the tally counted.
pub struct bkcv_Voice {
    throat: zbkcv_Throat,
    tongue: String,
    tally: bkcro_Tally,
    /// Cases already counted, kept only where the tongue recapitulates and its
    /// names are unique within a run.
    counted: std::collections::BTreeSet<String>,
}

impl bkcv_Voice {
    /// Open the voice for one launch, writing the invocation into the record.
    pub fn bkcv_open(
        dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
        tongue: &str,
        invocation: &str,
    ) -> Result<bkcv_Voice, String> {
        Ok(bkcv_Voice::zbkcv_with(
            tongue,
            bkcrj_Record::bkcrj_open(dispatch, invocation)?,
            bkcrj_Record::bkcrj_hist_path(dispatch),
        ))
    }

    /// The voice over a record already opened, and the path a failure line
    /// sends its reader to.
    pub(crate) fn zbkcv_with(
        tongue: &str,
        record: Option<bkcrj_Record>,
        hist: Option<String>,
    ) -> bkcv_Voice {
        bkcv_Voice {
            throat: zbkcv_Throat::zbkcv_new(record, hist, BKCV_CADENCE, zbkcv_stdout()),
            tongue: tongue.to_string(),
            tally: bkcro_Tally::default(),
            counted: std::collections::BTreeSet::new(),
        }
    }

    /// Write one of the door's own marks into the record, saying nothing on the
    /// console. The record holds the child's stream interleaved with these; the
    /// console holds the voice alone.
    pub fn bkcv_mark(&mut self, line: &str) -> Result<(), String> {
        self.throat.zbkcv_write(line)
    }

    /// Take one thing heard from the child.
    pub fn bkcv_heed(&mut self, heard: crate::bkcl_leash::bkcl_Heard) -> Result<(), String> {
        // The cadence's law stands at `zbkcv_Throat::zbkcv_pulse`.
        if let crate::bkcl_leash::bkcl_Heard::Said(line) = &heard {
            let line = line.clone();
            self.zbkcv_said(&line)?;
        }

        // The lull arm carries no work of its own: its whole job is to WAKE this
        // loop when the child is silent, so the check below is reached at all.
        // A child that says nothing for a minute and one that says everything
        // are the same case from the console's side, and they take the same
        // road here.
        self.throat.zbkcv_pulse();

        Ok(())
    }

    fn zbkcv_said(&mut self, line: &str) -> Result<(), String> {
        // INTO THE RECORD GOES THE CHILD'S WHOLE STREAM, whatever the console is
        // shown. The dial moves the console and never the record.
        self.throat.zbkcv_write(line)?;

        if let Some(case) = bkcro_case(&self.tongue, line)? {
            // A CASE THE RUNNER REPEATS IS STILL ONE CASE, counted once and
            // reported once. Held only where the tongue's names are unique
            // within a run; see the membrane above for why the other runner
            // must not be treated this way.
            if zbkcro_recapitulates(&self.tongue) && !self.counted.insert(case.name.clone()) {
                return Ok(());
            }

            // A SKIPPED CASE IS COUNTED APART AND NEVER AS DRIVEN, so it adds
            // nothing a reader would take for work done and cannot silence the
            // hollow gate.
            match case.outcome {
                bkcro_Outcome::Passed => {
                    self.tally.ran += 1;
                    self.tally.passed += 1;
                }
                bkcro_Outcome::Failed => {
                    self.tally.ran += 1;
                    self.tally.failed.push(case.name.clone());
                }
                bkcro_Outcome::Skipped => self.tally.skipped.push(case.name.clone()),
            }

            // THE QUIET FLAVOR SPEAKS ONLY OF FAILURE, and speaks of it once per
            // case with the depth at a path. An agent reading test output pays
            // for every line out of its working context, so failure output is
            // bounded exactly as green output is. A skipped case is said by the
            // verdict, which names every one.
            if self.throat.verbose {
                self.throat.zbkcv_say(&format!(
                    "  {} {}",
                    match case.outcome {
                        bkcro_Outcome::Passed => "pass",
                        bkcro_Outcome::Failed => "FAIL",
                        bkcro_Outcome::Skipped => "skip",
                    },
                    case.name, //
                ));
            } else if case.outcome == bkcro_Outcome::Failed {
                let failure = self.zbkcv_failure(&case.name);
                self.throat.zbkcv_say(&failure);
            }
        }

        Ok(())
    }

    /// One bounded line for a failing case, with the depth at a path beside it.
    /// A launch outside a logging dispatch has no path to send a reader to, and
    /// says so rather than printing an empty column.
    fn zbkcv_failure(&self, name: &str) -> String {
        format!(
            "  FAIL {}  {}",
            name,
            self.throat.zbkcv_beside(), //
        )
    }

    /// Close the record over a run the leash could not attend, answering the
    /// refusal for the door to report (`zbkcv_Throat::zbkcv_abandon`).
    pub fn bkcv_abandon(self, refusal: String) -> String {
        self.throat.zbkcv_abandon(refusal)
    }

    /// Close the voice: the verdict onto the console, the record's digest onto
    /// the historical member. The verdict's own law stands at `zbkcv_verdict`.
    pub fn bkcv_close(self, run: &crate::bkcl_leash::bkcl_Run) -> Result<bkcro_Tally, String> {
        let verdict = zbkcv_verdict(
            &self.tally,
            run.code,
            run.cut.as_deref(),
            self.throat.hist.as_deref(),
        );

        self.throat.zbkcv_close(&verdict, true)?;

        Ok(self.tally)
    }
}

/// How a run ended short of finishing, in the words a red line carries, or
/// `None` for a runner that finished — green, or red with its failing cases
/// reported.
///
/// A RUN THAT DID NOT FINISH CARRIES NO COUNT AS ITS OWN. What the kennel heard
/// before the end is said as heard, and never as how many passed: forty cases
/// heard passing ahead of a runner that died are forty cases nobody knows the
/// rest of, and a line reading forty passed reads as a suite that did.
///
/// THE EXIT IS NAMED, because it is the one fact that parts a compile that
/// refused from a process that ended itself inside its hold, and a reader
/// without it digs a log to learn which. A red exit with no failing case
/// recognized may still be a membrane fallen behind its runner; the depth the
/// verdict sends its reader to is what settles that.
pub fn bkcv_unfinished(
    code: Option<i32>,
    cut: Option<&str>,
    tally: &bkcro_Tally,
) -> Option<String> {
    if let Some(cut) = cut {
        return Some(format!(
            "the stream was cut before the runner finished ({}), {} case(s) heard ahead of the cut",
            cut,
            tally.ran, //
        ));
    }

    match code {
        None => Some(format!(
            "a signal took the runner, which left no exit code, {} case(s) heard before it ended",
            tally.ran, //
        )),
        Some(code) if code != 0 && tally.failed.is_empty() => Some(format!(
            "the runner ended on exit {} without reporting a failing case — it refused or died — {} \
             case(s) heard before it ended",
            code, tally.ran, //
        )),
        Some(_) => None,
    }
}

/// The verdict line a launch closes on, over what the kennel counted and how the
/// child ended.
///
/// THE VERDICT IS THE EXIT CODE'S AND THE COUNTS ARE THE KENNEL'S. The exit
/// code decides green or red, because the kennel owns the invocation and no
/// pipe stands in the way; the counts are what this door itself saw reported,
/// never a summary read back off the child. A CUT STREAM IS RED OVER A CLEAN
/// EXIT, since the counts it would print were taken over half a run.
///
/// A SKIPPED CASE IS NAMED AND MOVES NOTHING. Where a tenant reported any, a
/// clause after the counts names each one, on the unhitched course's precedent
/// at the walks; the exit decides green or red exactly as it would without them.
pub(crate) fn zbkcv_verdict(
    tally: &bkcro_Tally,
    code: Option<i32>,
    cut: Option<&str>,
    hist: Option<&str>,
) -> String {
    let skipped = zbkcv_skipped_said(&tally.skipped);

    match bkcv_unfinished(code, cut, tally) {
        Some(clause) => match hist {
            Some(path) => format!(
                "RED: {}{}; the depth is at {}",
                clause,
                skipped,
                path, //
            ),
            None => format!(
                "RED: {}{}",
                clause,
                skipped, //
            ),
        },
        None => format!(
            "{}: {} ran, {} passed, {} failed{}",
            if code == Some(0) { "green" } else { "RED" },
            tally.ran,
            tally.passed,
            tally.failed.len(),
            skipped, //
        ),
    }
}

/// The clause a verdict carries where a tenant skipped cases, and nothing where
/// it skipped none: each skipped case by name, counted apart from what ran.
fn zbkcv_skipped_said(skipped: &[String]) -> String {
    if skipped.is_empty() {
        String::new()
    } else {
        format!(
            "; {} case(s) skipped and not counted as run: {}",
            skipped.len(),
            skipped.join(", "), //
        )
    }
}

// eof
