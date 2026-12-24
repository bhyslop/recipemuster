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

//! Where one python collar's environment and the stores it draws on stand, and
//! what the kennel states to uv on every invocation.
//!
//! THE SEAT IS COMPOSED FROM DECLARED ROOTS, NEVER FOUND. The environment stands
//! under the checkout's loosebox and the interpreters and caches under the
//! station's tackroom; every road below composes those paths and hands them to
//! uv as stated settings, so no invocation reads a default of uv's own.

use crate::bkcx_python::{
    bkcx_Collar, //
    BKCX_PIN_FILE,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf, //
};

/// The kennel's own quarter, the segment standing between a shared root and
/// anything this kit places beneath it.
///
/// ONE SPELLING FOR TWO ROOTS. It names the kennel's quarter of the station's
/// tackroom, where the kibble residences already stand, and the kennel's quarter
/// of the checkout's loosebox, where a project's environment stands. Both are
/// roots the kennel shares with other tenants, and a quarter is what says whose
/// a directory is without asking the root to know.
const ZBKCRS_QUARTER: &str = "bkk";

/// Where the managed interpreters stand under the tackroom quarter.
const ZBKCRS_INTERPRETERS: &str = "python";

/// Where uv keeps what it downloaded, under the tackroom quarter.
///
/// ONE DIRECTORY AND NOT TWO. The store's ruling names uv's wheel cache and its
/// archive cache, and uv holds both beneath ONE cache root it takes from one
/// variable — read from uv's own roster rather than supposed. A kennel stating
/// two names would be inventing a knob uv does not carry.
const ZBKCRS_CACHE: &str = "uv-cache";

/// Where the interpreter's compiled bytecode stands, under the loosebox quarter.
///
/// KEYED ON THE PROJECT LIKE THE ENVIRONMENT BESIDE IT, and for the environment's
/// own reason: one project is shared by several collars, so keying on the collar
/// would give one project as many bytecode trees as it has collars.
const ZBKCRS_BYTECODE: &str = "pycache";

/// Where an interpreter executable would land if one were ever written, under
/// the loosebox quarter.
///
/// IT IS A GUARD AND NOT A DESTINATION. The kennel spawns interpreters by
/// absolute path and reads no executable from here; what this directory is for
/// is to stand where uv's default would otherwise be — a directory on the
/// operator's own `PATH`, in the operator's own home — so that a write the
/// suppression below failed to stop lands somewhere the checkout owns and the
/// disband can reach. It is expected to stay empty, and an executable found here
/// is the suppression having failed rather than this directory having worked.
const ZBKCRS_EXECUTABLES: &str = "bin";

/// Where one collar's environment and the stores it draws on stand.
///
/// THE FOUR RIDE TOGETHER BECAUSE THE ENVIRONMENT NAMES ALL FOUR, and a caller
/// that re-derived any of them could state a path the converge did not use.
#[derive(Debug, Clone)]
pub struct bkcrs_Seat {
    /// This collar's own project environment, under the checkout's loosebox.
    pub environment: PathBuf,
    /// The managed interpreter store, shared by every collar on the station.
    pub store: PathBuf,
    /// uv's cache, shared by every collar on the station.
    pub cache: PathBuf,
    /// The executable directory the interpreter install is fenced into.
    pub executables: PathBuf,
    /// Where the interpreter writes the bytecode it compiles.
    ///
    /// A FENCE AND NOT A STORE. Python writes a `__pycache__` beside every module
    /// it imports, WHICH MEANS INSIDE THE SOURCE TREE — and it was observed doing
    /// exactly that: a suite drive left the lure's own project dirty, so the
    /// door's next drive refused the repository it had just run over. Bytecode is
    /// derived and rebuildable, which the store's ruling places under the
    /// loosebox; this names where, so the interpreter writes it there instead of
    /// beside the sources.
    pub bytecode: PathBuf,
}

