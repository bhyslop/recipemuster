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

//! The tongues a runner speaks and the reading of one case off a line of it:
//! nextest's, the standing harness's, pytest's and the kennel's own pass-fail
//! tongue, each read by the exact shape it prints and declining every other.
//!
//! A LINE IS READ BY ITS OWN TONGUE OR NOT AT ALL. An undeclared tongue refuses
//! rather than falling back, and a reader never takes a line another runner
//! printed.

/// What the kennel counted for itself while the child spoke.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct bkcro_Tally {
    /// Cases the recognizer saw reported, whatever their outcome.
    pub ran: usize,
    /// Cases reported as having passed.
    pub passed: usize,
    /// The names of the cases reported as having failed, in the order seen.
    pub failed: Vec<String>,
    /// The names of the cases a tenant reported skipped, in the order seen.
    /// COUNTED APART AND NEVER AS DRIVEN: a skipped case adds nothing to `ran`,
    /// `passed` or `failed`, so a run whose every case skipped counted nothing
    /// and reads hollow.
    pub skipped: Vec<String>,
}

/// How a recognizer read one case's outcome.
///
/// THREE VALUES, AND THE THIRD IS A ROUGH EDGE CARRIED IN THE OPEN. Only the
/// kennel's own tongue reports a skip; the three foreign recognizers step over
/// their runners' skip words on their membranes' own rulings, so they answer
/// passed or failed alone. A skip is named in the verdict so it stays legible,
/// and it never moves the exit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum bkcro_Outcome {
    Passed,
    Failed,
    Skipped,
}

/// One case as a recognizer read it off the child's stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct bkcro_Case {
    /// The case's full name as the runner spelled it.
    pub name: String,
    /// What the runner reported of it.
    pub outcome: bkcro_Outcome,
}

/// The output shapes the kennel recognizes, as a collar's tongue field declares
/// them. The collar says which; nothing here is inferred from the runner, a
/// runner being askable for an output shape other than its own.
pub const BKCRO_TONGUE_NEXTEST: &str = "bknre_nextest";

pub const BKCRO_TONGUE_HARNESS: &str = "bknre_harness";

/// The kennel's own tongue, which an app collar declares to be attended: one
/// bare line per case, a verdict word and then the case name. Admitted on an app
/// alone, the suite tongues being its runners' shapes.
pub const BKCRO_TONGUE_PASSFAIL: &str = "bknre_passfail";

/// The python family's tongue, CITED FROM THE FAMILY THAT DECLARES IT rather
/// than spelled again here. The two rust tongues are spelled twice across this
/// crate already — once where a runner is chosen and once where its shape is
/// read — and the estate tolerates that because uniqueness lives in the value
/// with its owning variable. It is not worth a third: the python family's
/// roster is the one a collar is validated against, so a spelling that drifted
/// from it would admit a tongue no collar could declare.
pub const BKCRO_TONGUE_PYTEST: &str = crate::bkcx_python::BKCX_TONGUE_PYTEST;

