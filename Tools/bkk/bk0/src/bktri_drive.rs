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

//! The drives a hurdle makes over a lure: the dispatch file a drive composes, the
//! kennel spawned bare over the seat with every inherited name of the kit
//! stripped, the programs planted ahead of the station's own path, and the suite's
//! own dispatch, read for what a drive carries forward or withholds.
//!
//! A drive hands its child one name, the pointer to the composed file, and the
//! child reads its dispatch's values there and nowhere else.

use super::bktu_lure::{
    bktu_Lure,
    zbktu_armed,
    zbktu_put, //
    BKTU_TEMP_ROOT_VAR,
};
use brp::brprc_catena::brprc_read;
use std::path::{
    Path,
    PathBuf, //
};
use std::process::{
    Command,
    Output, //
};

/// The pointer a dispatch hands its course: the one name the suite reads its
/// dispatch's values through, and the one name of the kit a drive hands its
/// child kennel.
pub const BKTRI_DISPATCH_FILE_VAR: &str = "BURD_BURD_FILE";

/// The station's tackroom, read from the suite's own dispatch file and written
/// into every dispatch file a drive composes, since a lure's child stands on
/// the station's toolchain store whatever seat it is handed.
pub const BKTRI_TACKROOM_VAR: &str = "BURD_TACKROOM";

/// The stem every name the dispatch writes into its file wears, which is how a
/// drive tells a stated pair for the file from one for the child's environment.
const ZBKTRI_DISPATCH_FAMILY: &str = "BURD_";

/// The substrate's declaration that a run keeps NO record, written into every
/// dispatch file a drive composes.
///
/// A HURDLE-SPAWNED KENNEL KEEPS NO RECORD, and saying so is honest rather
/// than a softening. The drive hands the child this lure's temp root and
/// composes no log family, so the child keeps no record whatever else it is
/// told. The declaration stands because the harness stands in for a tabtarget,
/// and a tabtarget is what declares a log mode: this is the substrate's own
/// word that the run asked for none.
pub const BKTRI_NO_LOG_VAR: &str = "BURD_NO_LOG";

/// The dispatch's output directory, which a drive is handed a lure-local one of
/// rather than inheriting the session's.
pub const BKTRI_OUTPUT_DIR_VAR: &str = "BURD_OUTPUT_DIR";

/// The checkout's own loosebox, where a door keeps memory that must outlive the
/// per-invocation directory — the delouse's day among it. A drive is handed a
/// lure-local one for the same reason it is handed its own output directory and
/// temp root: a child inheriting the session's would keep its memory where the
/// run executing it keeps its own.
pub const BKTRI_LOOSEBOX_DIR_VAR: &str = "BURD_LOOSEBOX_DIR";

/// The root the dispatch folded and keyed the loosebox beneath, which a door
/// handing a child the same root reads rather than climbing out of the loosebox.
///
/// A PLAIN DRIVE STATES THE LURE'S SEAT. The lure's loosebox is a directory of
/// that seat and is not keyed on the lure's dirname, so the two do not compose
/// as a dispatch composes them; a hurdle needing them to agree states both, the
/// root and the loosebox keyed beneath it.
pub const BKTRI_LOOSEBOX_ROOT_DIR_VAR: &str = "BURD_LOOSEBOX_ROOT_DIR";

/// The dispatch's config directory, which a bare kennel spawn does not inherit
/// and is handed this lure's own in its place.
///
/// THE KENNEL READS ITS WEANED SET THERE, so a child that inherited the
/// driver's config directory would run the driver's declarations over the
/// lure's tree without any hurdle noticing. The strip keeps the driver's out and
/// the spawn states the lure's moorings, committed inside the lure's own
/// repository the way every consumer keeps its moorings.
pub const BKTRI_CONFIG_DIR_VAR: &str = "BURD_CONFIG_DIR";