/// Compose one collar's seat under NAMED roots.
///
/// THE PURE HALF, AND IT IS PURE SO IT CAN BE HURDLED, on the kibble residence's
/// own precedent: the reading below consults the process environment, which a
/// hurdle could only pose by WRITING — and a written environment is shared by
/// every hurdle the harness runs in parallel, so a hurdle posing a root would be
/// deciding its neighbours' answers.
///
/// THE ENVIRONMENT IS KEYED ON THE PROJECT'S PATH WITHIN THE CHECKOUT AND NOT ON
/// THE COLLAR'S NAME. The store's ruling is that one project is shared by several
/// collars, so keying on the collar would give one project as many environments
/// as it has collars — each synced from the same lock, and each a full copy. The
/// project path is what the environment is OF; the collar is only what asked for
/// it.
///
/// NO SEGMENT IS ADDED BENEATH THE PROJECT PATH, which is the identity ruling
/// spelled as a path: no word was minted for an environment, so an environment is
/// spoken of by its project and stands AT the directory its project's path names.
pub fn bkcrs_seat_at(loosebox: &Path, tackroom: &Path, collar: &bkcx_Collar) -> bkcrs_Seat {
    let quartered = loosebox.join(ZBKCRS_QUARTER);

    bkcrs_Seat {
        environment: quartered.join(collar.bkcx_project()),
        store: tackroom.join(ZBKCRS_QUARTER).join(ZBKCRS_INTERPRETERS),
        cache: tackroom.join(ZBKCRS_QUARTER).join(ZBKCRS_CACHE),
        executables: quartered.join(ZBKCRS_EXECUTABLES),
        bytecode: quartered.join(ZBKCRS_BYTECODE).join(collar.bkcx_project()),
    }
}

/// What the python plane provisions under NAMED roots, collar by collar or
/// not: the managed interpreter store and uv's cache under the tackroom's
/// quarter, and the checkout's quarter of the loosebox, where every
/// environment, the fenced executables and the bytecode stand.
///
/// THE ROOTS A BLEACH EMPTIES, composed from the same spellings the seat is, so
/// the door that empties them cannot come to hold a second idea of where they
/// stand.
pub fn bkcrs_provisions_at(loosebox: &Path, tackroom: &Path) -> Vec<PathBuf> {
    vec![
        tackroom.join(ZBKCRS_QUARTER).join(ZBKCRS_INTERPRETERS),
        tackroom.join(ZBKCRS_QUARTER).join(ZBKCRS_CACHE),
        loosebox.join(ZBKCRS_QUARTER),
    ]
}

/// Compose one collar's seat from the roots this station declared.
///
/// The two readings refuse in their own sentences — the loosebox names the
/// dispatch that composes it, the tackroom names the fence — so a station
/// misprovisioned on either axis meets the sentence its own root owns rather
/// than one this module invented.
pub fn bkcrs_seat(
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    collar: &bkcx_Collar,
) -> Result<bkcrs_Seat, String> {
    let loosebox = crate::bkcc_record::bkcc_loosebox(dispatch)?;
    let tackroom = crate::bkcrf_fence::bkcrf_fenced(dispatch)?;

    Ok(bkcrs_seat_at(&loosebox, &tackroom, collar))
}

/// How much of the network one invocation may reach, and whether it may build.
///
/// THE POSTURE IS THE ONLY AXIS THE ROSTER VARIES ON, and it carries exactly the
/// two lifts the launch envelope's routine-download ruling admits — the converge
/// reaches an index, the converge's install step alone reaches an interpreter,
/// and every other door on every other verb is sealed — and the one bar the
/// tamed-build premise states: the lock-authoring door resolves under the global
/// build bar, so a resolution that would have to build refuses instead. A caller
/// elects a posture by name, so no door can reach a lift or lose a bar by
/// threading a boolean it did not read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum bkcrs_Posture {
    /// Every door but the converge and the lock-authoring door: offline, and no
    /// interpreter is downloaded.
    Sealed,
    /// The converge's sync: an index is reachable, and no interpreter is
    /// downloaded. The bar it states is per package and rides beside the roster
    /// (`bkcrs_barred`), because the global form refuses the project's own
    /// editable build.
    Reaching,
    /// The lock-authoring door alone: an index is reachable, no interpreter is
    /// downloaded, and every build is barred, so a dependency with no wheel for
    /// an environment the project declares refuses the resolution naming the
    /// package and the environment (BKr_hpt's reading at the lock).
    Authoring,
    /// The converge's install step, and nothing else in the kennel: an
    /// interpreter may be downloaded.
    Fetching,
}

