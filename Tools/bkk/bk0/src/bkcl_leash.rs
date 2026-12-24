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

//! The leash: the one chokepoint every cargo invocation the kennel issues
//! passes through.
//!
//! IT ALSO HOLDS THE ATTENDED LOOP every captured child is heard through, and
//! one face reaches that loop with no toolchain at all: an attended app's
//! elected binary, spawned at its path with the caller's arguments and the
//! whole environment, composed under none of the disciplines below because no
//! cargo, uv or compiler stands in that spawn.
//!
//! Four disciplines, applied here and nowhere else. The first three each close a
//! finding the rust-build memo's survey left standing; the fourth closes the hole
//! a later review found under the position stamp:
//!
//! THE PIN IS STATED, NEVER INHERITED. A toolchain file is discovered from the
//! working directory, and the engine-invocation census found a build door
//! running from a repository root where the pin standing at a subdirectory was
//! out of scope — rustup answered "(default)" there, and the channel that ran
//! was the pinned one only because the store's default happened to be it. That
//! is the memo's silently-inert-bump finding standing in the tree. So the
//! channel is read from the nearest pin at or above the manifest's own
//! directory, and spelled at the invocation as `+channel`, where nothing about
//! the working directory can change the answer.
//!
//! THE LOCK IS ENFORCED. `--locked` rides every invocation but one, and the
//! exception is a door rather than a flag: `bkcru_gangline` below is the single
//! face that lifts it, for the single act of re-deriving a lock on purpose. The
//! enforcement being total is exactly what makes that act necessary — a manifest
//! that gained a dependency can otherwise reach no lock that answers it. The
//! census found the flag
//! absent from every standing invocation in the estate, its refusal available
//! and merely unasked-for: without it, a manifest edit committed without its
//! lockfile builds anyway, silently resolving whatever the registry offers that
//! day, and the position a stamp records stops describing what was built.
//!
//! THE HOMES ARE STATED ON EVERY TOOLCHAIN COMMAND, NEVER INHERITED. The tackroom
//! is read from the dispatch's file and the two homes are derived beneath it in
//! the layout `Tools/bkk/bk0/bkcb_tackroom.sh` composes, so this process carries
//! no `CARGO_HOME` or `RUSTUP_HOME` of its own and each cargo, plugin, uv and
//! rustup it spawns is told the store it stands on. The fence still proves the
//! redirect: both homes must resolve inside the declared tackroom. Neither the
//! bash fence nor this one provisions, because provisioning is a converge and a
//! routine invocation may not download: the pinned toolchain is laid by the rebed
//! door, the kennel's readiness converge, and every refusal below that finds it
//! missing or gutted names that door.
//!
//! WHAT CARGO INHERITS IS SIFTED, NEVER PASSED WHOLE. Cargo's top-level dep-info
//! drops the variable lines its per-crate records carry, so a profile override,
//! a rustflags value or the compiler's bootstrap variable standing in the
//! caller's environment changes the artifact while every stamp stands
//! unchanged. So within cargo's, rustup's and the compiler's families a name
//! reaches cargo only where the kennel's own chain sets it for its children, or
//! it is a home, the pin or the target directory; a name of the three hazard
//! families is refused by name before anything is spawned; and every other name
//! of those families is withheld. A name of no such family passes untouched. The
//! bash roads that spell cargo themselves — the whistle, the kennelman and the
//! format door — keep cargo's whole inheritance and are outside this discipline.

use crate::bkcf_guard;
use crate::bkcrc_channel::{
    bkcrc_pin,
    zbkcrc_channel_answers,
    zbkcrc_git_read,
    zbkcrc_homed, //
    ZBKCRC_GIT_VERDICT,
};
use crate::bkcrf_fence::{
    bkcrf_fenced,
    bkcrf_sifted,
    zbkcrf_withheld, //
};
use crate::bkcrt_attend::{
    zbkcrt_attended,
    zbkcrt_coursed, //
    ZBKCRT_CARGO,
};
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf, //
};
use std::process::{
    Command,
    Stdio, //
};

/// The station's shared tool store, as the dispatch's file names it.
pub const BKCL_TACKROOM_VAR: &str = "BURD_TACKROOM";