/// Read one line of a NEXTEST run and answer the case it reports, if it reports
/// one.
///
/// ---- PALISADE MEMBRANE ----
///
/// FOREIGN SIGNATURE. cargo-nextest renders each finished case as a status word,
/// a bracketed duration, a parenthesised ordinal, the binary id, and the case's
/// full name:
///
/// ```text
///         PASS [   0.003s] ( 1/24) vof vofc_registry::tests::vofc_prefix_matching
/// ```
///
/// The status word is what this reads; the ordinal and the duration are stepped
/// over without being interpreted, and the binary id and name are rejoined as
/// the case's spelling.
///
/// WHY A MEMBRANE AT ALL. This is console prose, not a contract. Nextest offers
/// a machine-readable form, but it is behind an unstable flag at the version the
/// estate pins, so reading the rendered line is the honest option and the bend
/// is contained here.
///
/// ABSORB ONLY THE SURVEYED SIGNATURE. A line whose first word is not one of the
/// statuses below is not a case and yields nothing — no guessing from shape, no
/// falling back on position. The summary line is deliberately outside the
/// signature: the verdict is the exit code and never a parse.
///
/// RETIREMENT CONDITION. Retire this membrane when nextest's machine-readable
/// output leaves unstable and the kennel can ask for it by a supported flag.
/// The captured log this was written against stands at
/// `hist-bkmw-m-sh-20260905-195448-1382748-22.txt`, a green drive of `suite-vof`
/// taken at seat 0d2ba2bb16998a435150dc08e83c7df3f474b876; compare a future
/// nextest's rendering against it before trusting this reader.
fn zbkcro_nextest_case(line: &str) -> Option<bkcro_Case> {
    let mut words = line.split_whitespace();
    let status = words.next()?;

    let outcome = match status {
        "PASS" => bkcro_Outcome::Passed,
        "FAIL" | "TIMEOUT" | "SIGSEGV" | "ABORT" => bkcro_Outcome::Failed,
        // LEAK is a passing case whose process left something behind, and SLOW
        // is a progress notice about a case still running rather than a report
        // of one finished. Neither is a verdict and both are stepped over: a
        // SLOW counted as a case would count the same case twice when it later
        // reports for real.
        _ => return None,
    };

    // The duration and the ordinal are stepped over as SHAPE rather than read.
    // They are what tells a case line from a stray line beginning with the same
    // word, so their presence is checked and their content is not.
    let duration = words.next()?;
    if !duration.starts_with('[') {
        return None;
    }
    // The bracket may close on the same word or a later one, the duration being
    // right-aligned inside it.
    let mut closed = duration.ends_with(']');
    while !closed {
        closed = words.next()?.ends_with(']');
    }

    let ordinal = words.next()?;
    if !ordinal.starts_with('(') {
        return None;
    }
    let mut counted = ordinal.ends_with(')');
    while !counted {
        counted = words.next()?.ends_with(')');
    }

    let rest: Vec<&str> = words.collect();
    if rest.is_empty() {
        return None;
    }

    Some(bkcro_Case {
        name: rest.join(" "),
        outcome,
    })
}

/// Read one line of a STANDARD HARNESS run and answer the case it reports, if it
/// reports one.
///
/// ---- PALISADE MEMBRANE ----
///
/// FOREIGN SIGNATURE. libtest renders each finished case as the word `test`, the
/// case's full name, an ellipsis, and an outcome word:
///
/// ```text
/// test butw_the_whistle_refuses_an_uncommitted_seat_and_names_the_remedy ... ok
/// ```
///
/// THE SUMMARY LINE WEARS THE SAME FIRST WORD and must not be read as a case:
///
/// ```text
/// test result: ok. 1 passed; 0 failed; 0 ignored; ...
/// ```
///
/// It is excluded by the separator rather than by pattern-matching its text —
/// a summary carries no ` ... `, so the exclusion holds however the summary's
/// own wording changes.
///
/// WHY A MEMBRANE AT ALL. libtest's JSON output is nightly-only, so at the
/// channel this estate pins there is no stable machine-readable form to render
/// from and the console text is what there is.
///
/// ABSORB ONLY THE SURVEYED SIGNATURE. `ignored` is neither passed nor failed
/// and is not a case this counts: the kennel has no skip, so a case the runner
/// declined to run is not a case that ran. It is stepped over here and the
/// narrowing is the collar's to declare.
///
/// ONE SUMMARY PER TEST BINARY, which is the reason this reader yields cases and
/// never a tally. A harness run over a manifest launches one binary per target
/// and each prints its own `test result:` line, so a door that took a summary
/// for the run's verdict would report the last binary's opinion of all of them.
///
/// RETIREMENT CONDITION. Retire this membrane when libtest's structured output
/// is stable on the pinned channel. The captured log this was written against
/// stands at `hist-bkmw-m-sh-20260905-195642-1406080-666.txt`, a green drive of
/// `suite-buk` at seat 8af0e16658dc8d44543bff57c90f021621343148, with the red
/// drive that shaped the failure half at
/// `hist-bkmw-m-sh-20260905-195457-1385227-410.txt`.
fn zbkcro_harness_case(line: &str) -> Option<bkcro_Case> {
    let body = line.strip_prefix("test ")?;

    // THE SEPARATOR IS WHAT PARTS A CASE FROM THE SUMMARY, and it is sought from
    // the RIGHT: a case name cannot contain it, but seeking from the left would
    // still be a guess about a name, and the outcome is always last.
    let (name, outcome) = body.rsplit_once(" ... ")?;

    let outcome = match outcome.trim() {
        "ok" => bkcro_Outcome::Passed,
        "FAILED" => bkcro_Outcome::Failed,
        // `ignored` and the bench forms are outside the surveyed signature.
        _ => return None,
    };

    if name.trim().is_empty() {
        return None;
    }

    Some(bkcro_Case {
        name: name.trim().to_string(),
        outcome,
    })
}

