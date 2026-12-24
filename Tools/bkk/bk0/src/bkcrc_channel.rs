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

//! The toolchain a crate is built with, and the programs the kennel spawns:
//! the pin read from a repository's own file, the channel the tackroom holds
//! for it and whether its compiler answers, the homes the leash states, and
//! the floors git and rustup are judged against.
//!
//! A CHANNEL IS PROVEN BY ITS COMPILER ANSWERING, NEVER BY A DIRECTORY
//! STANDING. A toolchain whose files stand but whose driver cannot run is
//! refused naming the door that lays it, and nothing is downloaded here.

use crate::bkcl_leash::{
    zbkcl_resolved, //
    BKCL_CARGO_DIR,
    BKCL_CARGO_HOME_VAR,
    BKCL_GIT_FLOOR,
    BKCL_GIT_PROGRAM,
    BKCL_PIN_FILE,
    BKCL_RUSTUP_DIR,
    BKCL_RUSTUP_FLOOR,
    BKCL_RUSTUP_HOME_VAR,
};
use crate::bkco_output;
use crate::bkcrf_fence::bkcrf_fenced;
use std::path::{
    Path,
    PathBuf, //
};
use std::process::{
    Command,
    Stdio, //
};

/// Read the channel stated by the pin standing AT one directory, and nowhere
/// else. Interior, because which directory to ask is the whole question and no
/// caller outside this module should be answering it for itself.
///
/// The parse is deliberately narrow — the first `channel = "..."` line wins —
/// and the narrowness is the point: a TOML crate in the kennel's closure would
/// be a permitted-dependency question asked for two lines of text, and the pin
/// file's shape is fixed by rustup rather than by us.
fn zbkcrc_pin_at(home: &Path) -> Result<String, String> {
    let path = home.join(BKCL_PIN_FILE);

    let text = std::fs::read_to_string(&path).map_err(|err| {
        format!(
            "no pin at {}: {} — every crate the kennel builds is answered for by a stated \
             channel, and a build that inherited one would be pinned only by luck",
            path.display(),
            err, //
        )
    })?;

    for line in text.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("channel") else {
            continue;
        };
        let Some(rest) = rest.trim_start().strip_prefix('=') else {
            continue;
        };
        let value = rest.trim().trim_matches('"').trim();
        if !value.is_empty() {
            return Ok(value.to_string());
        }
    }

    Err(format!(
        "the pin at {} names no channel",
        path.display(), //
    ))
}

/// Read the channel that governs one crate: the nearest pin at or above the
/// crate's own directory, searched no further than the repository that holds it.
///
/// ANCHORED AT THE CRATE, BOUNDED BY THE REPOSITORY, and both halves are
/// load-bearing.
///
/// Anchored at the crate, because that is what keeps a kit's own pin the one
/// that answers for it. A channel read from the process's working directory
/// would find whatever stands at the root and ignore the pin beside the manifest
/// entirely — which is the rust-build memo's silently-inert-bump finding exactly,
/// and the property the founding proved by bumping the kennel's pin and watching
/// the compiler follow it.
///
/// Bounded by the repository, because a walk that ran off the top would leave
/// the tree under test and read a pin belonging to whatever happens to stand
/// above it — a build pinned by the shape of somebody's home directory. The
/// bound also keeps a lure honest: a lure composes a repository of its own, so a
/// hurdle that removes its pin gets a refusal rather than a neighbor's answer.
///
/// A repository holding one crate states its channel once at its root and this
/// walk finds it in a step, which is why the reading is the same one whether the
/// kennel is driven over a lure or over an estate of many kits.
pub fn bkcrc_pin(repository: &Path, crate_dir: &Path) -> Result<String, String> {
    let governing = bkcrc_pin_file(repository, crate_dir)?;
    let standing = governing.parent().unwrap_or(crate_dir);
    zbkcrc_pin_at(standing)
}

