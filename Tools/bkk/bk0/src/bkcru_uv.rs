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

//! The uv invocations and the lock re-derivation: uv spawned through the
//! leash under the seat's stated environment, driven, recalled or attended, and
//! the gangline that lifts the lock flag for one collar's lock.

use crate::bkcl_leash::{
    bkcl_Heard,
    bkcl_Recall,
    bkcl_Run,
    zbkcl_composed,
    zbkcl_placed, //
};
use crate::bkcrc_channel::zbkcrc_homed;
use crate::bkcrf_fence::bkcrf_fenced;
use crate::bkcrt_attend::{
    zbkcrt_attended,
    zbkcrt_coursed, //
    ZBKCRT_CARGO,
    ZBKCRT_UV,
};
use std::ffi::OsStr;
use std::path::Path;
use std::process::{
    Command,
    Stdio, //
};

/// Compose and run a cargo invocation with THE LOCK FLAG LIFTED, attending the
/// child's streams line by line as the attended face does.
///
/// THIS IS THE ONE PLACE IN THE KENNEL WHERE `--locked` DOES NOT RIDE, and it
/// exists because the enforcement above is otherwise total: every invocation
/// refuses a lock that would change, so a manifest that gained a dependency has
/// no road to a lock that answers it. Two closes hand-wrote lock entries against
/// that wall before this face stood.
///
/// IT IS NAMED FOR ITS ONE CALLER RATHER THAN FOR WHAT IT LIFTS, and the naming
/// is the guard. A face called `unlocked` invites any caller who finds the lock
/// inconvenient; a face called `gangline` says in its own name that it belongs
/// to one door, so a second call site reads as the trespass it would be. The
/// door pace proves that by grep, and a reader who wonders whether the lift has
/// spread greps this identifier and reads the answer in two lines.
///
/// IT IS THE ATTENDED POSTURE, as every cargo act the kennel's voice renders
/// is. Re-deriving a lock reaches the registry's index, which on a slow link is
/// long enough to read as hung, and the cadence marks that wait; what cargo
/// says of the packages it locked, added and updated is what an operator reads
/// to see what moved, and the voice that heeds it keeps it on the console.
///
/// The whole rest of the discipline is unchanged and is not the caller's to
/// spell: the pin is still read from the manifest's own nearest pin file, the
/// fence is still stood on, and the manifest is still stated rather than
/// discovered. What lifts is one flag, for one act, at one door.
pub fn bkcru_gangline<I, S, F>(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    manifest: &Path,
    verb: &str,
    rest: I,
    stated: &[(&str, &OsStr)],
    cadence: std::time::Duration,
    heed: F,
) -> Result<bkcl_Run, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
    F: FnMut(bkcl_Heard),
{
    let (command, spelling) =
        zbkcl_composed(repository, dispatch, manifest, verb, rest, stated, false)?;

    zbkcrt_attended(command, spelling, ZBKCRT_CARGO, cadence, heed)
}

/// Compose and run a UV invocation from the kibble's own residence, handing the
/// child this process's streams.
///
/// A SECOND COMPOSITION RATHER THAN A BRANCH IN THE FIRST. The cargo composition
/// below is cargo-shaped to its roots — it reads a rust pin, states a channel,
/// spells the manifest flag and rides the lock flag — and uv answers to none of
/// it: uv's pin is a python version, its project is stated by its own flag, and
/// a rust channel means nothing to it. Threading a boolean into that composition
/// would make every one of those lines conditional and leave one function
/// describing two disciplines. What the two genuinely share is the fence and the
/// closed stdin, and both are spelled here rather than reached for.
///
/// THE WORKING DIRECTORY IS THE CALLER'S AND IS STATED RATHER THAN INHERITED,
/// WHICH THE CARGO COMPOSITION HAS NO NEED OF. Cargo is told its manifest by a
/// flag and answers the same wherever it stands; pytest is not, and TWO of its
/// behaviours turn on where it was invoked — its rootdir, and how it RENDERS a
/// node id. Its listing spells ids relative to the ROOTDIR while its per-case
/// lines spell them relative to the INVOCATION DIRECTORY, so a run spawned from
/// anywhere but the project reports cases under names the listing never said,
/// and every name the selection pipeline matched would fail to answer the name
/// the voice read back. Stating the directory is what makes the two spellings
/// one.
///
/// THE ENVIRONMENT IS THE WHOLE OF THE KENNEL'S CONTROL, AND THE CALLER COMPOSES
/// IT. What a project environment path or an interpreter store IS belongs to the
/// python family's own module; a leash that knew would hold a second copy of it,
/// free to disagree with the first. What the leash owns is that uv is reached at
/// its residence and at no other path on the station.
///
/// NO CONFIGURATION FLAG IS SPELLED HERE, AND THE OMISSION IS A RULING RATHER
/// THAN AN OVERSIGHT. uv's no-config flag drops the project's own uv table AND
/// the index declarations inside it, and drops them without refusing anything —
/// a project pinning a private index resolves from the public one under a green
/// exit. The kennel's control is the stated environment, which beats both the
/// project's own table and any `uv.toml` discovered above it. A reader reaching
/// for that flag here is answered at the site.
pub fn bkcru_uv<I, S>(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    at: &Path,
    rest: I,
    stated: &[(&str, &OsStr)],
) -> Result<bkcl_Run, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let (mut command, spelling) = zbkcru_uv_composed(repository, dispatch, at, rest, stated)?;

    let status = command.status().map_err(|err| {
        format!(
            "could not run uv: {} ({})",
            err,
            spelling, //
        )
    })?;

    Ok(bkcl_Run {
        spelling,
        code: status.code(),
        cut: None,
    })
}