/// What a BARE KENNEL SPAWN does not inherit: every family the kit speaks across
/// an exec, the environment regime alone excepted.
///
/// WIDE ON PURPOSE, because the child reads its dispatch's values from the file
/// the drive composes and from nowhere else. A dispatch value the driver carried
/// that survived into the child would make the hurdle's verdict a function of
/// which tabtarget drove the suite — the config directory above all, which is
/// the driver's seat and never the lure's, and the log family, whose names are
/// ABSOLUTE PATHS INTO THE DRIVER'S OWN RECORD: a child kennel opening them
/// truncates the very files the run executing this hurdle is writing, which is
/// exactly what was found in the field, the whole suite's record standing at
/// seventy-eight lines of one hurdle's python output. The station facts the
/// child genuinely stands on — the tackroom above all — reach it through the
/// composed file. `BURE_` passes untouched, being the substrate's
/// operator-ambient channel by design.
///
/// THE POSED KIBBLE ROOT IS STRIPPED AS WELL, and that is what makes a drive over
/// the lure itself a STATION drive: a root the driver happened to carry would
/// otherwise reach a child that was never handed one. A posed root reaches a
/// child by one road only, the haynet's own drive, which states it.
const ZBKTRI_SPAWN_STRIPPED: &[&str] = &[
    "BUC_",
    "BURC_",
    ZBKTRI_DISPATCH_FAMILY,
    "BURS_",
    "BURV_",
    "BURX_",
    ZBKTRI_FOLIO_FAMILY,
    BKTRI_FEEDROOM_VAR, //
];

/// The kennel's own variable carrying a posed kibble root — its constant read
/// from the other side, asserted equal by a hurdle rather than merely intended
/// to agree.
pub const BKTRI_FEEDROOM_VAR: &str = "BKCQ_FEEDROOM";

/// The zipper's folio channel, stripped from every spawn beside the config
/// directory.
///
/// IT IS A CALLER'S ARGUMENT AND NOT A SETTING, which is what makes a leak
/// through it read as a real regression: driving this suite as
/// `tt/bkw-m.Mush.sh suite-buk` once put `BUZ_FOLIO=suite-buk` in the running
/// process, a composed seat's whistle read it as its own argument, and three
/// hurdles went red against a refusal meant for somebody else. The substrate
/// seat's own dispatch strips it; a bare kennel spawn is the other road into a
/// child and owes the same strip.
pub(crate) const ZBKTRI_FOLIO_FAMILY: &str = "BUZ_";

/// The dispatch's timestamp, which a drive is handed one of rather than
/// inheriting the session's.
///
/// A DRIVE STANDS ON A DAY, because the delouse keeps its cadence by the
/// dispatch's own reckoning and refuses where none is stated. A hurdle proving
/// what the sweep does on a second drive states this itself — the same day to
/// prove the cadence holds, another to prove it lapses — and the value here is
/// what every other drive stands on.
pub const BKTRI_NOW_VAR: &str = "BURD_NOW_STAMP";

/// The day every drive stands on unless the hurdle states another.
pub const BKTRI_NOW: &str = "20260101-000000-0-0";

/// The three members the own-log mode composes, reached by their shared stem so
/// a withholding cannot come to carry two of three.
const ZBKTRI_LOG_FAMILY: &str = "BURD_LOG_";

/// The basename a drive's dispatch file wears in the lure's seat — the
/// dispatch's own name for the file.
const ZBKTRI_DISPATCH_FILE: &str = "burd.env";

/// How many dispatch files this process's drives have composed, so two drives
/// over one lure, or one hurdle's parallel neighbours, never share a file.
static ZBKTRI_DRIVES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The program cargo reaches for when a collar's runner is nextest — named here
/// because a narrowed path is composed by finding the directories that hold it.
const ZBKTRI_NEXTEST: &str = "cargo-nextest";

