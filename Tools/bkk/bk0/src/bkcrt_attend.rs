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

//! The attended roads: a child's streams read line by line under the voice, a
//! course's kit families carried across the exec, and an elected app run
//! attended with its own arguments.

use crate::bkcl_leash::{
    bkcl_Heard,
    bkcl_Run, //
};
use std::ffi::OsStr;
use std::path::Path;
use std::process::{
    Command,
    Stdio, //
};

/// The kit's families, as the prefixes every name it speaks across an exec
/// wears.
const ZBKCRT_KIT_FAMILIES: &[&str] = &[
    "BUC_",
    "BURC_",
    "BURD_",
    "BURE_",
    "BURS_",
    "BURV_",
    "BURX_",
    "BUZ_", //
];

/// Hand an attended child — every course a suite door launches, and the heel's
/// own builds — the dispatch's pointer and nothing else of the kit.
///
/// STRIPPED AT THE COURSE LAUNCH, on the two toolchain faces that attend, and
/// nowhere else: an app keeps this process's environment whole as the tenant's
/// own — a tenant holding the terminal takes its streams too, and an attended
/// app's face hands it the environment and attends its streams — and rebed's
/// heel and strike spawns are doors of their own. A
/// course reads its dispatch's values from the file the pointer names, so a value
/// of the kit this process carried that survived into it would be a second
/// channel for a fact the file already states — the run-root overrides and the
/// zipper's folio among them, each of which once made a hurdle's verdict a
/// function of the door that drove it. The environment regime goes too: a course
/// is a test, and its verdict must not move with the operator's dial.
pub(crate) fn zbkcrt_coursed(
    command: &mut Command,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
) {
    for (name, _) in std::env::vars_os() {
        let spelled = name.to_string_lossy();
        if ZBKCRT_KIT_FAMILIES
            .iter()
            .any(|family| spelled.starts_with(family))
        {
            command.env_remove(&name);
        }
    }

    command.env(
        crate::bkcrd_dispatch::BKCRD_DISPATCH_FILE_VAR,
        dispatch.bkcrd_whence(),
    );
}

/// The program each composition spawns, as a refusal names it.
pub(crate) const ZBKCRT_CARGO: &str = "cargo";

pub(crate) const ZBKCRT_UV: &str = "uv";

/// What the app face spawns, as a refusal names it: the binary the election
/// named, whose path the refusal's spelling carries beside it.
const ZBKCRT_ELECTED: &str = "the elected binary";

/// Run an ATTENDED APP's elected binary at its path with the arguments carried,
/// hearing both streams line by line as they arrive — the attended loop with no
/// toolchain composed in front of it.
///
/// NO CARGO DISCIPLINE STANDS HERE, which is the face's whole difference from
/// the two beside it: an elected binary is already built, so there is no pin to
/// state, no lock to ride and no manifest to name, and composing either
/// toolchain's chokepoint over it would be a discipline about nothing.
///
/// THE ENVIRONMENT CROSSES WHOLE, as it crosses to an app holding the terminal:
/// what an app reads is its own business, and the kit's names are stripped only
/// at a course launch. What this face takes from the tenant is its streams,
/// merged and heard live on the cadence; its stdin is closed, so a tenant asking
/// for input meets an end rather than a wait.
///
/// THE EXIT IS THE CHILD'S, as at every attended face.
pub fn bkcrt_app_attend<I, S, F>(
    binary: &Path,
    carried: I,
    cadence: std::time::Duration,
    heed: F,
) -> Result<bkcl_Run, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
    F: FnMut(bkcl_Heard),
{
    let carried: Vec<std::ffi::OsString> = carried
        .into_iter()
        .map(|one| one.as_ref().to_os_string())
        .collect();

    let mut spelling = binary.display().to_string();
    for one in &carried {
        spelling.push(' ');
        spelling.push_str(&one.to_string_lossy());
    }

    let mut command = Command::new(binary);
    command.args(&carried);

    zbkcrt_attended(command, spelling, ZBKCRT_ELECTED, cadence, heed)
}

