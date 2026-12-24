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

//! *heel* — the converge.
//!
//! THE ONE DOOR THAT CONVERGES, AND NOTHING ELSE DOES. Every other door reports
//! and refuses: the launch seam meeting an outrun binary names this act and
//! stops, because a door that quietly rebuilt what a caller asked it to run
//! would make a build happen at the moment least expected and hide the vintage
//! question behind it. Heel is where that act is performed deliberately, by a
//! caller who typed it.
//!
//! IT IS AN APP'S DOOR ALONE. A suite is never borrowed — its runner compiles it
//! from the source the seat holds, so there is no standing artifact between the
//! source and the verdict for a converge to repair — and a suite collar declares
//! no residence to install into. A suite reaching here is refused rather than
//! served, because the only thing that could be done with it is something other
//! than what was asked.
//!
//! TWO ACTS, AND THE SECOND IS NOT THE FIRST'S SIDE EFFECT. Cargo leaves an
//! artifact where cargo leaves artifacts; a collar declares where the binary its
//! consumers reach STANDS. At one collar those are the same directory and at
//! another they are not, and a door that treated the build as the whole converge
//! would work at the first and silently do half the job at the second. So the
//! install is performed and reported in its own right, the same-directory case
//! included — said as a copy that was not needed rather than passed over in
//! silence, since a reader who cannot tell "installed" from "not attempted" has
//! been told nothing.
//!
//! WHERE CARGO LEAVES THE ARTIFACT IS DERIVED AND THEN PROVEN. The derivation is
//! cargo's own documented layout and the estate's standing practice
//! (`Tools/vok/vob_build.sh` spells the same path by hand), but a derivation is
//! a belief about another program's behavior — the Palisade, where our rules do
//! not reach. So it is CHECKED: nothing standing at the derived path after a
//! build that reported success refuses, naming the path, rather than installing
//! whatever else might be lying around or reporting a converge that did not
//! happen.

use crate::bkce_election;
use crate::bkce_election::bkce_Geography;
use crate::bkcl_leash;
use crate::bkcre_resolve::bkcre_Collar;
use crate::bkcrg_cargo;
use crate::bkcrj_journal;
use brp::brprs_scrivener::brprs_program_copy;
use std::ffi::{
    OsStr,
    OsString, //
};
use std::path::{
    Path,
    PathBuf, //
};

/// Cargo's own verb for the act, AND IT SPELLS A WORD THIS ESTATE RESERVES. The
/// standing is accepted rather than repaired, on the ground the pipeline's
/// listing words and the leash's lock flag already record: `build` here is
/// cargo's own subcommand — a foreign name we did not choose and no rename of
/// ours may move, since renaming it would mean not invoking cargo at all. The
/// reserve governs what this estate MINTS, and this is a spelling quoted rather
/// than minted. Recorded at the site so the next reader meets the ruling instead
/// of re-deriving it.
///
/// PUBLISHED, because the leash register must recognize the verb in a caller's
/// arguments to hand it the build road rather than the inherited one, and a
/// foreign word spelled twice is two things to keep in step.
pub const BKCH_VERB_BUILD: &str = "build";

/// The flags the collar's declared shape is spelled with, the same pair the
/// launch seam spells for a suite and for the same reason: the profile and the
/// features are the collar's declared build shape and never a per-invocation
/// choice. A converge that built at some other shape than the one the collar
/// declares would install an artifact no election could account for.
const ZBKCH_PROFILE_FLAG: &str = "--profile";

pub(crate) const ZBKCH_FEATURES_FLAG: &str = "--features";

/// Where cargo roots its output, unless told otherwise.
pub(crate) const ZBKCH_TARGET_DIR: &str = "target";

/// The environment variable that moves that root. READ RATHER THAN CLEARED,
/// because the leash does not set it and a station that does is entitled to: the
/// kennel's business is to know where the artifact went, not to decide where
/// cargo may put it.
pub const BKCH_TARGET_DIR_VAR: &str = "CARGO_TARGET_DIR";