/// One field of the suite's own dispatch file, read through the pointer its
/// course was handed, or `None` where the file assigns it blank or not at all.
///
/// AN ABSENT POINTER, OR ONE NAMING NO READABLE FILE, REFUSES THE HURDLE: the
/// suite's dispatch values stand in that file and nowhere else, so a run lacking
/// it was not launched through the substrate.
pub fn bktri_suite_said(field: &str) -> Option<String> {
    let pointer = std::env::var_os(BKTRI_DISPATCH_FILE_VAR).unwrap_or_else(|| {
        panic!(
            "{} is unset. The kennel's hurdles read their dispatch's values from the file it \
             names and reach for no ambient directory; drive the suite through its own door",
            BKTRI_DISPATCH_FILE_VAR, //
        )
    });
    let regime = brprc_read(Path::new(&pointer)).unwrap_or_else(|err| {
        panic!(
            "{} names no readable dispatch file: {}",
            BKTRI_DISPATCH_FILE_VAR,
            err, //
        )
    });

    regime
        .brprc_scalar(field)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// The suite's own dispatch file's text with its log family withheld, for a
/// hurdle reading over the host tree itself.
///
/// THE LOG FAMILY IS WITHHELD because under the own-log mode those three names
/// are the RECORD OF THE KENNEL DRIVING THIS SUITE: a hurdle opening a voice over
/// them would truncate the very record its own run is being written into.
#[allow(dead_code)]
pub fn bktri_suite_withheld() -> String {
    let pointer = std::env::var_os(BKTRI_DISPATCH_FILE_VAR).unwrap_or_else(|| {
        panic!(
            "{} is unset; drive the suite through its own door",
            BKTRI_DISPATCH_FILE_VAR, //
        )
    });
    std::fs::read_to_string(&pointer)
        .unwrap_or_else(|err| {
            panic!(
                "{} names no readable file: {}",
                BKTRI_DISPATCH_FILE_VAR,
                err, //
            )
        })
        .lines()
        .filter(|line| !line.trim_start().starts_with(ZBKTRI_LOG_FAMILY))
        .map(|line| {
            format!(
                "{}\n",
                line, //
            )
        })
        .collect()
}

/// The station's tackroom the suite's dispatch names — empty where it names
/// none, which the kennel's fence then refuses in its own words.
pub fn bktri_suite_tackroom() -> PathBuf {
    PathBuf::from(bktri_suite_said(BKTRI_TACKROOM_VAR).unwrap_or_default())
}

/// The substrate a seat is composed against: the tools directory of the tree this
/// suite was built from, which is the tree the hurdle is running in.
///
/// Reached by path from the crate's own manifest, so the kit under test is the
/// one standing in that tree and never a copy the kennel holds. A tree missing
/// the shared gate refuses here, naming the path, rather than failing several
/// processes deep in bash with a message about something else.
/// Take the named families off a child's environment.
///
/// THE ONE PLACE A STRIP IS SPELLED, which is why the two spawns hand it a roster
/// rather than each walking the environment for themselves: what must come off
/// differs by what the child re-establishes, but the act does not, and two walks
/// would be two places for a family to be forgotten. Prefixes, so an exact name
/// is its own family of one.
pub(crate) fn zbktri_strip(child: &mut Command, families: &[&str]) {
    for (name, _) in std::env::vars() {
        if families.iter().any(|family| name.starts_with(family)) {
            child.env_remove(name);
        }
    }
}

/// Where one program stands on THIS station's own path.
///
/// The walk is the shell's own: each element of `PATH` in order, the first file
/// that stands wins. Written here rather than shelled out to, because a hurdle
/// asking a shell where a program is would be asking the very lookup it is about
/// to narrow.
fn zbktri_resolved(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;

    std::env::split_paths(&path)
        .map(|directory| directory.join(program))
        .find(|candidate| candidate.is_file())
}

impl bktu_Lure {
    /// This lure's plain dispatch file — the values every drive over it is
    /// handed, written fresh in the lure's seat — for an in-process reading to
    /// take exactly what a child would be handed.
    #[allow(dead_code)]
    pub fn bktri_dispatch_file(&self) -> PathBuf {
        let file = self.zbktu_seat_dir().join(ZBKTRI_DISPATCH_FILE);
        zbktu_put(&file, &self.zbktri_dispatch_text(&[]));
        file
    }

    /// The text of a plain dispatch file over this lure: its moorings, its output
    /// pair, its loosebox and root, the day, no log, and the station's tackroom,
    /// with every stated pair wearing the dispatch's stem written over its own
    /// field.
    ///
    /// THE KENNEL'S READER IS THE ONE CHECK ON IT. Nothing here validates the
    /// text: a value the reader refuses is a refusal the child gives, which is
    /// the reading a hurdle stating one is driving.
    fn zbktri_dispatch_text(&self, stated: &[(&str, &std::ffi::OsStr)]) -> String {
        let mut fields: Vec<(String, String)> = vec![
            (
                BKTRI_CONFIG_DIR_VAR.to_string(),
                self.bktu_moorings().display().to_string(),
            ),
            (
                BKTRI_OUTPUT_DIR_VAR.to_string(),
                self.output.display().to_string(),
            ),
            (
                BKTU_TEMP_ROOT_VAR.to_string(),
                self.temp.display().to_string(),
            ),
            (BKTRI_NO_LOG_VAR.to_string(), "1".to_string()),
            (
                BKTRI_LOOSEBOX_DIR_VAR.to_string(),
                self.loosebox.display().to_string(),
            ),
            (
                BKTRI_LOOSEBOX_ROOT_DIR_VAR.to_string(),
                self.zbktu_seat_dir().display().to_string(),
            ),
            (BKTRI_NOW_VAR.to_string(), BKTRI_NOW.to_string()),
            (
                BKTRI_TACKROOM_VAR.to_string(),
                bktri_suite_tackroom().display().to_string(),
            ),
        ];

        for (name, value) in stated {
            if name.starts_with(ZBKTRI_DISPATCH_FAMILY) && *name != BKTRI_DISPATCH_FILE_VAR {
                fields.retain(|(held, _)| held != name);
                fields.push((name.to_string(), value.to_string_lossy().into_owned()));
            }
        }

        fields
            .iter()
            .map(|(name, value)| {
                format!(
                    "{}=\"{}\"\n",
                    name,
                    value, //
                )
            })
            .collect()
    }

    /// Run the kennel as a child over this lure and hand back what it said.
    ///
    /// A hurdle that SPAWNS the kennel reaches it here, exactly as one that
    /// composes a seat does: this is the only home, and a bare `Command` in a
    /// hurdle would be the second one.
    ///
    /// THE CALLER NAMES THE BINARY, and it must be the one cargo just built —
    /// `CARGO_BIN_EXE_<bin>`, which cargo exports to an integration test and to
    /// nothing else. It is a parameter rather than a reading taken here because
    /// that export is out of scope where this file compiles as a unit-test
    /// module of the lib, and a surface reaching for a name on the path would
    /// judge some artifact other than the run's own.
    ///
    /// The lure is reached by the child's WORKING DIRECTORY, which is how a door
    /// finds the repository it is standing in.
    ///
    /// `asked` is what the child is told, a door word and whatever that door
    /// takes. It is a slice rather than an option because a bare drive — the
    /// kennel asked to report its own making — is one value of it and not a
    /// separate act, and two entry points would let the two drift.
    ///
    /// `dead_code` is allowed because this method's callers stand in the
    /// integration seat, which compiles this file as a crate of its own; the lib
    /// test build compiles it too and reaches none of them.
    #[allow(dead_code)]
    pub fn bktri_drive(&self, kennel: &Path) -> Output {
        self.bktri_drive_door(kennel, &[])
    }

    /// Run the kennel as a child over this lure, spelling a door and whatever it
    /// takes, and hand back what it said.
    ///
    /// THE SAME SPAWN AS ABOVE, with the arguments a caller would type. The bare
    /// drive asks the kennel about itself and is the narrowest case of this one
    /// rather than a second road to a child, which is why it delegates: a second
    /// `Command` in this file would be the thing the surface exists to prevent,
    /// one file down.
    #[allow(dead_code)]
    pub fn bktri_drive_door(&self, kennel: &Path, door: &[&str]) -> Output {
        self.bktri_drive_stating(kennel, door, &[])
    }

    /// Run the kennel as a child over this lure, STATING what it is asked and
    /// what environment it stands in, and hand back what it said.
    ///
    /// THE ONE SPAWN, which is why both faces above delegate to it: a hurdle
    /// planting an environment and one planting nothing must reach the door the
    /// same way, or the plant is being compared against a differently-launched
    /// control.
    ///
    /// THE SEAT'S OWN OUTPUT PAIR IS STATED ON EVERY DRIVE, ahead of whatever the
    /// caller states, so a door that banks a fact file writes into this lure's
    /// directories rather than into the ones the run executing the hurdle is
    /// using. A caller may still state either name itself — the last statement
    /// wins — which is how a hurdle proves what a door does when a directory is
    /// absent or already carries the file.
    ///
    /// WHAT A HURDLE STATES HERE IS THE STATION AS THE DOOR WILL SEE IT. A
    /// mismatch or an absence is a fact about the programs a station holds, and
    /// the only honest way to compose one is to hand the child a station that
    /// holds them differently — never by reaching into the kennel and telling it
    /// something untrue about the one it is standing on.
    ///
    /// A POSED KIBBLE ROOT IS NEVER STATED HERE. It reaches a child through the
    /// haynet's own drive and no other, so a hurdle stating one by hand would be
    /// opening the road the two seat types exist to close.
    #[allow(dead_code)]
    pub fn bktri_drive_stating(
        &self,
        kennel: &Path,
        args: &[&str],
        stated: &[(&str, &std::ffi::OsStr)],
    ) -> Output {
        assert!(
            stated.iter().all(|(name, _)| *name != BKTRI_FEEDROOM_VAR),
            "{} is stated by a haynet's drive alone, never by hand",
            BKTRI_FEEDROOM_VAR, //
        );

        self.zbktri_spawn(kennel, args, stated, &[])
    }

    /// Run the kennel as a child over this lure with names PLANTED in its
    /// environment as they are spelled, the dispatch's own among them, and hand
    /// back what it said.
    ///
    /// THE ROAD A STATED PAIR NEVER TAKES. A stated pair wearing the dispatch's
    /// stem is written into the composed file, so no statement can put a
    /// dispatch value where the kennel's start reads its environment; a hurdle
    /// proving that start refuses one plants it here, the drive otherwise the
    /// same spawn as every other, so the plant is compared against a control
    /// launched the same way.
    #[allow(dead_code)]
    pub fn bktri_drive_planting(
        &self,
        kennel: &Path,
        args: &[&str],
        planted: &[(&str, &std::ffi::OsStr)],
    ) -> Output {
        self.zbktri_spawn(kennel, args, &[], planted)
    }

    /// The one spawn, beneath both seats' roads.
    ///
    /// THE CHILD IS HANDED A DISPATCH FILE OF ITS OWN and the pointer naming it,
    /// and nothing else of the kit. A pair the caller states wearing the
    /// dispatch's stem is written into that file over the lure's own value —
    /// which is how a hurdle proves what a door does when a directory is absent,
    /// or a log family composed — and never into the child's environment; a
    /// stated environment-regime pair and any name of no kit family reach the
    /// environment as stated.
    ///
    /// THE POINTER ITSELF IS THE ONE DISPATCH NAME A CALLER STATES FOR THE
    /// ENVIRONMENT: stated, it replaces the drive's own, and stated empty it is
    /// withdrawn — which is how a hurdle proves what the kennel does handed a
    /// pointer naming no file, or no pointer at all.
    ///
    /// A PLANTED PAIR reaches the child's environment as spelled, after every
    /// statement, whatever family it wears.
    pub(crate) fn zbktri_spawn(
        &self,
        kennel: &Path,
        args: &[&str],
        stated: &[(&str, &std::ffi::OsStr)],
        planted: &[(&str, &std::ffi::OsStr)],
    ) -> Output {
        let mut child = Command::new(kennel);
        child.current_dir(&self.root).args(args);

        zbktri_strip(&mut child, ZBKTRI_SPAWN_STRIPPED);

        let drive = ZBKTRI_DRIVES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let file = self.zbktu_seat_dir().join(format!(
            "drive-{}-{}",
            drive,
            ZBKTRI_DISPATCH_FILE, //
        ));
        zbktu_put(&file, &self.zbktri_dispatch_text(stated));
        child.env(BKTRI_DISPATCH_FILE_VAR, &file);

        for (name, value) in stated {
            if *name == BKTRI_DISPATCH_FILE_VAR && value.is_empty() {
                child.env_remove(name);
            } else if *name == BKTRI_DISPATCH_FILE_VAR || !name.starts_with(ZBKTRI_DISPATCH_FAMILY)
            {
                child.env(name, value);
            }
        }

        for (name, value) in planted {
            child.env(name, value);
        }

        child.output().unwrap_or_else(|err| {
            panic!(
                "could not run {} over the lure: {}",
                kennel.display(),
                err, //
            )
        })
    }

    /// This station's own PATH with a `cargo-nextest` OF THE HURDLE'S CHOOSING
    /// standing ahead of it.
    ///
    /// THE PLANT IS A PROGRAM, NOT A CLAIM. What a station holds is decided by
    /// what answers when a program is spawned, so a hurdle proving the kennel
    /// reads a version composes a program that answers one — the same road a
    /// station reaches a differently-versioned nextest by.
    ///
    /// AHEAD OF THE STATION'S PATH IS ENOUGH, AND THAT IS A FACT ABOUT THE
    /// FENCE. Cargo looks for a subcommand in `CARGO_HOME/bin` before it looks
    /// on the path, and under the fence `CARGO_HOME` is the tackroom's own — in
    /// which no nextest stands, the estate's nextest collars reaching one on the
    /// path. So a shim at the front of the path is what the child finds. A
    /// station that had installed nextest into its cargo home would need the
    /// plant there instead, and this face would then be proving nothing; the
    /// hurdles below asserting the SHIM'S OWN version rather than merely a
    /// refusal are what would catch that.
    #[allow(dead_code)]
    pub fn bktri_shimmed(&self, name: &str, version: &str) -> std::ffi::OsString {
        let ahead = self.zbktri_bin(name);

        zbktu_armed(
            &ahead.join(ZBKTRI_NEXTEST),
            &format!(
                "#!/bin/sh\necho \"cargo-nextest {} (planted by a hurdle)\"\n",
                version, //
            ),
        );

        let mut elements: Vec<PathBuf> = vec![ahead];

        if let Some(standing) = std::env::var_os("PATH") {
            elements.extend(std::env::split_paths(&standing));
        }

        std::env::join_paths(elements).expect("a composed path element carries no separator")
    }

    /// A PATH carrying only the programs a door needs, AND NO NEXTEST — the
    /// station that never installed one.
    ///
    /// TWO MOVES, AND BOTH ARE NEEDED. Every directory of the station's own path
    /// that HOLDS a nextest is dropped — which is the narrowing itself — and the
    /// programs named in `carried` are re-exposed ahead of what remains, as
    /// scripts that exec the file they resolved to. The second move is forced by
    /// the first: on this station nextest stands in the very directory cargo
    /// does, so a path that merely dropped directories would drop cargo with it
    /// and prove a station with no cargo rather than one with no nextest.
    ///
    /// WHAT REMAINS OF THE STATION'S PATH IS KEPT rather than replaced by the
    /// carried list, because a suite that actually RUNS needs more than the
    /// programs the kennel spawns — a linker, an assembler, whatever the
    /// toolchain reaches for. The control drive is the one that would find that
    /// out, and it should find out by running rather than by a hurdle author
    /// guessing the list.
    #[allow(dead_code)]
    pub fn bktri_nextestless(&self, name: &str, carried: &[&str]) -> std::ffi::OsString {
        let only = self.zbktri_bin(name);

        for program in carried {
            let found = zbktri_resolved(program).unwrap_or_else(|| {
                panic!(
                    "'{}' stands nowhere on this station's path, so a hurdle cannot carry it \
                     forward into a narrowed one",
                    program, //
                )
            });

            zbktu_armed(
                &only.join(program),
                &format!(
                    "#!/bin/sh\nexec {} \"$@\"\n",
                    found.display(), //
                ),
            );
        }

        let mut elements: Vec<PathBuf> = vec![only];

        if let Some(standing) = std::env::var_os("PATH") {
            elements.extend(
                std::env::split_paths(&standing)
                    .filter(|directory| !directory.join(ZBKTRI_NEXTEST).is_file()),
            );
        }

        std::env::join_paths(elements).expect("a composed path element carries no separator")
    }

    /// A directory of the hurdle's own beside the lure, holding each named
    /// program armed with the body the hurdle composes, on
    /// `bktrh_rustup_shimmed`'s ground: what a station holds is what answers when
    /// it is spawned.
    #[allow(dead_code)]
    pub fn bktri_programs(&self, name: &str, programs: &[(&str, &str)]) -> PathBuf {
        let dir = self.zbktri_bin(name);
        for (program, body) in programs {
            zbktu_armed(&dir.join(program), body);
        }
        dir
    }

    /// A directory of composed programs, made and answered.
    ///
    /// It stands OUTSIDE the git repository the lure is — under the temp root
    /// beside it rather than within it — because everything the lure holds is
    /// committed and a door refuses an uncommitted tree. A bin directory written
    /// into the lure would dirty the very repository the hurdle then drives a
    /// door over, and the refusal met would be the door law's rather than the
    /// one under test.
    ///
    /// It outlives the lure's own removal, standing beside rather than beneath
    /// it, and that is accepted: it is a few hundred bytes under the dispatch's
    /// own temp root, which the dispatch clears.
    pub(crate) fn zbktri_bin(&self, name: &str) -> PathBuf {
        let bin = self.root.parent().unwrap_or(&self.root).join(format!(
            "bktu-bin-{}",
            name, //
        ));
        let _ = std::fs::remove_dir_all(&bin);
        std::fs::create_dir_all(&bin).unwrap_or_else(|err| {
            panic!(
                "could not make {}: {}",
                bin.display(),
                err, //
            )
        });
        bin
    }
}

// eof