/// uv's own names for what the kennel states, spelled once.
///
/// EVERY ONE OF THESE WAS READ OUT OF UV RATHER THAN REMEMBERED, and two of them
/// are why that matters: the project-environment variable is documented under one
/// subcommand's help and honoured by the others, and the preference variable
/// appears in no help text this kennel greps yet is real — uv refuses a bogus
/// value for it, naming its four. A roster composed from what the help pages
/// happen to list would have carried neither.
///
/// The environment names are uv's own, declared as xenonym spelling lines under
/// that authority's carrier.
/// An environment variable a neighbour reads is that neighbour's spelling as
/// much as a subcommand is, and the carrier declares it on that ground.
const ZBKCRS_VAR_ENVIRONMENT: &str = "UV_PROJECT_ENVIRONMENT";

const ZBKCRS_VAR_STORE: &str = "UV_PYTHON_INSTALL_DIR";

const ZBKCRS_VAR_CACHE: &str = "UV_CACHE_DIR";

const ZBKCRS_VAR_EXECUTABLES: &str = "UV_PYTHON_BIN_DIR";

const ZBKCRS_VAR_PREFERENCE: &str = "UV_PYTHON_PREFERENCE";

const ZBKCRS_VAR_DOWNLOADS: &str = "UV_PYTHON_DOWNLOADS";

const ZBKCRS_VAR_INSTALL_BIN: &str = "UV_PYTHON_INSTALL_BIN";

const ZBKCRS_VAR_ENV_FILE: &str = "UV_NO_ENV_FILE";

const ZBKCRS_VAR_OFFLINE: &str = "UV_OFFLINE";

const ZBKCRS_VAR_NO_BUILD: &str = "UV_NO_BUILD";

const ZBKCRS_VAR_NO_BUILD_PACKAGE: &str = "UV_NO_BUILD_PACKAGE";

/// PYTHON'S OWN NAME AND NOT UV'S, and the only one on this roster that is.
///
/// IT IS STATED HERE BECAUSE THE ROSTER IS WHAT REACHES THE CHILD'S CHILD. What
/// the kennel spawns is uv, and what uv spawns is an interpreter; a knob spelled
/// as a flag would hold for the one invocation that spelled it, and the write it
/// suppresses is one EVERY python this kennel reaches would otherwise make. The
/// guard that matters is the one no future door can forget, which is the same
/// reasoning the executable suppression above records.
const ZBKCRS_VAR_PYCACHE: &str = "PYTHONPYCACHEPREFIX";

/// The one variable an app's entry point is handed: where the interpreter writes
/// the bytecode it compiles.
///
/// AN APP IS SPAWNED BY ABSOLUTE PATH AND NEVER THROUGH UV, so it meets none of
/// the roster the kennel states to uv — and the converge installs the project
/// itself as editable, so its modules are imported from the source tree, where
/// the interpreter would otherwise write bytecode beside them. Only this variable
/// rides: the app's environment is otherwise its caller's, as a rust app's is.
pub fn bkcrs_app_bytecode(seat: &bkcrs_Seat) -> (&'static str, OsString) {
    (ZBKCRS_VAR_PYCACHE, seat.bytecode.clone().into_os_string())
}

/// The interpreter preference the kennel states, which is uv's own spelling for
/// "the managed store and nothing the station happens to hold".
const ZBKCRS_ONLY_MANAGED: &str = "only-managed";

/// The download postures, in uv's own spelling.
const ZBKCRS_NEVER: &str = "never";