/// The pin file that governs one crate, by the same walk `bkcrc_pin` reads the
/// channel through: the nearest at or above the crate, bounded by the repository.
///
/// A FACE OF ITS OWN because a second reader wants the FILE rather than the
/// channel — an artifact's elected set carries the pin that bound its build, and
/// a second walk to find it would be a second lookup free to answer differently
/// from the one the build was pinned by.
pub fn bkcrc_pin_file(repository: &Path, crate_dir: &Path) -> Result<PathBuf, String> {
    let bound = zbkcl_resolved(repository).ok_or_else(|| {
        format!(
            "the repository at {} does not resolve",
            repository.display(), //
        )
    })?;

    let mut standing = zbkcl_resolved(crate_dir).ok_or_else(|| {
        format!(
            "the crate at {} does not resolve",
            crate_dir.display(), //
        )
    })?;

    // THE BOUND IS PROVEN BEFORE THE WALK, never merely reached during it. A
    // crate standing outside the repository never equals the bound, so a loop
    // that only watched for equality would walk clean past it to the filesystem
    // root and answer with a pin from outside the tree — the
    // silently-wrong-channel this whole module exists to close, let back in
    // through the one path nobody would drive on purpose. Refused here, where
    // being outside the tree is the finding rather than a step on the way to one.
    if !standing.starts_with(&bound) {
        return Err(format!(
            "the crate at {} stands outside the repository at {}, so no pin of that repository's \
             governs it and a walk upward would answer with whatever pin happens to stand above \
             the tree. Name the repository the crate belongs to",
            standing.display(),
            bound.display(), //
        ));
    }

    loop {
        if standing.join(BKCL_PIN_FILE).is_file() {
            return Ok(standing.join(BKCL_PIN_FILE));
        }

        if standing == bound {
            break;
        }

        match standing.parent() {
            Some(above) => standing = above.to_path_buf(),
            None => break,
        }
    }

    Err(format!(
        "no pin governs {}: no {} stands there, nor anywhere above it within {}. Every crate the \
         kennel builds is answered for by a stated channel — a repository states one at its root \
         and a kit that pins its own overrides it — because a build that inherited its channel \
         would be pinned only by whatever the station happened to default to",
        crate_dir.display(),
        BKCL_PIN_FILE,
        bound.display(), //
    ))
}

/// The rust host triple the pinned toolchain declares for this station.
///
/// THE TOKEN IS RUSTC'S AND IS NEVER COMPARED, which is the whole shape of this
/// reading rather than a caution about it. A prebuilt kibble joins this token
/// into the archive name its vendor's bordereau gives, and joins it as opaque
/// text: the kennel holds no platform table, tests no operating system, and
/// reads no architecture out of the string. What it knows is that rustc said
/// this, and that the vendor either published an archive under that spelling or
/// did not.
///
/// THROUGH THE PIN LIKE EVERY OTHER TOOLCHAIN QUESTION. The channel is read
/// from the pin governing the given directory, and the compiler asked is that
/// channel's own in the tackroom — so the triple answered is the one the
/// toolchain a build would use declares, and never whatever rustc the station's
/// path happens to offer.
///
/// THE FENCE STANDS FIRST, because a rustc reached outside the tackroom would be
/// reading a home this kennel does not answer for.
///
/// THE ANSWER IS THE VERIFY'S OWN. Proving the channel already asks the
/// toolchain's compiler for its verbose version, and the host triple is a line
/// of that answer, so the triple is taken from the proof rather than asked for a
/// second time.
pub fn bkcrc_host(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    crate_dir: &Path,
) -> Result<String, String> {
    let tackroom = bkcrf_fenced(dispatch)?;

    let channel = bkcrc_pin(repository, crate_dir)?;
    zbkcrc_channel_answers(dispatch, &tackroom, &channel)
}

/// The compiler asked for its own making, the flag that asks, and the labels
/// that answer. Spelled once so the reading and the refusals that name it cannot
/// drift apart.
const ZBKCRC_RUSTC: &str = "rustc";