/// The environment variable a door holding the collar states to the crate it is
/// compiling — the converge, the suite launch and the listing alike — carrying
/// the position walked over THAT COLLAR'S measure. The envelope rules the
/// shape once, and each door states it where it drives the leash.
///
/// THE DOOR'S CONTRACT WITH THE CRATE, and the reason it is its own name: a
/// build compiles the converged crate AND every crate it links, each with its own
/// build script, in ONE environment. The kennel's own build script walks the
/// kennel's election for itself and takes nothing from the environment, and the
/// kennel's library is linked by the very crates this door converges — so a name
/// shared with the kennel's reading would hand a linked kennel the tenant's
/// position and stamp it with a tree it was not measured over. Two elections
/// answer two questions and need two names, and only one of them travels by
/// environment at all.
///
/// A crate that wants the reading declares a build script reading this name; a
/// crate that does not is unaffected, an unread variable costing the child
/// nothing.
pub const BKCH_COLLAR_POSITION_VAR: &str = "BKCH_COLLAR_POSITION";

/// The three profiles cargo maps onto a directory named for something else, and
/// the directories they land in. Every other profile — `release`, which names
/// its own, and any the collar invents — is its own name.
const ZBKCH_PROFILE_DEV: &str = "dev";

const ZBKCH_PROFILE_TEST: &str = "test";

const ZBKCH_PROFILE_BENCH: &str = "bench";

const ZBKCH_DIR_DEBUG: &str = "debug";

const ZBKCH_DIR_RELEASE: &str = "release";

/// A composed converge: what the leash is to build, where cargo will leave it,
/// and where the collar says it stands.
///
/// The three ride together because the report owes all three and a caller that
/// re-derived any of them could name a different one than the act performed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct bkch_Converge {
    /// The manifest the leash is told, joined from the repository root.
    pub manifest: PathBuf,
    /// Cargo's own verb.
    pub verb: String,
    /// Everything after the verb, in the order the leash will spell it.
    pub rest: Vec<OsString>,
    /// Where cargo leaves the artifact.
    pub struck: PathBuf,
    /// Where the collar says the binary its consumers reach stands.
    pub residence: PathBuf,
}

impl bkch_Converge {
    /// The invocation as it will be spelled, for a diagnostic that means to show
    /// what was actually asked. The leash composes the real one; this is the part
    /// this module chose.
    pub fn bkch_spelling(&self) -> String {
        let mut said = self.verb.clone();
        for argument in &self.rest {
            said.push(' ');
            said.push_str(&argument.to_string_lossy());
        }
        said
    }

    /// Whether cargo already leaves the artifact at the collar's residence.
    ///
    /// COMPARED AS RESOLVED PATHS, so a residence reached through a symlink or
    /// spelled with a `.` still answers the same. An unresolvable path — one that
    /// does not stand yet, which is the ordinary case before the first build —
    /// falls back to the spelled comparison rather than answering false, because
    /// false here means "copy", and a copy onto its own source truncates the file
    /// it is reading.
    pub fn bkch_seated(&self) -> bool {
        match (
            std::fs::canonicalize(&self.struck),
            std::fs::canonicalize(&self.residence),
        ) {
            (Ok(struck), Ok(residence)) => struck == residence,
            _ => self.struck == self.residence,
        }
    }
}

/// The directory cargo names for a profile.
///
/// CARGO'S RULE, RESTATED AND NOT INVENTED: `dev` and `test` share `debug`,
/// `release` and `bench` share `release`, and a custom profile takes its own
/// name. The three that need saying are the three that do not name themselves;
/// `release` and every custom profile fall out of the general case, which is why
/// they are absent from the match rather than spelled into it.
///
/// `bench` IS ONE OF THE THREE and reads as the exception it is: it is the only
/// one whose directory is another profile's name rather than a word of its own,
/// and a mapping written from the debug pair alone gets it wrong silently — the
/// artifact lands in `release` and the derivation looks in `bench`.
pub fn bkch_profile_dir(profile: &str) -> &str {
    match profile {
        ZBKCH_PROFILE_DEV | ZBKCH_PROFILE_TEST => ZBKCH_DIR_DEBUG,
        ZBKCH_PROFILE_BENCH => ZBKCH_DIR_RELEASE,
        other => other,
    }
}

/// Where cargo will leave this collar's artifact.
///
/// THE TARGET ROOT IS THE MANIFEST'S OWN unless the environment moves it, which
/// is cargo's rule and the estate's shape both: the workspace election is
/// deferred and every crate stands its own root, so a manifest's `target/` is
/// this crate's and no other's.
///
/// A relative `CARGO_TARGET_DIR` joins onto the REPOSITORY rather than onto the
/// process's working directory. They are the same directory for every door,
/// which is why the choice can be made honestly here rather than left to
/// whichever the caller happened to hold.
pub fn bkch_struck(repository: &Path, collar: &bkcre_Collar) -> PathBuf {
    let manifest = repository.join(collar.bkcre_field("BKRR_MANIFEST"));

    let root = match std::env::var_os(BKCH_TARGET_DIR_VAR) {
        Some(declared) => repository.join(declared),
        None => match manifest.parent() {
            Some(dir) => dir.join(ZBKCH_TARGET_DIR),
            None => repository.join(ZBKCH_TARGET_DIR),
        },
    };

    root.join(bkch_profile_dir(collar.bkcre_field("BKRR_PROFILE")))
        .join(collar.bkcre_field("BKRR_TARGET"))
}