const ZBKCRS_MANUAL: &str = "manual";

/// uv's spelling for a boolean stated in the environment.
const ZBKCRS_ON: &str = "1";

const ZBKCRS_OFF: &str = "0";

/// What the kennel states to uv on every invocation.
///
/// THIS IS THE WHOLE OF THE KENNEL'S CONTROL OVER UV, and the design says so
/// twice: there is no file format of the kennel's own, and the validation over
/// the project's files is the other half rather than a second authority. What is
/// stated here beats both the project's own uv table and any `uv.toml` standing
/// above the project, so a knob on this roster is a knob no file on the station
/// can move.
///
/// THE CONFIGURATION FLAG IS NOT HERE AND MUST NOT BE ADDED. uv's no-config flag
/// would drop the project's own uv table — its index declarations with it, and
/// silently — so a project pinning a private index would resolve from the public
/// one under a green exit. The residue this leaves is honest and is named rather
/// than papered over: a knob the kennel does NOT state can still be moved by a
/// discovered `uv.toml`, and closing that is the validation's work and not the
/// environment's.
///
/// THE EXECUTABLE SUPPRESSION IS STATED AS ENVIRONMENT AND NOT AS A FLAG, which
/// is what makes it total. The install step spells the flag too, but a flag holds
/// only where it is spelled, and the guard that matters is the one no future door
/// can forget: an interpreter write is suppressed for every uv this kennel
/// spawns, on every verb, whether or not that verb was thought about here.
pub fn bkcrs_stated(seat: &bkcrs_Seat, posture: bkcrs_Posture) -> Vec<(&'static str, OsString)> {
    let mut stated: Vec<(&'static str, OsString)> = vec![
        (
            ZBKCRS_VAR_ENVIRONMENT,
            seat.environment.clone().into_os_string(),
        ),
        (ZBKCRS_VAR_STORE, seat.store.clone().into_os_string()),
        (ZBKCRS_VAR_CACHE, seat.cache.clone().into_os_string()),
        (
            ZBKCRS_VAR_EXECUTABLES,
            seat.executables.clone().into_os_string(),
        ),
        (ZBKCRS_VAR_PREFERENCE, OsString::from(ZBKCRS_ONLY_MANAGED)),
        (ZBKCRS_VAR_INSTALL_BIN, OsString::from(ZBKCRS_OFF)),
        (ZBKCRS_VAR_ENV_FILE, OsString::from(ZBKCRS_ON)),
        (ZBKCRS_VAR_PYCACHE, seat.bytecode.clone().into_os_string()),
    ];

    stated.push((
        ZBKCRS_VAR_DOWNLOADS,
        OsString::from(match posture {
            bkcrs_Posture::Fetching => ZBKCRS_MANUAL,
            bkcrs_Posture::Sealed | bkcrs_Posture::Reaching | bkcrs_Posture::Authoring => {
                ZBKCRS_NEVER
            }
        }),
    ));

    // EVERY POSTURE STATES THE VARIABLE, AND THE REACHING ONES STATE IT FALSE
    // RATHER THAN LEAVING IT OFF THE ROSTER. Two reasons, and the second is the
    // sharper: every door that spawns uv was itself launched by a door that may
    // hold the variable, so an unstated offline would seal a converge that is
    // entitled to reach — and it would do it by making a fetch fail, which reads
    // as a network fault rather than as a posture. And uv REFUSES AN EMPTY
    // BOOLEAN outright, naming the variable and expecting a boolish value, so
    // clearing one by stating nothing is not available here even where it would
    // have read well.
    stated.push((
        ZBKCRS_VAR_OFFLINE,
        OsString::from(match posture {
            bkcrs_Posture::Sealed => ZBKCRS_ON,
            bkcrs_Posture::Reaching | bkcrs_Posture::Authoring | bkcrs_Posture::Fetching => {
                ZBKCRS_OFF
            }
        }),
    ));

    // THE GLOBAL BUILD BAR IS STATED ON EVERY POSTURE AND TRUE ON ONE. Stated
    // everywhere for the offline knob's reason — a door that inherited the bar
    // from its launcher would refuse the project's own build and read as a build
    // fault rather than a posture. True at the lock-authoring door alone, where
    // locking a project with static metadata reads its manifest and builds
    // nothing (benched: the three exemplars re-lock byte-identical under it),
    // so every dependency that would have to be built refuses there, naming the
    // package and the environment. The converge's bar is per package and rides
    // beside this roster (`bkcrs_barred`): under the global form uv refuses the
    // project's own editable build, its help text's exemption notwithstanding.
    stated.push((
        ZBKCRS_VAR_NO_BUILD,
        OsString::from(match posture {
            bkcrs_Posture::Authoring => ZBKCRS_ON,
            bkcrs_Posture::Sealed | bkcrs_Posture::Reaching | bkcrs_Posture::Fetching => ZBKCRS_OFF,
        }),
    ));

    stated
}