const ZBKCRC_VERBOSE_VERSION: &str = "-vV";

const ZBKCRC_HOST_LABEL: &str = "host: ";

const ZBKCRC_RELEASE_LABEL: &str = "release: ";

/// Where rustup lays a toolchain beneath its home, and where the compiler stands
/// inside one: rustup's own layout, `<home>/toolchains/<channel>-<host>/bin`.
const ZBKCRC_TOOLCHAINS_DIR: &str = "toolchains";

const ZBKCRC_TOOLCHAIN_BIN: &str = "bin";

/// Where a toolchain keeps the compiler's driver library, and the stem the
/// library's name opens on: `lib/librustc_driver-<hash>.<ext>`, or
/// `bin/rustc_driver-<hash>.dll` on Windows.
const ZBKCRC_TOOLCHAIN_LIB: &str = "lib";

const ZBKCRC_DRIVER_STEM: &str = "rustc_driver-";

/// What every refusal of the channel's proof hands its reader, ahead of the door
/// it names.
///
/// SPELLED ONCE PER REGISTER, and the bash register's spelling stands in
/// `Tools/bkk/bk0/bkcb_tackroom.sh`, where the whistle refuses before this
/// binary exists. A hurdle holds the two spellings equal, because a reader
/// meeting the refusal at either seat is being told the same thing.
pub const BKCRC_CONVERGE_SENTENCE: &str = "A routine invocation verifies and refuses; it never \
     downloads unasked. Every toolchain the kennel requires is laid by its readiness converge,";