/// Compose the converge for one app collar.
///
/// EVERY DECLARED FIELD IS SPELLED AND NONE IS INFERRED, which is the launch
/// seam's discipline held at the other end of the same collar: an artifact built
/// at a shape the collar did not declare is one the election cannot speak for,
/// and the election is the whole reason this act exists.
pub fn bkch_compose(
    repository: &Path,
    geography: &bkce_Geography,
    collar: &bkcre_Collar,
) -> Result<bkch_Converge, String> {
    if !collar.bkcre_app() {
        return Err(format!(
            "the collar '{}' names a suite, and a suite is never converged — its runner compiles \
             it from the source this seat holds, so no artifact stands between the source and the \
             verdict for a converge to repair, and a suite collar declares no residence to install \
             into",
            collar.name, //
        ));
    }

    let mut rest: Vec<OsString> = Vec::new();

    let profile = collar.bkcre_field("BKRR_PROFILE");
    if !profile.trim().is_empty() {
        rest.push(OsString::from(ZBKCH_PROFILE_FLAG));
        rest.push(OsString::from(profile.trim()));
    }

    let features = collar.bkcre_field("BKRR_FEATURES");
    if !features.trim().is_empty() {
        rest.push(OsString::from(ZBKCH_FEATURES_FLAG));
        rest.push(OsString::from(
            features.split_whitespace().collect::<Vec<&str>>().join(" "),
        ));
    }

    // THE INSTALL TARGET IS THE SEAT'S OWN RESIDENCE, joined onto the work tree
    // and never onto the delivered root. Under self-geography the two are one
    // tree and the join has always answered this; under dispatch they are not,
    // and the sentence below is what keeps the join honest when they part.
    let residence = bkce_election::bkce_residence(repository, collar);

    if let Some(delivered) = geography.bkce_delivered() {
        if zbkch_within(&residence, delivered) {
            return Err(format!(
                "the collar '{}' would install at {}, which stands inside the delivered root at \
                 {} — a seat's build never lands on a delivered tree, whatever any position says. \
                 The delivered root is the borrow candidate every linked worktree reads and a \
                 binary written there is written into every one of their elections at once; this \
                 seat converges its OWN residence in the tree it entered, and a work tree standing \
                 inside its own main worktree is where the two stop being told apart",
                collar.name,
                residence.display(),
                delivered.display(), //
            ));
        }
    }

    Ok(bkch_Converge {
        manifest: repository.join(collar.bkcre_field("BKRR_MANIFEST")),
        verb: BKCH_VERB_BUILD.to_string(),
        rest,
        struck: bkch_struck(repository, collar),
        residence,
    })
}

/// Whether an install target resolves inside a delivered root.
///
/// CANONICALIZED WHERE BOTH STAND AND COMPARED AS SPELLED WHERE THEY DO NOT,
/// which is the same fallback `bkch_seated` takes and for the same reason: a
/// residence that has never been built does not stand yet, and that ordinary
/// case must not be the one the guard goes quiet on. Resolving is a
/// STRENGTHENING — it catches a residence reached through a symlink or spelled
/// with a `.` — and the lexical reading underneath it is what makes this act
/// answerable with no repository on disk, which is what lets its own hurdles
/// pose a fabricated seat.
///
/// THE ROOT ITSELF COUNTS AS INSIDE. A residence that IS the delivered root is
/// the worst case rather than an edge one, and `starts_with` on a path answers
/// component by component, so no prefix of a sibling directory name can be
/// mistaken for containment.
fn zbkch_within(target: &Path, delivered: &Path) -> bool {
    zbkch_resolved(target).starts_with(zbkch_resolved(delivered))
}

