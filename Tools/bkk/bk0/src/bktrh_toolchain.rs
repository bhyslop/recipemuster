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

//! The toolchains a hurdle poses: a tackroom of its own beside the lure, planted
//! toolchains whose compilers answer what the hurdle says, and a planted rustup
//! that lays and uninstalls them, so the station's store is touched by nothing.
//!
//! The station's own channels are read here for one question only, which of the
//! toolchains the hurdles require it is missing.

use super::bktri_drive::bktri_suite_tackroom;
use super::bktu_lure::{
    bktu_Lure,
    zbktu_armed, //
    BKTU_REQUIRED_TOOLCHAINS,
};
use std::path::{
    Path,
    PathBuf, //
};
use std::process::Command;

/// The stem a posed tackroom's directory wears beside the lure, ahead of the
/// hurdle's own name.
#[allow(dead_code)]
pub const BKTRH_TACKROOM_STEM: &str = "bktu-tackroom-";

/// The two homes beneath a tackroom, as the fence composes them.
const ZBKTRH_RUSTUP_DIR: &str = "rustup";

const ZBKTRH_CARGO_DIR: &str = "cargo";

/// The host a planted compiler declares: a made-up triple, so nothing a planted
/// answer says could be mistaken for a station's.
#[allow(dead_code)]
pub const BKTRH_PLANTED_HOST: &str = "frabjous-host";

/// The programs and the record a planted rustup stands among.
const ZBKTRH_RUSTUP: &str = "rustup";

const ZBKTRH_RUSTUP_RECORD: &str = "rustup-asked.txt";

const ZBKTRH_PLANTED_COMPILER: &str = "planted-compiler";

/// The cargo a planted rustup stands beside, as rustup's installer lays the two
/// in one directory.
const ZBKTRH_CARGO: &str = "cargo";

/// The programs a seat's dispatch and its coordinator spawn by name off the
/// path. A directory holding rustup and any of these cannot be dropped from a
/// composed path without taking the program with it.
const ZBKTRH_DISPATCH_NEEDS: &[&str] = &[
    "bash",
    "sh",
    "env",
    "git",
    "cat",
    "mkdir",
    "date",
    "rm",
    "cp",
    "mv",
    "ln",
    "ls",
    "sed",
    "grep",
    "tr",
    "sort",
    "head",
    "tail",
    "dirname",
    "basename",
    "mktemp",
    "tee",
    "touch",
    "chmod",
    "uname",
    "wc",
];

/// This station's own PATH with every directory holding a `rustup` dropped, so
/// a drive under it finds no rustup however the station laid one.
///
/// A DIRECTORY IS NEVER DROPPED QUIETLY. One holding rustup and also a program
/// the dispatch spawns by name would take that program with it, and the drive
/// would then fail for the program's absence rather than rustup's, so the
/// hurdle is red, naming the directory and what it holds: a hurdle that cannot
/// compose its premise on this station says so and is never skipped.
#[allow(dead_code)]
pub fn bktrh_path_rustupless() -> Vec<PathBuf> {
    let standing = std::env::var_os("PATH").unwrap_or_default();
    let mut kept = Vec::new();
    for dir in std::env::split_paths(&standing) {
        if !dir.join(ZBKTRH_RUSTUP).is_file() {
            kept.push(dir);
            continue;
        }
        let held: Vec<&str> = ZBKTRH_DISPATCH_NEEDS
            .iter()
            .copied()
            .filter(|program| dir.join(program).is_file())
            .collect();
        assert!(
            held.is_empty(),
            "{} holds rustup and also {:?}, which a dispatch spawns by name, so no path without \
             rustup can be composed here",
            dir.display(),
            held, //
        );
    }
    kept
}

/// A compiler's program body answering the verbose version with `release` and
/// the planted host, in the labels rustc itself prints.
#[allow(dead_code)]
pub fn bktrh_answering(release: &str) -> String {
    format!(
        "#!/bin/sh\nprintf 'release: %s\\nhost: %s\\n' '{}' '{}'\n",
        release,
        BKTRH_PLANTED_HOST, //
    )
}

/// A compiler's program body answering the release its OWN toolchain directory
/// names — `<channel>-<planted host>/bin/rustc` answers `<channel>` — so one
/// planted rustup can lay several channels and each proves as itself.
#[allow(dead_code)]
pub fn bktrh_answering_its_channel() -> String {
    format!(
        "#!/bin/sh\n\
         z_laid=\"${{0%/bin/rustc}}\"\n\
         z_laid=\"${{z_laid##*/}}\"\n\
         printf 'release: %s\\nhost: %s\\n' \"${{z_laid%-{host}}}\" '{host}'\n",
        host = BKTRH_PLANTED_HOST, //
    )
}