/// The two homes the fence redirects, stated on every toolchain command the
/// leash composes.
pub const BKCL_CARGO_HOME_VAR: &str = "CARGO_HOME";

pub const BKCL_RUSTUP_HOME_VAR: &str = "RUSTUP_HOME";

/// Where each home stands beneath the tackroom.
///
/// SPELLED ONCE PER REGISTER, and the bash register's spelling stands in
/// `Tools/bkk/bk0/bkcb_tackroom.sh` (`BKCB_CARGO_HOME`, `BKCB_RUSTUP_HOME`), which
/// composes the same layout for the whistle before this binary exists. A hurdle
/// holds the two spellings equal, because a home derived differently at either
/// seat is a second store the other never fills.
pub const BKCL_CARGO_DIR: &str = "cargo";

pub const BKCL_RUSTUP_DIR: &str = "rustup";

/// The file a channel is stated in. A repository states one at its root, so
/// every crate it holds is answered for; a kit that pins its own stands one
/// beside its manifest and overrides the root for itself alone.
pub const BKCL_PIN_FILE: &str = "rust-toolchain.toml";

/// The flag that makes an out-of-date lockfile a refusal rather than a silent
/// re-resolution.
///
/// The spelling is the tool's own, declared as a xenonym spelling line under
/// that authority's carrier, which is where the ruling lives now; VOr_9ww
/// honours the carrier and stands the value down.
pub const BKCL_LOCKED_FLAG: &str = "--locked";

/// The flag that names the crate an invocation is about, so cargo discovers none
/// by walking up from wherever the process happens to stand.
///
/// It spells a foreign name for the same reason the lock flag does: cargo owns
/// it. Published rather than kept interior because the register's dispatch must
/// recognize the flag in a caller's arguments to lift it back out, and two
/// spellings of one foreign word are two things to keep in step.
pub const BKCL_MANIFEST_FLAG: &str = "--manifest-path";

/// THE VERBS A KIBBLE SERVES, and the kibble that serves each.
///
/// A CARGO SUBCOMMAND THE KENNEL DID NOT BUILD IS SPAWNED FROM ITS OWN
/// RESIDENCE AND NEVER FOUND. Cargo resolves a plugin by looking in
/// `CARGO_HOME/bin` and then along the station's path, and either road answers
/// with whatever happens to be installed — which is exactly the trust a kibble
/// exists to remove. So a verb in this table is not handed to cargo at all: the
/// composition below spawns the kibble's own binary at an absolute path, and the
/// plugin takes its subcommand as its first argument the same way cargo hands it
/// one.
///
/// A VERSION CONSTANT ONCE STOOD HERE and is retired into the declaration. The
/// kennel's claim about a station used to be a number in this file, checked by
/// spawning the program and reading what it said about itself; what stands now
/// is a POINTER, and the version it resolves to is read from the kibble every
/// time. So a bump is one edit in one file, nothing in this crate can name a
/// version the kibble no longer declares, and the check is a path test rather
/// than a program's self-report.
///
/// NOTHING HERE DOWNLOADS, which is the posture the channel check below keeps
/// and for the same reason. An absent residence refuses and names *heel*.
const ZBKCL_KIBBLED: &[(&str, &str)] = &[(
    crate::bkcm_mush::BKCM_VERB_NEXTEST,
    crate::bkcq_kibble::BKCQ_NEXTEST,
)];

/// The environment variable the kennel's own build script demands, carrying the
/// position the build is taken at (`Tools/bkk/bk0/build.rs`).
///
/// STATED BY THE COMPOSITION AND BY NO CALLER. The build script dies without it,
/// so before this was homed here every door that could build a kennel-linking
/// crate had to compose the reading itself — the election read, the position
/// walked, the variable exported — and a door that did not know it was owed
/// simply could not build such a crate at all. The engine was that door, and the
/// course record's roster stood spelled twice because of it.
pub const BKCL_SEAT_VAR: &str = "BKCL_SEAT_POSITION";

