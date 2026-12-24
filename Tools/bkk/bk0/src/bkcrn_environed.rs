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

//! The python converge: the pinned interpreter laid in the managed store and
//! the project's environment synced from its lock, under the collar's seat.
//!
//! UV PERFORMS IT, AND THE KENNEL STATES EVERY SETTING. The converge spells the
//! install and the sync through the leash with the seat's stated environment,
//! and reports what it built or found current so a caller can say it without
//! asking the filesystem a second question.

use crate::bkcru_uv;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf, //
};

/// What a python converge did, reported so a caller can say it without asking
/// the filesystem a second question.
#[derive(Debug, Clone)]
pub struct bkcrn_Environed {
    /// The environment this converge built or found current.
    pub environment: PathBuf,
    /// The interpreter version the project pins, which is the one installed.
    pub pinned: String,
    /// The install step as spelled, for the record.
    pub installed: String,
    /// The sync step as spelled, for the record.
    pub synced: String,
}

/// Converge one python collar's project: the pinned interpreter under the
/// station's store, and the environment under the checkout's loosebox, synced
/// from the lock.
///
/// TWO INVOCATIONS AND NOT ONE, because they carry different network postures and
/// the difference is the routine-download ruling itself. The install step is the
/// ONE act in this kennel entitled to fetch an interpreter, and it says so by
/// electing the fetching posture by name; the sync that follows may reach an
/// index and may not fetch an interpreter. A single invocation lifting both would
/// make the interpreter download a side effect of every converge rather than a
/// step someone can point at.
///
/// THE PIN IS SPELLED AT THE INSTALL AND NEVER LEFT TO DISCOVERY. uv would read
/// the pin file itself, and that would be one authority too many: this door has
/// already read it, the validation has already refused a floor where a patch is
/// owed, and an install spelled with what this door read is an install that
/// cannot disagree with what this door reports.
///
/// THE LOCK IS ENFORCED AT THE SYNC AND THE ENFORCEMENT IS A FLAG, not a posture:
/// a lock that would have to change refuses, naming this door, and the one place
/// in the kennel entitled to re-derive it is the lock-authoring door. A converge
/// that quietly relocked would be authoring a resolution nobody reviewed.
///
/// NOTHING IS MADE BY HAND HERE. uv composes the environment's whole path when it
/// creates it, so a door that pre-made directories would be guessing at a layout
/// uv owns — and would make an absent loosebox look like a converge that worked.
pub fn bkcrn_python(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    collar: &crate::bkcx_python::bkcx_Collar,
) -> Result<bkcrn_Environed, String> {
    let seat = crate::bkcrs_seat::bkcrs_seat(dispatch, collar)?;

    bkcrn_python_at(repository, dispatch, collar, &seat)
}