/// Spawn a composed command with both streams taken, and hand each line to
/// `heed` as it arrives and each silence of a whole cadence as a lull.
///
/// ONE ATTENDED LOOP FOR EVERY ATTENDED FACE. What parts the faces is the
/// composition — cargo's discipline with the lock riding or lifted, uv's, or
/// none for an elected binary —
/// and what they do with the child once composed is the same act, so it is
/// spelled once.
pub(crate) fn zbkcrt_attended<F>(
    mut command: Command,
    spelling: String,
    program: &str,
    cadence: std::time::Duration,
    mut heed: F,
) -> Result<bkcl_Run, String>
where
    F: FnMut(bkcl_Heard),
{
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());

    let mut child = command.spawn().map_err(|err| {
        format!(
            "could not run {}: {} ({})",
            program,
            err,
            spelling, //
        )
    })?;

    // A READER PER STREAM, because a single thread reading them in turn
    // DEADLOCKS: a child filling the pipe we are not reading blocks on the
    // write, and we block on the read of the other. Both runners fill both
    // pipes, so this is the ordinary case rather than a pathological one.
    let (post, arrivals) = std::sync::mpsc::channel::<String>();

    let mut porters = Vec::new();
    for stream in [
        child.stdout.take().map(zbkcrt_Stream::Out),
        child.stderr.take().map(zbkcrt_Stream::Err),
    ]
    .into_iter()
    .flatten()
    {
        let post = post.clone();
        porters.push(std::thread::spawn(move || zbkcrt_porter(stream, post)));
    }
    // THE LAST SENDER MUST GO, or the drain below never sees the channel close
    // and waits on a stream nobody is filling.
    drop(post);

    // THE DRAIN IS A TIMED RECEIVE rather than a blocking one, which is what
    // turns silence into an event. A run whose compiler works for a minute
    // without a word is the case the liveness mark exists for, and a blocking
    // receive would render nothing for exactly as long as there was nothing to
    // render.
    loop {
        match arrivals.recv_timeout(cadence) {
            Ok(line) => heed(bkcl_Heard::Said(line)),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => heed(bkcl_Heard::Lull),
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    let cut = zbkcrt_joined(porters);

    let status = child.wait().map_err(|err| {
        format!(
            "could not wait on {}: {} ({})",
            program,
            err,
            spelling, //
        )
    })?;

    Ok(bkcl_Run {
        spelling,
        code: status.code(),
        cut,
    })
}

/// The two pipes a porter may carry. Named rather than boxed so the read loop
/// below is one function over both.
enum zbkcrt_Stream {
    Out(std::process::ChildStdout),
    Err(std::process::ChildStderr),
}

/// Carry one stream's lines onto the channel until it closes.
///
/// LOSSY DECODING IS CORRECT HERE and is the opposite of the recall's rule. What
/// this face carries is destined for a console and a log — read by a person,
/// matched by a recognizer — where a replacement character is a blemish; the
/// recall carries cargo's JSON, where one is a corruption its reader cannot
/// detect. Same crate, two faces, two right answers, so the reason is written at
/// both.
///
/// A FINAL LINE WITHOUT A TRAILING NEWLINE IS STILL CARRIED, which the log
/// family's own dicta require of every member: the substrate's curators guard
/// that case explicitly, and a reader here that dropped it would make the
/// kennel's record differ from a logged dispatch's in exactly one line — the
/// last, which is the one a reader looks at first.
fn zbkcrt_porter(stream: zbkcrt_Stream, post: std::sync::mpsc::Sender<String>) -> Option<String> {
    match stream {
        zbkcrt_Stream::Out(out) => zbkcrt_carried(std::io::BufReader::new(out), post),
        zbkcrt_Stream::Err(err) => zbkcrt_carried(std::io::BufReader::new(err), post),
    }
}

/// The porter's read loop over any reader, answering what cut the stream short
/// or `None` where it was read to its end.
///
/// OVER A READER RATHER THAN A PIPE so the cut can be planted: a pipe that fails
/// mid-read cannot be composed on demand, and a reader that fails after its
/// first lines can.
pub(crate) fn zbkcrt_carried<R: std::io::BufRead>(
    mut reader: R,
    post: std::sync::mpsc::Sender<String>,
) -> Option<String> {
    let mut carried = Vec::new();
    loop {
        carried.clear();
        match reader.read_until(b'\n', &mut carried) {
            Ok(0) => break,
            Ok(_) => {
                while matches!(carried.last(), Some(b'\n') | Some(b'\r')) {
                    carried.pop();
                }
                if post
                    .send(String::from_utf8_lossy(&carried).into_owned())
                    .is_err()
                {
                    break;
                }
            }
            // A READ THAT FAILS IS A CUT AND IS ANSWERED AS ONE. Ending here as
            // if the stream had closed would hand the voice half a run with
            // nothing to say it was half.
            Err(err) => return Some(err.to_string()),
        }
    }

    None
}

/// Join the porters, answering the first cut any of them met.
///
/// A PORTER THAT PANICKED CUT ITS STREAM as surely as one whose read failed:
/// whatever the child said after it went unheard either way.
fn zbkcrt_joined(porters: Vec<std::thread::JoinHandle<Option<String>>>) -> Option<String> {
    let mut cut = None;
    for porter in porters {
        let met = porter
            .join()
            .unwrap_or_else(|_| Some("the reader of one stream panicked".to_string()));
        if cut.is_none() {
            cut = met;
        }
    }
    cut
}

// eof