/// Where a laid toolchain keeps the compiler's driver library, and the name a
/// planted one wears there: the channel proof's own signature read from the
/// other side, a `librustc_driver-` stem under `lib`.
const ZBKTRH_TOOLCHAIN_LIB: &str = "lib";

const ZBKTRH_DRIVER_LIBRARY: &str = "librustc_driver-planted.dylib";

/// Lay a toolchain directory under a posed tackroom's rustup home, in rustup's
/// own layout, and hand back that rustup home.
///
/// `compiler` is the program body the toolchain's compiler runs, laid beside
/// the driver library a whole toolchain carries; or `None` for a directory whose
/// compiler is gone — the gutted shape the storage purge left, a toolchain
/// rustup still lists whose compiler cannot answer.
#[allow(dead_code)]
pub fn bktrh_toolchain_laid(tackroom: &Path, toolchain: &str, compiler: Option<&str>) -> PathBuf {
    let home = tackroom.join(ZBKTRH_RUSTUP_DIR);
    let laid = home.join("toolchains").join(toolchain);
    let bin = laid.join("bin");

    std::fs::create_dir_all(&bin).unwrap_or_else(|err| {
        panic!(
            "could not make {}: {}",
            bin.display(),
            err, //
        )
    });

    if let Some(body) = compiler {
        zbktu_armed(&bin.join("rustc"), body);
        zbktrh_driver_laid(&laid);
    }

    home
}

/// Lay a toolchain whose compiler stands and whose driver library does not, and
/// hand back the rustup home.
///
/// THE SHAPE THAT RAISES THE STATION'S CRASH DIALOG. A storage purge on macOS
/// removed the library the compiler loads at start and left the compiler, so
/// spawning it aborts at load — and the station answers that abort with a
/// dialog a person must dismiss. A hurdle poses this with a compiler that leaves
/// a mark when spawned, so a proof that refused it without spawning anything is
/// told apart from one that spawned it and read the failure.
#[allow(dead_code)]
pub fn bktrh_toolchain_gutted(tackroom: &Path, toolchain: &str, compiler: &str) -> PathBuf {
    let home = tackroom.join(ZBKTRH_RUSTUP_DIR);
    let bin = home.join("toolchains").join(toolchain).join("bin");

    std::fs::create_dir_all(&bin).unwrap_or_else(|err| {
        panic!(
            "could not make {}: {}",
            bin.display(),
            err, //
        )
    });
    zbktu_armed(&bin.join("rustc"), compiler);

    home
}

/// A compiler's program body that leaves `mark` when spawned and answers the
/// verbose version with `release` and the planted host.
#[allow(dead_code)]
pub fn bktrh_answering_marked(release: &str, mark: &Path) -> String {
    format!(
        "#!/bin/sh\n: > '{}'\nprintf 'release: %s\\nhost: %s\\n' '{}' '{}'\n",
        mark.display(),
        release,
        BKTRH_PLANTED_HOST, //
    )
}

/// The driver library a whole toolchain carries, laid as an ordinary file
/// beneath the toolchain directory.
fn zbktrh_driver_laid(laid: &Path) {
    let lib = laid.join(ZBKTRH_TOOLCHAIN_LIB);
    std::fs::create_dir_all(&lib).unwrap_or_else(|err| {
        panic!(
            "could not make {}: {}",
            lib.display(),
            err, //
        )
    });
    std::fs::write(lib.join(ZBKTRH_DRIVER_LIBRARY), "").unwrap_or_else(|err| {
        panic!(
            "could not lay the driver library under {}: {}",
            lib.display(),
            err, //
        )
    });
}

/// Which required toolchains the station is missing, if any.
///
/// The station is read through the tackroom's own homes, stated on the asking,
/// so this asks about the tackroom rather than about whatever the station user's
/// own rustup happens to hold.
pub fn bktrh_missing_toolchains() -> Vec<&'static str> {
    let tackroom = bktri_suite_tackroom();
    let out = Command::new("rustup")
        .arg("toolchain")
        .arg("list")
        .env("RUSTUP_HOME", tackroom.join(ZBKTRH_RUSTUP_DIR))
        .env("CARGO_HOME", tackroom.join(ZBKTRH_CARGO_DIR))
        .output()
        .unwrap_or_else(|err| {
            panic!(
                "could not ask rustup what the station holds: {}",
                err, //
            )
        });

    let held = String::from_utf8_lossy(&out.stdout).to_string();

    BKTU_REQUIRED_TOOLCHAINS
        .iter()
        .copied()
        .filter(|wanted| !held.contains(wanted))
        .collect()
}