/// Prove the tackroom's toolchain for the channel an invocation is about to
/// state ANSWERS, and refuse naming the door that re-lays it where it does not.
///
/// THE PROOF IS THE COMPILER'S OWN ANSWER, NEVER RUSTUP'S LEDGER. A listing says
/// a channel was installed; it went on saying so through a storage purge that
/// had removed the compiler's own libraries, and the first thing to run the
/// compiler was a build script, which panicked. So the toolchain's rustc is
/// asked at its absolute path for its verbose version, and the proof is that
/// `release:` names the channel and `host:` names something.
///
/// NEVER THROUGH A PROXY. Told to run a channel it does not hold, rustup fetches
/// one — quietly, and on a slow link for long enough that the build reads as
/// hung — which is a download the standing ruling forbids of a routine
/// invocation. A compiler reached at its own path fetches nothing, and an absent
/// channel refuses here before anything is spawned at all.
///
/// THE PURE HALF, AND IT IS PURE SO IT CAN BE HURDLED. The home is taken as a
/// value, so a hurdle poses one beside it without writing the process
/// environment its neighbours read — the seam `bkco_tabtarget_in` and
/// `bkcq_feedroom_at` are split at, for the same reason. Two toolchain
/// directories answering one channel is an ambiguity this refuses rather than
/// resolves, on `bkco_tabtarget_in`'s none-on-any-doubt ground.
///
/// Answers the host triple the compiler declared, which `bkcrc_host` hands on.
pub fn bkcrc_channel_answers(
    rustup_home: &Path,
    channel: &str,
    tabtargets: Option<&Path>,
) -> Result<String, String> {
    let door = bkco_output::bkco_call(tabtargets, bkco_output::BKCO_VERB_REBED, None);
    let refuse = |condition: String| {
        format!(
            "{}. {} {}",
            condition,
            BKCRC_CONVERGE_SENTENCE,
            door, //
        )
    };

    // A CHANNEL THE ANSWER CANNOT EQUAL IS REFUSED, NOT GUESSED AT. The proof
    // compares the pin against the release the compiler names, and a named
    // channel or a two-part version resolves to a release only rustup knows,
    // which is the ledger this proof exists to stop trusting.
    let numeric = channel.split('.').count() == 3
        && channel
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()));
    if !numeric {
        return Err(refuse(format!(
            "the pin names {}, which is no release a compiler answers with: the kennel proves a \
             channel by the release its compiler names, so the pin is a three-part version",
            channel, //
        )));
    }

    let toolchains = rustup_home.join(ZBKCRC_TOOLCHAINS_DIR);
    let prefix = format!(
        "{}-",
        channel, //
    );

    let mut laid: Vec<PathBuf> = std::fs::read_dir(&toolchains)
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| entry.file_name().to_string_lossy().starts_with(&prefix))
                .map(|entry| entry.path())
                .collect()
        })
        .unwrap_or_default();

    let toolchain = match laid.len() {
        0 => {
            return Err(refuse(format!(
                "the tackroom holds no toolchain for {} under {}",
                channel,
                toolchains.display(), //
            )));
        }
        1 => laid.remove(0),
        _ => {
            laid.sort();
            return Err(refuse(format!(
                "the tackroom holds {} toolchains answering {} under {} — {} — and the kennel \
                 will not pick one on the operator's behalf",
                laid.len(),
                channel,
                toolchains.display(),
                laid.iter()
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", "), //
            )));
        }
    };

    // THE DRIVER LIBRARY IS READ BEFORE THE COMPILER IS SPAWNED — a membrane at
    // the Palisade, held alike in the bash register at
    // `bkcb_channel_answers_predicate`. The signature: on macOS a storage purge
    // removed `lib/librustc_driver-<hash>.dylib` and left `bin/rustc`, and a
    // compiler spawned without its driver aborts at load, which the station
    // answers with a crash dialog a person must dismiss. So a toolchain holding
    // no driver library is refused as not answering and nothing is spawned.
    // Windows lays the driver beside the compiler in `bin`, so either seat
    // admits it. It retires when the station no longer raises a dialog for a
    // compiler aborting at load; the spawn below then reaches the same verdict.
    if !zbkcrc_driver_stands(&toolchain) {
        return Err(refuse(format!(
            "the toolchain for {} stands at {} without its compiler's driver library ({}/lib{}*), so \
             its compiler would abort at load and is not spawned",
            channel,
            toolchain.display(),
            ZBKCRC_TOOLCHAIN_LIB,
            ZBKCRC_DRIVER_STEM, //
        )));
    }

    let rustc = toolchain.join(ZBKCRC_TOOLCHAIN_BIN).join(ZBKCRC_RUSTC);

    let asked = Command::new(&rustc)
        .arg(ZBKCRC_VERBOSE_VERSION)
        .stdin(Stdio::null())
        .output()
        .map_err(|err| {
            refuse(format!(
                "the toolchain for {} stands at {} but its compiler did not answer: {}",
                channel,
                toolchain.display(),
                err, //
            ))
        })?;

    if !asked.status.success() {
        return Err(refuse(format!(
            "'{} {}' refused: {}",
            rustc.display(),
            ZBKCRC_VERBOSE_VERSION,
            String::from_utf8_lossy(&asked.stderr).trim(), //
        )));
    }

    let said = String::from_utf8_lossy(&asked.stdout);

    // THE LABELS ARE RUSTC'S OWN AND ARE MATCHED RATHER THAN COUNTED TO. The
    // verbose version answer is a block of `key: value` lines whose order rustc
    // has moved between releases, so a reading that took the nth line would be
    // pinned to a layout nobody promised.
    let labelled = |label: &str| {
        said.lines()
            .find_map(|line| line.strip_prefix(label))
            .map(|rest| rest.trim().to_string())
            .filter(|value| !value.is_empty())
    };

    let release = labelled(ZBKCRC_RELEASE_LABEL);
    if release.as_deref() != Some(channel) {
        return Err(refuse(format!(
            "'{} {}' answered release {} where the pin names {}. What it said:\n{}",
            rustc.display(),
            ZBKCRC_VERBOSE_VERSION,
            release.as_deref().unwrap_or("<none>"),
            channel,
            said.trim(), //
        )));
    }

    labelled(ZBKCRC_HOST_LABEL).ok_or_else(|| {
        refuse(format!(
            "'{} {}' answered no '{}' line. What it said:\n{}",
            rustc.display(),
            ZBKCRC_VERBOSE_VERSION,
            ZBKCRC_HOST_LABEL.trim(),
            said.trim(), //
        ))
    })
}