/// Read one line of the kennel's OWN tongue and answer the case it reports, if
/// it reports one.
///
/// THE KENNEL'S OWN DIALECT AND NO FOREIGN SIGNATURE, so it carries no membrane:
/// the grammar is ruled here rather than surveyed off a neighbour's rendering.
/// A case line opens on a verdict word — exactly `pass`, `fail` or `skip` — then
/// one space, and the case name is the rest of the line, trimmed and never
/// empty:
///
/// ```text
/// pass the position is forty hex characters
/// skip a case skipped on purpose
/// ```
///
/// ANY OTHER LINE IS NOT A CASE AND YIELDS NOTHING — a line opening on any other
/// word, on whitespace, or on a verdict word with no name behind it. A tenant
/// speaking this tongue is free to print whatever else it likes around its case
/// lines, and the record keeps it all.
///
/// THE SKIP WORD IS A TENANT'S ROUGH EDGE and never a word of the test dialect:
/// a skipped case is counted apart and named in the verdict so it stays legible,
/// until the skip is ruled up front.
fn zbkcro_passfail_case(line: &str) -> Option<bkcro_Case> {
    let (word, name) = line.split_once(' ')?;

    let outcome = match word {
        "pass" => bkcro_Outcome::Passed,
        "fail" => bkcro_Outcome::Failed,
        "skip" => bkcro_Outcome::Skipped,
        _ => return None,
    };

    let name = name.trim();
    if name.is_empty() {
        return None;
    }

    Some(bkcro_Case {
        name: name.to_string(),
        outcome,
    })
}

/// Read one line of a PYTEST run and answer the case it reports, if it reports
/// one.
///
/// ---- PALISADE MEMBRANE ----
///
/// FOREIGN SIGNATURE. Under its verbose flag pytest renders each finished case
/// as the node id, an outcome word in capitals, and a right-aligned percentage
/// in brackets:
///
/// ```text
/// tests/test_alpha.py::test_one PASSED                                     [ 25%]
/// tests/test_beta.py::test_red FAILED                                      [100%]
/// ```
///
/// THE SHORT SUMMARY WEARS THE SAME WORDS IN THE OTHER ORDER and must not be
/// read as a second report of the same case:
///
/// ```text
/// FAILED tests/test_beta.py::test_red - assert 1 == 2
/// ```
///
/// It is excluded by the ORDER rather than by matching its text — the outcome
/// stands second here and first there — so the exclusion holds however the
/// summary's own wording changes. That parting is load-bearing: pytest prints
/// the summary for every failing case, so a reader that took both would count
/// each failure twice and report a tally its own runner disagrees with.
///
/// THE PERCENTAGE IS CHECKED AS SHAPE AND NEVER READ. It is what tells a case
/// line from a stray line carrying a capitalized word, so its presence is
/// required and its content is not.
///
/// WHY A MEMBRANE AT ALL. This is console prose, not a contract. pytest offers
/// machine-readable output only through a plugin the kennel does not
/// provision — and the kennel provisions nothing it spawns — so the rendered
/// line is the honest option and the bend is contained here.
///
/// WHY THE RUN IS SPELLED VERBOSE AT ALL. pytest's default output is a row of
/// dots carrying no name, so a tally taken from it could count cases but never
/// name a failing one — and the bounded failure line, which is the whole of what
/// the quiet flavor says, has nothing to print. The verbose flag is what makes a
/// python course readable by the same reader the two rust tongues answer to
/// (`bkci_pipeline::bkci_pytest_listing` carries the listing's own half).
///
/// ABSORB ONLY THE SURVEYED SIGNATURE. `SKIPPED`, `XFAIL` and `XPASS` are
/// stepped over on the harness membrane's own ruling: the kennel has no skip, so
/// a case the runner declined to run is not a case that ran, and an expectation
/// about a failure is not a verdict on one. `ERROR` IS COUNTED AS A FAILURE
/// rather than stepped over — it is pytest's word for a case whose setup died,
/// which is a case that did not pass, and dropping it would let a suite whose
/// fixtures collapsed report as having run nothing.
///
/// RETIREMENT CONDITION. Retire this membrane when the kennel renders from a
/// machine-readable pytest report it can ask for without provisioning a plugin.
/// The captured log this was written against stands at
/// `hist-bkmw-k-sh-20260910-145316-1350227-453.txt`, a mixed green-and-red drive
/// of the capture lure at seat ace9b08ec84a229f4c57372371c514705c6ad789, which
/// carries the four case lines above and the short summary beneath them.
fn zbkcro_pytest_case(line: &str) -> Option<bkcro_Case> {
    let trimmed = line.trim_end();

    // THE PERCENTAGE IS SOUGHT FROM THE RIGHT, the node id being free to carry
    // almost anything and the bracket never being part of one.
    let closed = trimmed.strip_suffix("%]")?;
    let opened = closed.rfind('[')?;

    let body = trimmed[..opened].trim_end();

    // The ordinal's interior is shape and is checked as such: a right-aligned
    // integer and nothing else.
    let percent = &closed[opened + 1..];
    if percent.trim().is_empty() || !percent.trim().chars().all(|one| one.is_ascii_digit()) {
        return None;
    }

    let (name, outcome) = body.rsplit_once(char::is_whitespace)?;

    let outcome = match outcome.trim() {
        "PASSED" => bkcro_Outcome::Passed,
        "FAILED" | "ERROR" => bkcro_Outcome::Failed,
        // Outside the surveyed signature, on the ruling stated above.
        _ => return None,
    };

    let name = name.trim();
    if name.is_empty() {
        return None;
    }

    Some(bkcro_Case {
        name: name.to_string(),
        outcome,
    })
}