/// A path with as much of it resolved as actually stands, the rest left as
/// spelled.
///
/// A WHOLE-PATH `canonicalize` IS THE WRONG INSTRUMENT HERE, and its failure mode
/// is the one that matters: an install target does not stand before the first
/// converge, so the ordinary case is precisely the one where resolving the whole
/// path fails — and a guard that fell back to a bare lexical reading there would
/// go quiet exactly when a symlinked work tree made the lexical reading wrong.
/// Resolving the longest standing ANCESTOR gives the containment question a real
/// answer whether or not the leaf has ever been built.
fn zbkch_resolved(path: &Path) -> PathBuf {
    if let Ok(real) = std::fs::canonicalize(path) {
        return real;
    }

    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => zbkch_resolved(parent).join(name),
        _ => path.to_path_buf(),
    }
}

/// Build a composed converge through the leash under the voice, and hand back
/// the run beside whether it built.
///
/// THE BUILD ROAD (`bkch_voiced_build`), never the recall: a caller who typed a
/// converge is watching a compiler work, so it is told the work as it goes —
/// the heartbeat, each diagnostic, the verdict — rather than holding the whole
/// build silent and then replaying it.
///
/// THE COLLAR'S POSITION RIDES ACROSS THE EXEC BOUNDARY, because a converged
/// crate cannot walk it for itself: a build script runs with cargo's environment
/// and no repository to ask, and the reading wants the collar's measure,
/// which only the door holding the collar has. A crate declaring a build script
/// that reads it is stamped with the tree it was built from; a crate declaring
/// none is unaffected, an unread variable costing the child nothing.
///
/// WALKED HERE RATHER THAN AT THE COMPOSITION, and the line is the one the
/// composition draws for itself: composing is pure over the collar and answerable
/// with no repository on disk, which is what lets its own hurdles pose a
/// fabricated seat and read back a spelling. Walking a position asks git, so a
/// reading placed there would make the pure act fallible on the filesystem and
/// would take the reading whether or not anything was ever built with it. The
/// drive is already impure and already holds the repository.
///
/// The collar is taken here rather than read back off the converge for the same
/// reason: the converge carries what the REPORT owes, and this position is not
/// reported.
pub fn bkch_build(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    collar: &bkcre_Collar,
    converge: &bkch_Converge,
) -> Result<(bkcl_leash::bkcl_Run, bool), String> {
    // AHEAD OF THE SEAT AS WELL AS AHEAD OF CARGO. Walking a position asks git
    // and costs a process; refusing first on a file that is simply not there
    // hands the operator the door to run without spending it.
    crate::bkcre_resolve::bkcre_exergue_stands(repository, collar)?;

    let seat = bkce_election::bkce_seat(repository, &collar.measure.bkcrm_pathspecs())?;

    bkch_voiced_build(
        repository,
        dispatch,
        &converge.manifest,
        &converge.rest,
        &[(BKCH_COLLAR_POSITION_VAR, OsStr::new(seat.as_str()))],
    )
}

/// Run one cargo build as a captured child under the voice: the launch mark,
/// the heartbeat, one line per diagnostic and the verdict on the console, and
/// cargo's whole stream in the record where one stands.
///
/// THE BUILD ROAD, AND EVERY BUILD THE KENNEL ISSUES TAKES IT: the converge,
/// the kibble's build from source, and the leash register's build verb, which
/// the estate's own build doors reach. Cargo's per-crate progress goes to the
/// record and never to the console, so a build sounds like a test.
///
/// THE MESSAGE FORMAT IS THIS ROAD'S AND NEVER A CALLER'S. The voice reads the
/// form it asks for, so the flag is spelled here, ahead of whatever the caller
/// spelled — never past a separator, which would hand it to what cargo launched.
///
/// Answers the run, whose exit stays cargo's, beside whether it built by the
/// voice's verdict.
pub fn bkch_voiced_build(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    manifest: &Path,
    rest: &[OsString],
    stated: &[(&str, &OsStr)],
) -> Result<(bkcl_leash::bkcl_Run, bool), String> {
    let voice = bkcrg_cargo::bkcrg_Cargo::bkcrg_build(
        dispatch,
        &bkcrj_journal::bkcrj_Record::bkcrj_invocation(),
    )?;

    zbkch_voiced_build(voice, repository, dispatch, manifest, rest, stated)
}