/// Whether a laid toolchain holds its compiler's driver library: a file
/// wearing the driver's stem under `lib`, or under `bin` where Windows lays it.
fn zbkcrc_driver_stands(toolchain: &Path) -> bool {
    [
        (
            ZBKCRC_TOOLCHAIN_LIB,
            format!(
                "lib{}",
                ZBKCRC_DRIVER_STEM, //
            ),
        ),
        (ZBKCRC_TOOLCHAIN_BIN, ZBKCRC_DRIVER_STEM.to_string()),
    ]
    .iter()
    .any(|(seat, stem)| {
        std::fs::read_dir(toolchain.join(seat))
            .map(|entries| {
                entries.flatten().any(|entry| {
                    entry.path().is_file()
                        && entry
                            .file_name()
                            .to_string_lossy()
                            .starts_with(stem.as_str())
                })
            })
            .unwrap_or(false)
    })
}

/// The proof above, over the rustup home beneath the fenced tackroom.
///
/// The fence stands proven before this runs, so the home read here is the
/// tackroom's, and the proof answers for the store the build will actually reach
/// rather than the station user's own.
///
/// The whistle holds this same proof for the kennel's own pin and cannot share
/// this one: it runs before the binary carrying it exists.
pub(crate) fn zbkcrc_channel_answers(
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    tackroom: &Path,
    channel: &str,
) -> Result<String, String> {
    bkcrc_channel_answers(
        &bkcrc_rustup_home(tackroom),
        channel,
        dispatch.bkcrd_tabtargets(),
    )
}

/// The cargo home beneath a tackroom.
pub fn bkcrc_cargo_home(tackroom: &Path) -> PathBuf {
    tackroom.join(BKCL_CARGO_DIR)
}

/// The rustup home beneath a tackroom.
pub fn bkcrc_rustup_home(tackroom: &Path) -> PathBuf {
    tackroom.join(BKCL_RUSTUP_DIR)
}

/// State both homes beneath the tackroom on one toolchain command.
///
/// ON THE COMMAND AND NEVER ON THIS PROCESS. A home this process held would reach
/// every child it spawns, a course among them, and a course is handed the
/// dispatch's pointer and nothing else of the kit; a home stated here reaches the
/// one program that asked for it.
pub(crate) fn zbkcrc_homed(command: &mut Command, tackroom: &Path) {
    command.env(BKCL_CARGO_HOME_VAR, bkcrc_cargo_home(tackroom));
    command.env(BKCL_RUSTUP_HOME_VAR, bkcrc_rustup_home(tackroom));
}

/// Whether the version a station answered stands AT OR ABOVE a floor, read as
/// dotted numbers.
///
/// PUBLISHED SO IT CAN BE HURDLED DIRECTLY. Every station this kennel runs on
/// holds a git far above the floor, so the below-the-floor arm is unreachable
/// through any door here — and an arm nothing exercises is an arm nothing is
/// keeping honest.
///
/// TOLERANT OF A STATION'S OWN DECORATION, deliberately. Git is packaged by
/// whoever packaged the station, and the version it reports carries their marks:
/// `2.43.0.windows.1`, `2.39.5 (Apple Git-154)`. A comparison that refused
/// those would be refusing the packaging rather than the version, so a segment
/// is read for the number it starts with and a segment carrying no number ends
/// the reading.
///
/// A floor with fewer segments than the answer is satisfied by the segments it
/// states — 2.43.0 clears a floor of 1.8.5 at the first segment, and 1.8.5
/// clears a floor of 1.8 at the second.
pub fn bkcrc_at_or_above(found: &str, floor: &str) -> bool {
    let read = |segment: &str| -> Option<u64> {
        let digits: String = segment.chars().take_while(char::is_ascii_digit).collect();
        digits.parse::<u64>().ok()
    };

    let mut answered = found.split('.');

    for wanted in floor.split('.') {
        let Some(wanted) = read(wanted) else {
            return true;
        };

        let held = answered.next().and_then(read).unwrap_or(0);

        if held > wanted {
            return true;
        }

        if held < wanted {
            return false;
        }
    }

    true
}