/// Compose and run a UV invocation, TAKING the child's streams instead of
/// handing them on — the uv plane's answer to the cargo recall beside it.
///
/// THE LISTING STEP IS THE STANDING CONSUMER. The selection pipeline asks a
/// runner to name its own hurdles and READS THE ANSWER, which is a program
/// reading data rather than an operator watching work; letting that stream reach
/// a terminal would put the listing on the screen and nowhere a caller could
/// parse it. The parting is the same one the cargo faces draw and is stated at
/// both.
///
/// THE EXIT IS THE CHILD'S, so a caller that means to refuse on a listing that
/// did not land must test it: this face returns `Ok` for a uv that exited
/// nonzero, the refusal being about reaching uv at all.
pub fn bkcru_uv_recall<I, S>(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    at: &Path,
    rest: I,
    stated: &[(&str, &OsStr)],
) -> Result<bkcl_Recall, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let (mut command, spelling) = zbkcru_uv_composed(repository, dispatch, at, rest, stated)?;

    let out = command.output().map_err(|err| {
        format!(
            "could not run uv: {} ({})",
            err,
            spelling, //
        )
    })?;

    Ok(bkcl_Recall {
        run: bkcl_Run {
            spelling,
            code: out.status.code(),
            cut: None,
        },
        said: out.stdout,
        grievance: String::from_utf8_lossy(&out.stderr).into_owned(),
    })
}

/// Compose and run a UV invocation, ATTENDING the child's streams line by line
/// as they arrive — the uv plane's answer to the cargo attend beside it.
///
/// WHY THE CARGO ATTEND COULD NOT SERVE. That face composes through the cargo
/// chokepoint, which reads a rust pin, states a channel and spells the manifest
/// flag; uv answers to none of it. What the two share is the posture — a voice
/// rendering a tenant's stream as it runs — and the porter that carries it, so
/// the porter is the cargo face's own and is reached rather than copied.
///
/// BOTH STREAMS ARE MERGED, on the cargo attend's own ground: pytest writes its
/// cases to stdout and uv writes its own account to stderr, so a caller that had
/// to pick a stream would be picking which half of the run it heard.
pub fn bkcru_uv_attend<I, S, F>(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    at: &Path,
    rest: I,
    stated: &[(&str, &OsStr)],
    cadence: std::time::Duration,
    heed: F,
) -> Result<bkcl_Run, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
    F: FnMut(bkcl_Heard),
{
    let (mut command, spelling) = zbkcru_uv_composed(repository, dispatch, at, rest, stated)?;
    zbkcrt_coursed(&mut command, dispatch);

    zbkcrt_attended(command, spelling, ZBKCRT_UV, cadence, heed)
}

/// The composition every uv face stands on: the fence, the residence, the
/// caller's directory, the caller's environment, and a command not yet run.
///
/// Interior on the cargo composition's own ground — a caller holding a composed
/// `Command` could add to it past the point where the residence was placed,
/// which is exactly the reach the chokepoint exists to deny.
fn zbkcru_uv_composed<I, S>(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    at: &Path,
    rest: I,
    stated: &[(&str, &OsStr)],
) -> Result<(Command, String), String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let tackroom = bkcrf_fenced(dispatch)?;

    let residence = zbkcl_placed(repository, dispatch, crate::bkcx_python::BKCX_UV)?;

    let mut command = Command::new(&residence);
    command.current_dir(at);
    zbkcrc_homed(&mut command, &tackroom);
    let mut spelling = residence.display().to_string();

    for arg in rest {
        let arg = arg.as_ref();
        spelling.push(' ');
        spelling.push_str(&arg.to_string_lossy());
        command.arg(arg);
    }

    // THE STATED ENVIRONMENT IS APPLIED WHOLE AND LAST, so nothing this function
    // spells can shadow what the caller stated. The kennel's roster is the
    // caller's; the residence is this function's; and the two never contend for
    // one name.
    for (name, value) in stated {
        command.env(name, value);
    }

    // NO STDIN, on the cargo composition's own ground: a uv that stopped to read
    // from a terminal would hang a door with nothing on screen to say why.
    command.stdin(Stdio::null());

    Ok((command, spelling))
}

// eof
