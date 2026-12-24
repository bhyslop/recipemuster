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

//! What mush spells over a python suite: pytest's listing of the cases a
//! project holds, and the run that races them.
//!
//! THE LISTING IS PYTEST'S OWN, READ BACK. A suite's cases are named by asking
//! pytest to collect them, and the run is spelled from the same pieces, so the
//! names a selection narrows over are the names the run reports.

use crate::bkcra_palisade::ZBKCRA_UV_PROJECT;
use crate::bkcre_resolve::BKCRE_TARGET_MANIFEST;
use crate::bkcrs_seat::{
    bkcrs_Posture,
    bkcrs_Seat,
    bkcrs_borne,
    bkcrs_stated, //
};
use crate::bkcx_python::{
    bkcx_Collar,
    bkcx_at, //
};
use std::ffi::OsString;
use std::path::Path;

/// The token a suite collar carries where the target is the whole project's
/// tests rather than one named node.
///
/// THE RUST FAMILY'S OWN TOKEN, READ FROM HERE RATHER THAN RESPELLED. What it
/// says is that the field is DECLARED and not omitted, which is a fact about the
/// collar genus and not about cargo; a second spelling under this family would
/// carry one meaning at two tokens.
pub const BKCRY_TARGET_PROJECT: &str = BKCRE_TARGET_MANIFEST;

////////////////////////////////////////////////////////////////////////////////
// The launch
//
// What mush spells over a python collar. The four steps are the launch
// envelope's own and the kennel's matching dialect is unchanged; what stands
// here is the pieces this tenant answers with — uv's verbs, pytest's flags, and
// where an entry point stands.

/// uv's own verb for running a program inside a project's environment.
///
/// The spelling is uv's own, declared as a xenonym spelling line under that
/// authority's carrier, which is where the ruling lives now; VOr_9ww honours the
/// carrier and stands the value down.
const ZBKCRY_UV_RUN: &str = "run";

/// The runner this tenant spawns, as uv is asked for it.
const ZBKCRY_PYTEST: &str = "pytest";

/// pytest's own flags: the listing pair, and the verbose flag the run rides.
///
/// THE LISTING IS QUIET AS WELL AS COLLECT-ONLY, and the pairing is what makes
/// the answer parseable: collect-only alone renders a nested tree of module and
/// function objects, and the quiet flag is what turns it into one node id per
/// line — the form pytest also TAKES BACK as an exact selection. Asking for the
/// tree and flattening it here would be inventing a spelling out of a rendering.
const ZBKCRY_PYTEST_COLLECT: &str = "--collect-only";

const ZBKCRY_PYTEST_QUIET: &str = "-q";

/// pytest's cache plugin, switched OFF on every invocation the kennel spells.
///
/// IT WRITES INTO THE SOURCE TREE, which is the whole reason. The plugin keeps a
/// `.pytest_cache` directory beside the project it collected, so a launch would
/// leave the repository dirty and the next door would refuse it — the same
/// breach the bytecode prefix above closes, by a second road. THE KENNEL HAS NO
/// USE FOR WHAT IT HOLDS: the cache remembers which cases last failed so a
/// runner can re-run them, and narrowing is the selection pipeline's act, taken
/// in the kennel against the runner's own listing. Nothing here would ever read
/// it.
const ZBKCRY_PYTEST_NO_CACHE: &[&str] = &[
    "-p",
    "no:cacheprovider", //
];

/// Every warning a run raises made an error, on every invocation the kennel
/// spells.
///
/// A WARNING IS A FAILURE, as it is on the rust plane, where a crate denies its
/// warnings and the muzzle bars its lints. pytest's own default prints a warning
/// in a summary the kennel's reading steps over, so a run that warned read green;
/// made an error, a warning fails the case that raised it, and one raised at
/// import fails the collection, so a course cannot pass over one.
const ZBKCRY_PYTEST_WARNINGS_FATAL: &[&str] = &[
    "-W",
    "error", //
];

/// THE RUN IS VERBOSE BECAUSE THE VOICE READS CASES AND NOT A SUMMARY. pytest's
/// default is a row of dots carrying no name, so a course rendered from it could
/// be counted but never have a failing case named — and the bounded failure line
/// is the whole of what the quiet flavor says. The flag is what lets one reader
/// answer for a python course as it does for a rust one
/// (`bkcro_tongue::BKCRO_TONGUE_PYTEST` carries the membrane).
const ZBKCRY_PYTEST_VERBOSE: &str = "-v";