/// Where the kennel's own election stands, repo-relative — the one home of a
/// path five bash doors and one rust door each used to compose.
///
/// ITS PRESENCE IS THE QUESTION ASKED. The position is a fact about the KENNEL
/// rather than about the tree under cargo, and the two are not always one tree:
/// a lure carrying one small crate holds no kennel, so there is no position to
/// read and no build script that would want one. An absent election is an answer
/// and never a failure; a present one that cannot be read still refuses, which
/// is what keeps the absence from swallowing a real fault.
pub const BKCL_KENNEL_ELECTION: &str = "Tools/bkk/bk0/bkce_roots.txt";

/// Rustup's own environment selector for a channel, which is what states the pin
/// to a program that is NOT cargo.
///
/// TWO SPELLINGS OF ONE PIN, AND ONE HOME. Cargo takes a channel as a leading
/// `+channel` argument and a plugin spawned directly takes none — it is not
/// cargo and would read the token as its own. Rustup honors this variable at
/// every shim it installs, so the channel reaches the compiler either way. Both
/// spellings are composed below from the ONE channel this module reads out of
/// the nearest pin file, so there is no second reading to drift: what differs is
/// how the answer is said, never what was asked.
const ZBKCL_TOOLCHAIN_VAR: &str = "RUSTUP_TOOLCHAIN";

pub const BKCL_GIT_PROGRAM: &str = "git";

/// GIT TAKES A FLOOR, not an exact pin: it is the station's own utility, held
/// by the station's own packaging, and stations differ. The floor is THE LOWEST
/// VERSION THE KENNEL'S OWN INVOCATIONS NEED and is not a round number chosen
/// to look like one — a floor invented above what the code asks for refuses
/// stations for no reason the kennel could name.
///
/// What sets it: `git -C <directory>`, which arrived in 1.8.5 and is the newest
/// thing any invocation of this crate asks for. Everything else the kennel
/// spells is older — `status --porcelain`, `rev-parse`, `log --first-parent`
/// and the `%H`/`%ct` format specifiers. The floor MOVES when an invocation
/// starts asking for something newer, and moving it is part of that edit.
pub const BKCL_GIT_FLOOR: &str = "1.8.5";

/// The version floor rustup must clear, read from `rustup --version`.
///
/// SET AT THIS LANDING TO THE VERSION THIS STATION REPORTS, and lowered only
/// deliberately. Rustup is the toolchain's trust root rather than ground: it
/// fetches and verifies the compiler the whole discipline stands on, so what
/// verifies the toolchain is itself a fact the kennel judges rather than takes
/// on faith.
pub const BKCL_RUSTUP_FLOOR: &str = "1.29.1";

/// The separator past which arguments stop belonging to cargo and start
/// belonging to whatever cargo launched. The one piece of grammar the leash may
/// read without knowing a verb, which is why the discipline's flags stand ahead
/// of it rather than after.
pub const BKCL_SEPARATOR: &str = "--";

/// A cargo invocation composed under the discipline, and what came of it.
#[derive(Debug, Clone)]
pub struct bkcl_Run {
    /// The whole command line as spelled, for the record and for a diagnostic
    /// that means to show what was actually asked.
    pub spelling: String,
    /// The child's exit code, or `None` where a signal took it.
    pub code: Option<i32>,
    /// What broke an attended stream's read before the child closed it, or
    /// `None` where every stream was read to its end or none was read at all.
    ///
    /// A CUT IS THE KENNEL'S OWN FACT, never the child's. The child may have
    /// gone on to exit cleanly, but what it said past the cut reached neither
    /// the counts nor the record, so a run carrying one is a run nobody heard
    /// whole.
    pub cut: Option<String>,
}

impl bkcl_Run {
    /// Whether the invocation succeeded: a clean exit over streams heard whole.
    pub fn bkcl_landed(&self) -> bool {
        self.code == Some(0) && self.cut.is_none()
    }
}

/// An invocation whose streams the caller TOOK rather than inherited, and what
/// the child said on each of them.
#[derive(Debug, Clone)]
pub struct bkcl_Recall {
    /// The invocation as spelled, and the exit it took — the same record a
    /// driven run answers with, carried rather than restated so the two faces
    /// cannot come to describe a run differently.
    pub run: bkcl_Run,
    /// The child's stdout, VERBATIM AND UNDECODED. Cargo's machine-readable
    /// forms are JSON, and a lossy decode here would corrupt an answer before
    /// its reader ever saw it — the one failure a caller could not detect,
    /// because what arrives is still well-formed text.
    pub said: Vec<u8>,
    /// The child's stderr as text, which is where cargo puts its own account of
    /// a refusal. Lossy on purpose: this is read by a person or quoted into a
    /// finding, and is never parsed.
    pub grievance: String,
}