impl bktu_Lure {
    /// A TACKROOM OF THE HURDLE'S OWN, standing beside the lure and holding
    /// nothing yet.
    ///
    /// BESIDE THE LURE AND NEVER IN IT, for the reason a hurdle's bin directory
    /// stands there: everything inside the lure is tracked ground the door law
    /// reads. A seat's station file names it relative to the lure's root, as
    /// `../` and the name, which is how a station file spells a tackroom.
    ///
    /// The planted toolchain is what a hurdle poses here, never the station's:
    /// the channel's proof reads a rustup home as a value, so a hurdle hands it
    /// this one and the station's real store is touched by nothing.
    #[allow(dead_code)]
    pub fn bktrh_tackroom(&self, name: &str) -> PathBuf {
        let tackroom = self.root.parent().unwrap_or(&self.root).join(format!(
            "{}{}",
            BKTRH_TACKROOM_STEM,
            name, //
        ));
        let _ = std::fs::remove_dir_all(&tackroom);
        std::fs::create_dir_all(tackroom.join(ZBKTRH_RUSTUP_DIR)).unwrap_or_else(|err| {
            panic!(
                "could not make {}: {}",
                tackroom.display(),
                err, //
            )
        });
        tackroom
    }

    /// This station's own PATH with a `rustup` OF THE HURDLE'S CHOOSING standing
    /// ahead of it, and the file it records each invocation in.
    ///
    /// THE PLANT IS A PROGRAM, on `bktri_shimmed`'s ground: what a station holds is
    /// what answers when it is spawned. This one writes the home it was handed and
    /// its arguments, one line per invocation, so a hurdle reads the order, the
    /// profile and the components a door asked for and the store it asked them
    /// of. An uninstall removes the channel's toolchain directories; an install
    /// lays one whose compiler is `compiler`, a program body the hurdle composes —
    /// so the door's own proof is read off a planted answer and nothing is
    /// fetched.
    ///
    /// A cargo stands beside it, as rustup's installer lays the two, since the
    /// kit's finder takes no rustup without one; it answers nothing and exits
    /// with a status no build gives.
    #[allow(dead_code)]
    pub fn bktrh_rustup_shimmed(
        &self,
        name: &str,
        compiler: &str,
    ) -> (std::ffi::OsString, PathBuf) {
        let ahead = self.zbktri_bin(name);
        let record = ahead.join(ZBKTRH_RUSTUP_RECORD);
        let planted = ahead.join(ZBKTRH_PLANTED_COMPILER);

        zbktu_armed(&planted, compiler);
        zbktu_armed(&ahead.join(ZBKTRH_CARGO), "#!/bin/sh\nexit 3\n");
        zbktu_armed(
            &ahead.join(ZBKTRH_RUSTUP),
            &format!(
                "#!/bin/sh\n\
                 printf '%s %s\\n' \"${{RUSTUP_HOME}}\" \"$*\" >> \"{record}\"\n\
                 test \"$1\" = toolchain || exit 3\n\
                 case \"$2\" in\n\
                 \x20 uninstall) rm -rf \"${{RUSTUP_HOME}}/toolchains/$3\"-* ;;\n\
                 \x20 install)\n\
                 \x20   mkdir -p \"${{RUSTUP_HOME}}/toolchains/$3-{host}/bin\" \"${{RUSTUP_HOME}}/toolchains/$3-{host}/{lib}\"\n\
                 \x20   : > \"${{RUSTUP_HOME}}/toolchains/$3-{host}/{lib}/{driver}\"\n\
                 \x20   cp -p \"{planted}\" \"${{RUSTUP_HOME}}/toolchains/$3-{host}/bin/rustc\" ;;\n\
                 \x20 *) exit 3 ;;\n\
                 esac\n",
                record = record.display(),
                planted = planted.display(),
                host = BKTRH_PLANTED_HOST,
                lib = ZBKTRH_TOOLCHAIN_LIB,
                driver = ZBKTRH_DRIVER_LIBRARY, //
            ),
        );

        let mut elements: Vec<PathBuf> = vec![ahead];

        if let Some(standing) = std::env::var_os("PATH") {
            elements.extend(std::env::split_paths(&standing));
        }

        (
            std::env::join_paths(elements).expect("a composed path element carries no separator"),
            record,
        )
    }
}

// eof