/// The converge performed against a NAMED seat.
///
/// THE PURE HALF, on the kibble residence's own precedent and for its exact
/// reason: the composition above reads the loosebox and the tackroom out of the
/// process environment, which a hurdle could only pose by WRITING — and a
/// written environment is shared by every hurdle the harness runs in parallel,
/// so a hurdle posing a store would be deciding its neighbours' answers. The one
/// line that consults the environment consults it above, and this act takes what
/// it was handed.
pub fn bkcrn_python_at(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    collar: &crate::bkcx_python::bkcx_Collar,
    seat: &crate::bkcrs_seat::bkcrs_Seat,
) -> Result<bkcrn_Environed, String> {
    let pinned = crate::bkcrs_seat::bkcrs_pinned(repository, collar)?;
    let project = repository.join(collar.bkcx_project());

    let installing =
        crate::bkcrs_seat::bkcrs_stated(seat, crate::bkcrs_seat::bkcrs_Posture::Fetching);
    let install = bkcru_uv::bkcru_uv(
        repository,
        dispatch,
        repository,
        [
            OsStr::new(ZBKCRN_UV_PYTHON),
            OsStr::new(ZBKCRN_UV_INSTALL),
            OsStr::new(ZBKCRN_UV_NO_BIN),
            OsStr::new(pinned.as_str()),
        ],
        &zbkcrn_borne_env(&installing),
    )?;

    if !install.bkcl_landed() {
        return Err(format!(
            "the interpreter the project pins ({}) was not installed, so nothing was synced and \
             {} stands as it did: {}",
            pinned,
            seat.environment.display(),
            install.spelling, //
        ));
    }

    // A PROJECT AWAITING ITS FIRST LOCK TAKES THE INSTALL AND STOPS THERE. The
    // lock-authoring door resolves against an interpreter and may not fetch one,
    // so on a cold store this step is what makes a first lock authorable at all;
    // the sync is never attempted, a converge settling what a lock says and
    // there being none.
    if !project.join(crate::bkcx_python::BKCX_LOCK_FILE).is_file() {
        return Err(format!(
            "the interpreter the project pins ({}) stands installed, and the project at {} carries \
             no {}, so nothing was synced — author its first lock, {} it, and converge again: {}",
            pinned,
            collar.bkcx_project().display(),
            crate::bkcx_python::BKCX_LOCK_FILE,
            crate::bkcf_guard::BKCF_REMEDY,
            crate::bkco_output::bkco_call(dispatch.bkcrd_tabtargets(), crate::bkco_output::BKCO_VERB_GANGLINE, Some(&collar.name)), //
        ));
    }

    // THE DECLARATION BEFORE THE SYNC. uv's real sync creates the environment
    // and only then refuses a station outside the lock's supported
    // environments, leaving it standing hollow; the sealed check refuses with
    // nothing created. It is read here, behind the install it needs an
    // interpreter from.
    if let Some(unhitched) =
        crate::bkcra_palisade::bkcra_unhitched_at(repository, dispatch, collar, seat)?
    {
        return Err(unhitched.bkcra_refusal(collar));
    }

    // THE BAR IS PER PACKAGE AND READ OFF THE LOCK: every package the lock
    // carries but the project's own is named to uv as one it may not build, so
    // a dependency with no wheel this station can install refuses rather than
    // being built from its source (BKr_hpt), while the project's own build —
    // the one build the converge performs — still lands.
    let barred = crate::bkcrl_lockfile::bkcrl_lock_packages(&project)?;

    let mut syncing =
        crate::bkcrs_seat::bkcrs_stated(seat, crate::bkcrs_seat::bkcrs_Posture::Reaching);
    syncing.push(crate::bkcrs_seat::bkcrs_barred(&barred));

    let sync = bkcru_uv::bkcru_uv(
        repository,
        dispatch,
        &project,
        [
            OsStr::new(ZBKCRN_UV_SYNC),
            OsStr::new(ZBKCRN_UV_LOCKED),
            OsStr::new(ZBKCRN_UV_PROJECT),
            project.as_os_str(),
        ],
        &zbkcrn_borne_env(&syncing),
    )?;

    if !sync.bkcl_landed() {
        return Err(format!(
            "the project at {} did not sync, so {} stands as it did. A lock that no longer answers \
             its manifest refuses here rather than being re-derived: the one door entitled to \
             author a lock is the lock-authoring door, and this one converges what that door \
             settled. And a dependency with no wheel this station can install refuses here \
             rather than being built from its source — a {} package is refused, never built \
             (BKr_hpt), uv's own account above naming it ({})",
            collar.bkcx_project().display(),
            seat.environment.display(),
            crate::bkg_breviary::BKG_CRUDE_BASE,
            sync.spelling, //
        ));
    }

    Ok(bkcrn_Environed {
        environment: seat.environment.clone(),
        pinned,
        installed: install.spelling,
        synced: sync.spelling,
    })
}

/// The stated environment as the leash takes it — a borrowed slice over the
/// composed roster.
///
/// The roster is composed as owned values because the paths in it are, and the
/// leash's face borrows because every other caller of it states literals. This
/// is the one line that joins the two, kept here rather than widening the leash's
/// face for one caller's convenience.
fn zbkcrn_borne_env<'a>(
    stated: &'a [(&'static str, std::ffi::OsString)],
) -> Vec<(&'static str, &'a OsStr)> {
    stated
        .iter()
        .map(|(name, value)| (*name, value.as_os_str()))
        .collect()
}

/// uv's own verbs and flags, spelled once each.
///
/// THE SPELLINGS ARE UV'S AND THEY DIFFER PER SUBCOMMAND, which is why they are
/// constants rather than literals at the call. The lock-authoring door takes a
/// negative flag where a reader would expect a valued one — `--no-python-downloads`
/// and not a `--python-downloads <value>` pair — so uv's flag surface is not
/// uniform enough to spell from memory at a call site.
///
/// The spelling is the tool's own, declared as a xenonym spelling line under
/// that authority's carrier, which is where the ruling lives now; VOr_9ww
/// honours the carrier and stands the value down.
const ZBKCRN_UV_PYTHON: &str = "python";

const ZBKCRN_UV_INSTALL: &str = "install";

const ZBKCRN_UV_NO_BIN: &str = "--no-bin";

const ZBKCRN_UV_SYNC: &str = "sync";

const ZBKCRN_UV_LOCKED: &str = "--locked";

const ZBKCRN_UV_PROJECT: &str = "--project";

// eof