/// The version `git --version` reports.
///
/// CITED FROM A CAPTURED LINE, as above. On this station, 260905:
///
/// ```text
/// git version 2.43.0
/// ```
///
/// The third word, which is where a station's own decoration rides when it
/// rides at all — the comparison above is what tolerates it.
fn zbkcrc_git_said(said: &str) -> Option<String> {
    said.lines()
        .next()?
        .split_whitespace()
        .nth(2)
        .map(str::to_string)
}

/// Ask git what version it is, and judge it against the floor.
pub(crate) fn zbkcrc_git_read() -> Result<(), String> {
    let asked = Command::new(BKCL_GIT_PROGRAM)
        .arg("--version")
        .stdin(Stdio::null())
        .output();

    let out =
        match asked {
            Ok(out) if out.status.success() => out,
            Ok(out) => {
                return Err(format!(
                    "'{}' is on this station and would not say what version it is: {}. Every door \
                 reads the repository it stands in through it, and the kennel expects {} or \
                 above. Converge it through the station's own packaging",
                    BKCL_GIT_PROGRAM,
                    String::from_utf8_lossy(&out.stderr).trim(),
                    BKCL_GIT_FLOOR, //
                ));
            }
            Err(err) => {
                return Err(format!(
                "no '{}' answered on this station: {}. Every door reads the repository it stands \
                 in through it, and the kennel provisions nothing it spawns; it expects {} or \
                 above. Converge it through the station's own packaging",
                BKCL_GIT_PROGRAM, err, BKCL_GIT_FLOOR, //
            ));
            }
        };

    let said = String::from_utf8_lossy(&out.stdout);

    let Some(found) = zbkcrc_git_said(&said) else {
        return Err(format!(
            "'{}' answered something this kennel cannot read a version out of: {}. It expects {} \
             or above and will not guess what it is holding. Converge it through the station's \
             own packaging",
            BKCL_GIT_PROGRAM,
            said.trim(),
            BKCL_GIT_FLOOR, //
        ));
    };

    if bkcrc_at_or_above(&found, BKCL_GIT_FLOOR) {
        return Ok(());
    }

    Err(format!(
        "'{}' on this station answers {}, and the kennel expects {} or above — the floor is what \
         its own invocations need, and below it a door would fail on a flag rather than on the \
         tree it was reading. Converge it through the station's own packaging",
        BKCL_GIT_PROGRAM,
        found,
        BKCL_GIT_FLOOR, //
    ))
}

/// THE VERDICT IS TAKEN ONCE PER PROCESS, at git's first check.
///
/// A door invocation spawns git four or five times, and asking it its version
/// before every spawn would price a fact that cannot change inside one run at
/// the rate of the spawns. Cached here rather than at each caller so the
/// once-ness is a property of the check instead of something every calling site
/// has to remember.
///
/// A HURDLE THAT PLANTS A MISMATCH THEREFORE SPAWNS THE DOOR, which is what the
/// launch seam's hurdles do: the plant rides the child's own environment, and a
/// child process holds no verdict from before it existed.
///
/// NO SUCH CACHE STANDS FOR A KIBBLE, and the difference is what the two checks
/// ARE. Git's is a spawn — a process started and its answer read — and is worth
/// taking once. A kibble's is a path test against a residence the process
/// already knows how to compose, which costs a `stat` and cannot be worth
/// remembering. Caching it would also make a converge invisible to the run that
/// performed it, which is exactly the case a hurdle drives.
pub(crate) static ZBKCRC_GIT_VERDICT: std::sync::OnceLock<Result<(), String>> =
    std::sync::OnceLock::new();