/// The converge's bar: every package the lock carries but the project's own,
/// named to uv as the packages it may not build (BKr_hpt).
///
/// THE PROJECT ITSELF IS NEVER ON THIS ROSTER, and the reader composing it
/// (`bkcrl_lock_packages`) leaves it off by the lock's own source entry rather
/// than by name: named here, the project's editable build refuses exactly as it
/// does under the global bar, benched. An empty roster is stated empty rather
/// than withheld, uv accepting it, so that a dependency-free project meets the
/// same variable every other project does.
pub fn bkcrs_barred(packages: &[String]) -> (&'static str, OsString) {
    (
        ZBKCRS_VAR_NO_BUILD_PACKAGE,
        OsString::from(packages.join(" ")),
    )
}

/// The exact patch version this collar's project pins.
///
/// READ FROM THE PIN FILE AND NEVER FROM THE MANIFEST, because they answer
/// different questions: the manifest states which versions the project is
/// COMPATIBLE with, and the pin states which one this environment is BUILT on.
/// The validation above already refuses a pin that is a bare floor rather than an
/// exact patch, so a collar reaching this reader carries three components.
pub fn bkcrs_pinned(repository: &Path, collar: &bkcx_Collar) -> Result<String, String> {
    let path = repository.join(collar.bkcx_project()).join(BKCX_PIN_FILE);

    let said = std::fs::read_to_string(&path).map_err(|err| {
        format!(
            "could not read {}: {}",
            path.display(),
            err, //
        )
    })?;

    let pinned = said.trim().to_string();

    if pinned.is_empty() {
        return Err(format!(
            "{} stands but names no version — the pin is what the interpreter install is spelled \
             with, so an empty one would install whatever uv thought newest",
            path.display(), //
        ));
    }

    Ok(pinned)
}

/// Where a venv keeps the programs it installed.
const ZBKCRS_VENV_BIN: &str = "bin";

/// The stated roster as the leash takes it.
///
/// SPELLED ONCE FOR THE WHOLE FAMILY. Every door that spawns uv needs this
/// conversion and none of them needs a different one, so a second copy would be
/// a second chance for one door to hand the leash a roster another would not.
pub fn bkcrs_borne<'a>(
    stated: &'a [(&'static str, OsString)],
) -> Vec<(&'static str, &'a std::ffi::OsStr)> {
    stated
        .iter()
        .map(|(name, value)| (*name, value.as_os_str()))
        .collect()
}

/// Where this collar's entry point stands.
///
/// THE KENNEL DECIDED THIS PATH AND THE COLLAR DECLARES ONLY THE NAME, which is
/// the family's one-field ruling spelled as a join: a python app's entry point
/// stands in the venv the kennel itself sited under the loosebox, so a residence
/// field would ask a collar to restate a fact the kennel already settled.
pub fn bkcrs_entry(seat: &bkcrs_Seat, collar: &bkcx_Collar) -> PathBuf {
    seat.environment
        .join(ZBKCRS_VENV_BIN)
        .join(collar.bkcx_field("BKRP_BYNAME"))
}

// eof