/// The build road over a voice the caller opened — the hurdle's seam, where a
/// voice speaking onto a console the hurdle holds at a cadence it can wait out
/// is handed in.
pub(crate) fn zbkch_voiced_build(
    mut voice: bkcrg_cargo::bkcrg_Cargo,
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    manifest: &Path,
    rest: &[OsString],
    stated: &[(&str, &OsStr)],
) -> Result<(bkcl_leash::bkcl_Run, bool), String> {
    let mut asked: Vec<OsString> = vec![OsString::from(bkcrg_cargo::BKCRG_MESSAGE_FORMAT)];
    asked.extend(rest.iter().cloned());

    let mut launch = format!(
        "launching: {}",
        BKCH_VERB_BUILD, //
    );
    for argument in &asked {
        launch.push(' ');
        launch.push_str(&argument.to_string_lossy());
    }
    launch.push_str(&format!(
        " over {}",
        manifest.display(), //
    ));
    voice.bkcrg_launch(&launch)?;

    voice.bkcrg_ride(|cadence, heed| {
        bkcl_leash::bkcl_attend(
            repository,
            dispatch,
            manifest,
            BKCH_VERB_BUILD,
            &asked,
            stated,
            cadence,
            heed,
        )
    })
}

/// Put the struck artifact at the collar's residence, and say whether anything
/// moved.
///
/// THE DERIVED PATH IS PROVEN BEFORE ANYTHING IS COPIED. A build that reported
/// success and left nothing where this module said it would means the
/// derivation is wrong, which is a fact worth a loud refusal: installing
/// whatever else stands at the residence, or reporting a converge that did not
/// happen, are the two ways to turn a wrong belief into a wrong artifact.
///
/// THE RESIDENCE IS THE ONLY THING WRITTEN, and its directory is made where it
/// does not stand. Nothing else on disk is touched by this door.
pub fn bkch_install(converge: &bkch_Converge) -> Result<bool, String> {
    if !converge.struck.is_file() {
        return Err(format!(
            "the build reported success and nothing stands at {} — that path is where cargo's own \
             layout says this collar's artifact lands, derived from the manifest's directory, the \
             declared profile and the declared target. Refused rather than installing whatever \
             else may stand at the residence: a converge that cannot find what it built has not \
             converged",
            converge.struck.display(), //
        ));
    }

    if converge.bkch_seated() {
        return Ok(false);
    }

    if let Some(home) = converge.residence.parent() {
        std::fs::create_dir_all(home).map_err(|err| {
            format!(
                "could not make the residence at {}: {}",
                home.display(),
                err, //
            )
        })?;
    }

    brprs_program_copy(&converge.struck, &converge.residence).map_err(|err| {
        format!(
            "could not install {} at {}: {}",
            converge.struck.display(),
            converge.residence.display(),
            err, //
        )
    })?;

    Ok(true)
}

/// The lock every write of the tackroom is taken under, and the seconds a
/// caller waits for it.
///
/// `mkdir` IS THE PORTABLE ATOMIC PRIMITIVE — one caller wins and every other
/// gets `AlreadyExists` — and the pattern is `Tools/vok/vot_toolchain.sh`'s,
/// cited rather than redesigned: the same store is provisioned by that fence,
/// and a second locking scheme over one directory would be two schemes that do
/// not see each other.
/// THE DIRECTORY'S NAME SPELLS NO GOVERNED WORD, which the value and not the
/// concept is what decides. `lock` stands as a governed word's blocked face, and
/// the concurrency sense keeps the word in prose and in the identifiers below —
/// what may not carry it is a DECLARED VALUE, which duplicates a governed
/// spelling away from its home and would move under a remint whatever it meant.
/// So the directory is named for what holding it grants, which is also what the
/// guard below is called.
pub const BKCH_HELD: &str = "bkch-kibble.held";

const ZBKCH_LOCK_WAIT: u64 = 300;

/// The tackroom lock, held for one converge.
///
/// A GUARD RATHER THAN A PAIR OF CALLS, so the release cannot be forgotten on a
/// road a caller did not think about.
pub struct bkch_Held {
    at: PathBuf,
}

impl bkch_Held {
    /// Give the lock back.
    pub fn zbkch_release(self) {
        let _ = std::fs::remove_dir(&self.at);
    }
}