/// Whether a tongue reports a case MORE THAN ONCE in one run, and may therefore
/// be counted by name.
///
/// ---- PALISADE MEMBRANE ----
///
/// FOREIGN SIGNATURE. Nextest renders a failing case twice: once inline as it
/// finishes, and once again in the recapitulation it prints beneath its summary.
/// Counted naively that is two cases, and the door then reports a tally its own
/// runner disagrees with — 26 where nextest said 25 — while printing the
/// operator two identical failure lines for one failure.
///
/// WHY THE REMEDY IS BY NAME, AND WHY ONLY HERE. Nextest qualifies every case
/// with its binary id (`vof::vofx_plant vofx_the_planted_case_fails`), so a name
/// is unique within a run and a repeat of one is a repeat of the case. THE
/// STANDARD HARNESS DOES NOT: it prints a bare case name, and two test binaries
/// of one manifest may each hold a case of the same name — so deduplicating
/// there would silently undercount two real cases as one. That is why this is a
/// property of the tongue rather than a rule of the voice, and why the voice may
/// not simply count distinct names.
///
/// RETIREMENT CONDITION. Retire this membrane when the kennel renders from
/// nextest's machine-readable output, where each case is reported once as data.
/// The captured log this was written against is
/// `hist-bkmw-m-sh-20260905-200936-2048454-747.txt`, a planted-red drive of
/// `suite-vof` at seat 2cab0e7eb60b5a1b1f72ccf6645016dbf8565b87, which carries
/// the same FAIL line at its line 25 and again at its line 55.
pub(crate) fn zbkcro_recapitulates(tongue: &str) -> bool {
    tongue == BKCRO_TONGUE_NEXTEST
}

/// Read one line under the tongue the collar declared.
///
/// THE COLLAR ELECTS, AND AN UNDECLARED TONGUE IS A REFUSAL RATHER THAN A GUESS.
/// A door that fell back on a default when it did not recognize the word would
/// render a suite's cases under the wrong reader and report a green run as
/// having no cases at all.
pub fn bkcro_case(tongue: &str, line: &str) -> Result<Option<bkcro_Case>, String> {
    match tongue {
        BKCRO_TONGUE_NEXTEST => Ok(zbkcro_nextest_case(line)),
        BKCRO_TONGUE_HARNESS => Ok(zbkcro_harness_case(line)),
        BKCRO_TONGUE_PYTEST => Ok(zbkcro_pytest_case(line)),
        BKCRO_TONGUE_PASSFAIL => Ok(zbkcro_passfail_case(line)),
        other => Err(format!(
            "the collar declares the tongue '{}', which is no output shape the kennel \
             recognizes — it renders what a collar says and infers none, so a value outside \
             the declared roster names a reader nobody wrote",
            other, //
        )),
    }
}

// eof