/// Compose and run a cargo invocation under the whole discipline, HANDING the
/// child this process's streams.
///
/// The caller states the verb and whatever that verb owns; the pin, the lock
/// flag and the manifest are the leash's and are not the caller's to spell. That
/// is what makes this a chokepoint rather than a helper — a caller cannot reach
/// cargo with the discipline half-applied, because the parts it could get wrong
/// are not parameters.
///
/// THE CHILD INHERITS THIS PROCESS'S STREAMS, and that is now this face's one
/// reason to stand. Every cargo act the kennel's voice renders — a build, a
/// suite, a lock's re-derivation — takes the attended face below and speaks as
/// the door's own; what is left here is the leash register's verbs other than
/// a build, whose stdout is the CALLER'S data rather than a console. The engine
/// build door reads a dependency tree off that stream to prove the shipped
/// binary links no census crate, and a stream the voice had consumed would
/// match nothing, which that guard reads as passing. A caller that wants the
/// child's answer as data inside this process takes the recall below; the
/// discipline the faces apply is one composition and is stated at it.
///
/// `stated` names environment the child needs and the caller alone knows —
/// applied at the composition, where the fence already sets the tackroom's own.
/// It reaches the child and never the flags: a caller states environment here
/// and arguments in `rest`, and neither road passes the discipline.
pub fn bkcl_drive<I, S>(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    manifest: &Path,
    verb: &str,
    rest: I,
    stated: &[(&str, &OsStr)],
) -> Result<bkcl_Run, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let (mut command, spelling) =
        zbkcl_composed(repository, dispatch, manifest, verb, rest, stated, true)?;

    let status = command.status().map_err(|err| {
        format!(
            "could not run cargo: {} ({})",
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

/// Compose and run a cargo invocation under the whole discipline, TAKING the
/// child's streams instead of handing them on.
///
/// THE DISCIPLINE IS THE DRIVEN ONE, UNCHANGED. The pin, the lock, the manifest
/// and the fence are composed in the one place both faces reach, so a caller
/// cannot get a half-applied leash by asking for the answer instead of the
/// exit. What parts the two is the streams and nothing else.
///
/// WHY A SECOND FACE RATHER THAN A FLAG. The postures are not variants of one
/// act: a driven run hands cargo's stream on to whoever spawned this process,
/// to read as its own; a recalled run exists so a program here reads cargo's own
/// answer, and letting that stream reach a terminal would put a census's data on
/// the operator's screen and nowhere a caller could read it. A boolean between them would make the caller's most
/// consequential choice its least visible one.
///
/// THE EXIT IS THE CHILD'S HERE TOO, and a caller that means to refuse on it
/// must test it: this face returns `Ok` for a cargo that exited nonzero, the
/// refusal being about reaching cargo at all. The failure this shape invites is
/// reading `said` from a run that failed, so a caller reads the code first.
///
/// `stated` carries the caller's environment for the child, exactly as it does
/// at the driven face.
pub fn bkcl_recall<I, S>(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    manifest: &Path,
    verb: &str,
    rest: I,
    stated: &[(&str, &OsStr)],
) -> Result<bkcl_Recall, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let (mut command, spelling) =
        zbkcl_composed(repository, dispatch, manifest, verb, rest, stated, true)?;

    let out = command.output().map_err(|err| {
        format!(
            "could not run cargo: {} ({})",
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

/// What the attended face hands its caller, one at a time, while the child runs.
///
/// A LULL IS AN EVENT, and that is the whole reason this is an enum rather than
/// a line callback. A voice that renders a liveness mark on a cadence needs to
/// be told that time passed with nothing said — which is exactly the moment no
/// line arrives, so a per-line callback can never deliver it. Putting the lull
/// in the stream makes the cadence the leash's mechanism and what to DO about it
/// the caller's, which is the same split the two older faces already draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum bkcl_Heard {
    /// One line of the child's output, newline stripped, from either stream.
    Said(String),
    /// The cadence elapsed with nothing said.
    Lull,
}

/// Compose and run a cargo invocation under the whole discipline, ATTENDING the
/// child's streams line by line as they arrive.
///
/// THE THIRD FACE, AND THE DISCIPLINE IS STILL THE DRIVEN ONE. Everything about
/// the invocation is composed in the one interior place the other two reach, so
/// this face cannot get a half-applied leash either. What parts it from them is
/// WHEN the caller hears the child: the driven face never hears it at all and
/// the recalled face hears it once, whole, after the exit.
///
/// WHY A THIRD FACE RATHER THAN A FLAG ON THE SECOND. A recalled run buffers to
/// completion, so a caller wanting to say something WHILE a suite runs cannot be
/// served by it at any setting — the answer arrives when there is no longer
/// anything to be live about. That is not a variant of the recall; it is the
/// posture the recall structurally excludes, which is what has earned each face
/// its own name here.
///
/// BOTH STREAMS ARE MERGED, DELIBERATELY. The two admitted runners do not agree
/// about which stream carries a verdict — nextest's summary is on stderr, the
/// standard harness's on stdout — so a caller that had to pick a stream would be
/// picking a runner. Merging is also what the record wants: what goes into the
/// log family is the child's WHOLE stream, and a family assembled from two
/// separately-ordered halves would record an interleaving that never happened.
///
/// THE EXIT IS THE CHILD'S, as at both other faces, and this face likewise
/// returns `Ok` for a cargo that exited nonzero.
pub fn bkcl_attend<I, S, F>(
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
    let (mut command, spelling) =
        zbkcl_composed(repository, dispatch, manifest, verb, rest, stated, true)?;
    zbkcrt_coursed(&mut command, dispatch);

    zbkcrt_attended(command, spelling, ZBKCRT_CARGO, cadence, heed)
}

/// The composition every face stands on: the whole discipline applied, and a
/// command not yet run.
///
/// Interior, and it must stay interior. A caller holding a composed `Command`
/// could add to it past the point where the flags were placed, which is exactly
/// the reach the chokepoint exists to deny — the parts a caller could get wrong
/// are not parameters, and they must not become reachable by another road.
///
/// THE DISCIPLINE'S OWN FLAGS COME LAST, after everything the caller spelled,
/// because the leash does not know a verb's interior grammar and must not
/// pretend to. A cargo PLUGIN carries a subcommand of its own — `cargo nextest`
/// takes `run` and `list` — and refuses a flag standing between the two: driven
/// as `cargo nextest --manifest-path <path> --locked list`, cargo-nextest answers
/// `unexpected argument '--locked' found`. Spelling the flags ahead of the
/// caller's arguments is therefore a guess about where one verb's options end,
/// and it is wrong for every plugin. Spelling them after is a guess about
/// nothing: an option is accepted there by cargo's own subcommands and by every
/// plugin alike.
///
/// The one thing that placement must respect is the `--` SEPARATOR, which is not
/// a guess about any verb but the universal mark for "everything past here
/// belongs to what the verb launched". The flags go ahead of it where the caller
/// spelled one, so a test filter never swallows the lock.
pub(crate) fn zbkcl_composed<I, S>(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    manifest: &Path,
    verb: &str,
    rest: I,
    stated: &[(&str, &OsStr)],
    locked: bool,
) -> Result<(Command, String), String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    // THE SIFT IS READ FIRST, ahead of the fence and of every spawn, so a name
    // of a hazard family refuses before anything is asked of the station. The
    // process environment is read here once and nowhere else.
    let inherited: Vec<(std::ffi::OsString, std::ffi::OsString)> = std::env::vars_os().collect();
    let withheld = bkcrf_sifted(&inherited)?;

    let tackroom = bkcrf_fenced(dispatch)?;

    // The crate is where its manifest stands, and the pin is read from there
    // upward. The repository is the walk's bound and nothing else here: which
    // channel answers is a question about the crate, never about where the
    // process happens to be standing.
    let crate_dir = match manifest.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir.to_path_buf(),
        _ => PathBuf::from("."),
    };

    let channel = bkcrc_pin(repository, &crate_dir)?;
    zbkcrc_channel_answers(dispatch, &tackroom, &channel)?;

    let spelled: Vec<std::ffi::OsString> = rest
        .into_iter()
        .map(|arg| arg.as_ref().to_os_string())
        .collect();

    let severed = spelled
        .iter()
        .position(|arg| arg == BKCL_SEPARATOR)
        .unwrap_or(spelled.len());

    // WHICH PROGRAM ANSWERS THIS VERB, decided from the kibble table and never
    // from what the station holds. A kibbled verb is spawned from its own
    // residence with the channel stated in the environment; every other verb is
    // cargo's own, spawned as cargo with the channel stated as its leading
    // argument. The two roads differ in HOW the one channel is said and in
    // nothing else.
    let (mut command, mut spelling) = match bkcl_kibbled(repository, dispatch, verb)? {
        Some(residence) => {
            let mut command = Command::new(&residence);
            command.arg(verb);
            command.env(ZBKCL_TOOLCHAIN_VAR, &channel);
            let spelling = format!(
                "{} {}",
                residence.display(),
                verb, //
            );
            (command, spelling)
        }
        None => {
            let pinned = format!(
                "+{}",
                channel, //
            );
            let mut command = Command::new("cargo");
            command.arg(&pinned).arg(verb);
            let spelling = format!(
                "cargo {} {}",
                pinned,
                verb, //
            );
            (command, spelling)
        }
    };

    // WITHHELD BEFORE ANYTHING BELOW STATES A NAME, though the order cannot
    // bite: the sift withholds no name this composition or a caller states.
    zbkcrf_withheld(&mut command, &withheld);

    let mut say = |command: &mut Command, arg: &OsStr| {
        spelling.push(' ');
        spelling.push_str(&arg.to_string_lossy());
        command.arg(arg);
    };

    for arg in &spelled[..severed] {
        say(&mut command, arg);
    }

    say(&mut command, OsStr::new(BKCL_MANIFEST_FLAG));
    say(&mut command, manifest.as_os_str());

    // THE ONE CONDITIONAL IN THE COMPOSITION, and it is a parameter of this
    // interior function alone — never of a public face, which is the whole
    // reason the lift cannot leak. A caller chooses between named entry points,
    // each of which states in its own name and prose which side of this branch
    // it stands on; no caller passes a boolean, so no caller can pass the wrong
    // one by threading a variable it did not read.
    if locked {
        say(&mut command, OsStr::new(BKCL_LOCKED_FLAG));
    }

    for arg in &spelled[severed..] {
        say(&mut command, arg);
    }

    drop(say);

    zbkcrc_homed(&mut command, &tackroom);

    // THE KENNEL'S OWN SEAT POSITION, STATED FOR EVERY INVOCATION OVER A TREE
    // THAT HOLDS THE KENNEL. The kennel's build script refuses to compile
    // without it, so any crate LINKING the kennel demands it too — and a caller
    // that had to know this would be composing the reading itself, which is
    // exactly the per-door authoring this chokepoint exists to end.
    //
    // STATED FOR EVERY CRATE, NEVER FOR THE KENNEL'S COLLAR ALONE. One crate
    // reads it, and a composition that decided which crate that was would carry
    // a second copy of a fact the build script already owns, while a variable
    // nothing reads costs the child nothing.
    //
    // AN ABSENT ELECTION REMOVES IT RATHER THAN LEAVING IT INHERITED, and that
    // arm is the load-bearing one. Every door that spawns this composition was
    // itself launched by a door that may hold the variable — the kennelman's own
    // suite is exactly that — so a tree holding no kennel would otherwise be
    // handed a position measured over a repository it has never heard of, and
    // stamp an artifact with it.
    match zbkcl_seat(repository)? {
        Some(position) => {
            command.env(BKCL_SEAT_VAR, &position);
        }
        None => {
            command.env_remove(BKCL_SEAT_VAR);
        }
    }

    // THE CALLER'S STATED ENVIRONMENT, applied here because the child's
    // environment is already this composition's to hold — the fence's homes are
    // stated a few lines above, and a caller that reached the child by
    // another road would be outside the chokepoint entirely. What a caller may
    // state is environment and never arguments: the flags are the discipline's,
    // and nothing here lets a caller past them.
    //
    // The muzzle is the standing consumer. The linter reads its lint list from a
    // directory named by an environment variable and by no flag at all, and the
    // muzzle STATES that directory rather than letting the linter search for
    // one, so that one lint list governs crates sharing no root.
    for (name, value) in stated {
        command.env(name, value);
    }

    // NO STDIN, AT EITHER FACE. A cargo that stopped to read from a terminal
    // would hang a door with nothing on screen to say why, and a recalled run
    // has no terminal to stop at.
    command.stdin(Stdio::null());

    Ok((command, spelling))
}

/// The kennel's own seat position where this repository carries the kennel, and
/// `None` where it does not.
///
/// THE WALK IS OVER THE ELECTION, on the precedent every door compiling these
/// sources already sets. A binary's own stamp was weighed and declined: it is
/// the position that process was STRUCK at, which is the seat's only where the
/// caller proved the binary current, and a composition that read it would answer
/// differently than every other door for the same crate.
fn zbkcl_seat(repository: &Path) -> Result<Option<String>, String> {
    let seat = repository.join(BKCL_KENNEL_ELECTION);

    if !seat.is_file() {
        return Ok(None);
    }

    let election = bkcf_guard::bkcf_election(&seat)?;
    bkcf_guard::bkcf_seat_position(repository, &election).map(Some)
}

/// The residence a kibbled verb is spawned from, or `None` where the verb is
/// cargo's own.
///
/// THE PATH TEST IS THE WHOLE CHECK, and it happens here rather than at a door
/// so that no road to a kibbled verb can skip it. A composition that reached a
/// declared-but-unplaced residence would spawn a file that is not there and
/// hand its caller an operating system's error where a sentence naming *heel*
/// belongs.
///
/// A VERB OUTSIDE THE TABLE ANSWERS `None` WITHOUT TOUCHING THE FILESYSTEM,
/// which is what keeps every ordinary cargo invocation free of this reading.
pub fn bkcl_kibbled(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    verb: &str,
) -> Result<Option<PathBuf>, String> {
    let Some((_, named)) = ZBKCL_KIBBLED.iter().find(|(served, _)| *served == verb) else {
        return Ok(None);
    };

    zbkcl_placed(repository, dispatch, named).map(Some)
}

/// The residence a NAMED kibble stands at, proven placed.
///
/// EXTRACTED SO TWO ROADS CANNOT COME TO DISAGREE. The verb table above reaches
/// a kibble by the cargo subcommand it serves; the uv arm reaches one by name,
/// having no cargo verb to be found under. Both owe the identical three
/// readings — the declaration conforms, the residence composes, the file stands
/// — and both owe the identical refusals, which are the kibble's own sentences
/// rather than either caller's. A second copy of this would be a second place
/// for the placement check to be forgotten.
pub(crate) fn zbkcl_placed(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    named: &str,
) -> Result<PathBuf, String> {
    let resolved = crate::bkcq_kibble::bkcq_resolve(repository, dispatch.bkcrd_weaned(), named)?;

    if !resolved.findings.is_empty() {
        let mut said = format!(
            "the kibble '{}' carries {} finding(s), and no door spawns a program declared by a \
             kibble that does not conform:",
            named,
            resolved.findings.len(), //
        );
        for finding in &resolved.findings {
            said.push_str("\n  ");
            said.push_str(finding);
        }
        return Err(said);
    }

    let feedroom = crate::bkcq_kibble::bkcq_feedroom(dispatch)?;
    let residence = resolved.kibble.bkcq_residence(&feedroom);

    if !residence.is_file() {
        return Err(resolved
            .kibble
            .bkcq_absent(&feedroom, dispatch.bkcrd_tabtargets()));
    }

    Ok(residence)
}

/// Prove the station holds a git the kennel's own invocations can be spelled to.
///
/// Asked at the DOOR LAW, which is where every door's first git spawn stands:
/// the law reads the repository through git before anything else happens, so a
/// station without one meets this sentence rather than a failure to read a tree.
pub fn bkcl_git_held() -> Result<(), String> {
    ZBKCRC_GIT_VERDICT.get_or_init(zbkcrc_git_read).clone()
}

/// Resolve a path to its real location, following symlinks.
pub(crate) fn zbkcl_resolved(path: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(path).ok()
}

// eof