/// Read the leading word and the dotted version off rustup's own report —
/// `rustup 1.29.1 (d95a37b6a 2026-08-13)`.
///
/// THE LABEL IS THE LEADING WORD, the way `bkcrc_host` reads rustc's `host: `
/// line: a report that does not open with `rustup` is not one this reading
/// will guess a version out of.
fn zbkcrc_rustup_said(said: &str) -> Option<String> {
    let mut words = said.lines().next()?.split_whitespace();
    if words.next()? != "rustup" {
        return None;
    }
    let version = words.next()?;
    if version.is_empty() {
        return None;
    }
    Some(version.to_string())
}

/// Judge a rustup version report against a floor.
///
/// PUBLISHED SO A HURDLE CAN DRIVE IT DIRECTLY over posed report strings:
/// posing a rustup on the PATH is not a thing the lure affords, so the
/// comparison is proven here rather than through a spawn.
pub fn bkcrc_rustup_judged(said: &str, floor: &str) -> Result<(), String> {
    let Some(found) = zbkcrc_rustup_said(said) else {
        return Err(format!(
            "rustup answered something this kennel cannot read a version out of: {}. It is the \
             toolchain's trust root and the kennel expects {} or above; it will not guess what \
             it is holding",
            said.trim(),
            floor, //
        ));
    };

    if bkcrc_at_or_above(&found, floor) {
        return Ok(());
    }

    Err(format!(
        "rustup on this station answers {}, and the kennel expects {} or above — it is the \
         toolchain's trust root and a version below the floor is not one the kennel trusts to \
         verify what it fetches. Converge it through the station's own packaging",
        found,
        floor, //
    ))
}

/// Ask rustup what version it is, and judge it against the floor, the
/// tackroom's homes stated on the asking.
fn zbkcrc_rustup_read(tackroom: &Path) -> Result<(), String> {
    let mut command = Command::new("rustup");
    command.arg("--version").stdin(Stdio::null());
    zbkcrc_homed(&mut command, tackroom);
    let asked = command.output();

    let out = match asked {
        Ok(out) if out.status.success() => out,
        Ok(out) => {
            return Err(format!(
                "'rustup' is on this station and would not say what version it is: {}. It fetches \
                 and verifies the compiler this kennel's whole discipline stands on, and the \
                 kennel expects {} or above",
                String::from_utf8_lossy(&out.stderr).trim(),
                BKCL_RUSTUP_FLOOR, //
            ));
        }
        Err(err) => {
            return Err(format!(
                "no 'rustup' answered on this station: {}. It is the toolchain's trust root and \
                 the kennel provisions nothing it spawns; it expects {} or above",
                err,
                BKCL_RUSTUP_FLOOR, //
            ));
        }
    };

    let said = String::from_utf8_lossy(&out.stdout);
    bkcrc_rustup_judged(&said, BKCL_RUSTUP_FLOOR)
}

/// THE VERDICT IS TAKEN ONCE PER PROCESS, on `ZBKCRC_GIT_VERDICT`'s own
/// precedent: the fence runs at every invocation, and asking rustup its
/// version before each one would price a fact that cannot change inside one
/// run at the rate of the spawns.
static ZBKCRC_RUSTUP_VERDICT: std::sync::OnceLock<Result<(), String>> = std::sync::OnceLock::new();

/// Prove the station holds a rustup the kennel trusts as the toolchain's trust
/// root, at or above the floor.
///
/// ASKED FROM THE FENCE, so every door meets it once: `bkcrf_fenced` is the
/// one place every composition already stands on to prove the tackroom
/// redirect, and rustup is what verified what the redirect points the
/// toolchain at.
pub fn bkcrc_rustup_held(tackroom: &Path) -> Result<(), String> {
    ZBKCRC_RUSTUP_VERDICT
        .get_or_init(|| zbkcrc_rustup_read(tackroom))
        .clone()
}

// eof