/// Take the kibble root's lock, or die naming the stale directory to remove.
///
/// THE WAIT AND ITS SENTENCE ARE THE FENCE'S, cited rather than redesigned
/// (`Tools/vok/vot_toolchain.sh`): a caller that timed out without naming the
/// directory would leave its reader to find a lock they cannot see.
///
/// COMPOSED FROM THE ROOT AND NEVER RE-DERIVED FROM A RESIDENCE, so the lock a
/// converge waits behind is the one its own root holds. The root is made here
/// where it does not stand, which is how a posed root comes to exist at all.
pub(crate) fn zbkch_lock(
    feedroom: &crate::bkcq_kibble::bkcq_Feedroom,
) -> Result<bkch_Held, String> {
    let quarter = feedroom.bkcq_root();

    std::fs::create_dir_all(quarter).map_err(|err| {
        format!(
            "could not make {}: {}",
            quarter.display(),
            err, //
        )
    })?;

    let at = quarter.join(BKCH_HELD);

    let mut waited = 0;
    loop {
        match std::fs::create_dir(&at) {
            Ok(()) => return Ok(bkch_Held { at }),
            Err(err) if err.kind() != std::io::ErrorKind::AlreadyExists => {
                return Err(format!(
                    "could not take {}: {}",
                    at.display(),
                    err, //
                ));
            }
            Err(_) => {}
        }

        if waited >= ZBKCH_LOCK_WAIT {
            return Err(format!(
                "timed out after {}s waiting for the tackroom's kibble lock. If no other clone is \
                 converging a kibble, the lock is stale — remove it: {}",
                ZBKCH_LOCK_WAIT,
                at.display(), //
            ));
        }

        std::thread::sleep(std::time::Duration::from_secs(1));
        waited += 1;
    }
}

/// The file a heel holds for the length of its converge, beneath the checkout's
/// loosebox.
///
/// NAMED FOR WHAT HOLDING IT GRANTS, on the tackroom lock's own ground: a
/// declared value spells no governed word.
pub const BKCH_HEEL_HELD: &str = "bkch-heel.held";

/// The checkout's yard, held by one heel at a time.
///
/// TWO HEELS IN ONE CHECKOUT SHARE WHAT NO TOOLCHAIN GUARDS. Cargo locks its own
/// build directory and its package cache, and uv says it is safe to run many of
/// its commands at once, even against one environment — but the day's sweep
/// ahead of a rust converge empties every yard in the tree, and the install
/// after it copies onto the residence in place. Those are the kennel's own
/// writes, so the kennel orders them: a heel holds this for its whole converge,
/// and a second heel in the same checkout waits. Heels in different checkouts
/// share only the tackroom, which the toolchains' own locks and the kibble lock
/// already answer for, so they never meet here.
///
/// THE OPERATING SYSTEM'S FILE LOCK AND NOT A DIRECTORY, unlike the tackroom
/// lock above, because the door that takes this one ends by exiting the
/// process from a dozen places, a fatal among them, and no guard's drop runs
/// there. The system releases a file lock when its holder's handle closes, which
/// every exit does, an interrupted one included, so a yard is never left held by
/// a heel that is gone and there is no stale lock to name or to time out on. The
/// file itself stays; it is the lock on it that is held.
pub struct bkch_Yard {
    zbkch_file: std::fs::File,
}

impl bkch_Yard {
    /// Give the yard back before the process ends.
    pub fn bkch_release(self) {
        let _ = self.zbkch_file.unlock();
    }
}

/// Take the checkout's yard, saying one line through `waiting` if another heel
/// holds it, and hold it until the guard is released or the process ends.
///
/// TRIED FIRST AND WAITED FOR SECOND, so the line is said exactly when there is
/// a wait and never otherwise: the ordinary heel finds the yard free and says
/// nothing more than it said before this lock stood. The line names the file,
/// so a reader who sees a wait they did not expect can see what is held.
///
/// THE LOOSEBOX IS HANDED IN, read at the door's face, so a hurdle poses its own
/// and shares the yard with no other hurdle's.
pub fn bkch_yard(loosebox: &Path, waiting: impl FnOnce(&Path)) -> Result<bkch_Yard, String> {
    let at = loosebox.join(BKCH_HEEL_HELD);

    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&at)
        .map_err(|err| {
            format!(
                "could not open the heel's yard at {}: {}",
                at.display(),
                err, //
            )
        })?;

    match file.try_lock() {
        Ok(()) => return Ok(bkch_Yard { zbkch_file: file }),
        Err(std::fs::TryLockError::WouldBlock) => waiting(&at),
        Err(std::fs::TryLockError::Error(err)) => {
            return Err(format!(
                "could not take the heel's yard at {}: {}",
                at.display(),
                err, //
            ));
        }
    }

    file.lock().map_err(|err| {
        format!(
            "could not take the heel's yard at {}: {}",
            at.display(),
            err, //
        )
    })?;

    Ok(bkch_Yard { zbkch_file: file })
}

// eof