/// pytest's own exit for a run that COLLECTED NOTHING.
///
/// ---- PALISADE MEMBRANE ----
///
/// FOREIGN SIGNATURE. pytest parts its exits by kind, and a session that
/// collected no case at all takes this one rather than the zero a green run
/// takes or the one a failing case takes. Captured at seat
/// ace9b08ec84a229f4c57372371c514705c6ad789: a drive over a file declaring no
/// test function printed `no tests ran in 0.00s` and exited 5.
///
/// WHY THE KENNEL READS IT AT ALL, HAVING A GATE OF ITS OWN. The hollow gate
/// asks whether a course LANDED and counted nothing, which is the only shape a
/// cargo harness can present — it reports an empty selection as a clean zero.
/// pytest never presents it: an empty collection is already nonzero here, so the
/// gate could never fire and a python course would take pytest's number instead
/// of the kennel's. Reading this one value is what lets the kennel answer in its
/// own vocabulary, and it is the same move the nextest launch already makes by
/// spelling `--no-tests=fail` — a rule the kennel depends on but never states is
/// a rule held by another program's release notes.
///
/// ABSORB ONLY THIS ONE VALUE. Every other nonzero exit passes through as
/// pytest's own: what this recognizes is an empty collection and nothing else,
/// and a run that died for any other reason must not be renamed hollow.
///
/// RETIREMENT CONDITION. Retire this when the kennel can ask pytest to refuse an
/// empty collection by a flag of its own, as nextest is asked.
pub const BKCRY_PYTEST_EMPTY: i32 = 5;

/// Ask pytest to name every case it holds, and read the names back.
///
/// THE RECALL FACE IS TAKEN RATHER THAN THE DRIVEN ONE: this is a program
/// reading a runner's answer, not an operator watching work. A listing that did
/// not land refuses carrying pytest's own account, because a parse over the
/// output of a refused invocation would report an empty suite — and an empty
/// suite is exactly what the hollow gate exists to catch, so a listing failure
/// rendered as one would be the false green this whole pipeline is drawn to
/// prevent.
///
/// THE SEALED POSTURE, like every door but the converge. A listing reaches no
/// index and downloads nothing: the environment it lists already stands, or the
/// verify ahead of it already refused naming the converge.
pub fn bkcry_recite(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    collar: &bkcx_Collar,
    seat: &bkcrs_Seat,
) -> Result<Vec<String>, String> {
    let at = bkcx_at(repository, collar);
    let stated = bkcrs_stated(seat, bkcrs_Posture::Sealed);

    let mut spelled: Vec<OsString> = vec![
        OsString::from(ZBKCRY_UV_RUN),
        OsString::from(ZBKCRA_UV_PROJECT),
        at.as_os_str().to_os_string(),
        OsString::from(ZBKCRY_PYTEST),
        OsString::from(ZBKCRY_PYTEST_COLLECT),
        OsString::from(ZBKCRY_PYTEST_QUIET),
    ];
    spelled.extend(ZBKCRY_PYTEST_NO_CACHE.iter().map(OsString::from));
    spelled.extend(ZBKCRY_PYTEST_WARNINGS_FATAL.iter().map(OsString::from));

    let recall = crate::bkcru_uv::bkcru_uv_recall(
        repository,
        dispatch,
        &at,
        &spelled,
        &bkcrs_borne(&stated),
    )?;

    if !recall.run.bkcl_landed() {
        return Err(format!(
            "the runner would not list the suite's hurdles for the python collar '{}': {} exited \
             {}. Nothing was narrowed and nothing ran — a selection cannot be matched against a \
             listing that was never taken.\n{}",
            collar.name,
            recall.run.spelling,
            match recall.run.code {
                Some(code) => code.to_string(),
                None => "on a signal".to_string(),
            },
            recall.grievance.trim(), //
        ));
    }

    crate::bkci_pipeline::bkci_pytest_listing(&String::from_utf8_lossy(&recall.said))
}

/// Spell the run: uv's verb, the project, pytest, the verbose flag, and whatever
/// selection the kennel matched.
///
/// AN EMPTY SELECTION IS A WHOLE SUITE AND NEVER A NARROWED ONE. The bare drive
/// spawns no listing and spells no names, exactly as the rust arm's does, so a
/// caller that asked for whole gets pytest's own whole collection rather than a
/// selection the kennel composed for it.
pub fn bkcry_run_call(project: &Path, selection: &[OsString]) -> Vec<OsString> {
    let mut spelled = vec![
        OsString::from(ZBKCRY_UV_RUN),
        OsString::from(ZBKCRA_UV_PROJECT),
        project.as_os_str().to_os_string(),
        OsString::from(ZBKCRY_PYTEST),
        OsString::from(ZBKCRY_PYTEST_VERBOSE),
    ];
    spelled.extend(ZBKCRY_PYTEST_NO_CACHE.iter().map(OsString::from));
    spelled.extend(ZBKCRY_PYTEST_WARNINGS_FATAL.iter().map(OsString::from));
    spelled.extend(selection.iter().cloned());
    spelled
}

// eof
