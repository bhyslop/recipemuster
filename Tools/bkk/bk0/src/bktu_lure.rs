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

//! The composing surface for a lure.
//!
//! A lure is a seat composed for one hurdle: a git repository under the
//! dispatch's temp root, carrying a commit, a pin, and whatever else the hurdle
//! asks for. The kennel is driven over it exactly as over a real seat.
//!
//! A LURE IS COMPOSED, NEVER COMMITTED to the tree its hurdles run in. A lure is
//! a repository of its own — its own door law, its own geography, its own
//! moorings and weaned set — and a fixture standing in the host tree would be
//! host ground every one of those readings takes.
//!
//! THIS SURFACE IS THE ONLY HOME. A hurdle that reaches the temp root, composes a
//! repository, or spawns the kennel reaches it here or in a module beside this
//! one — never through a bare `std::env` or a `git` of its own. What stands here
//! is the core: it composes a lure, writes and commits into it, and cleans up.
//! What hurdles ask of a lure beyond that stands a family to a module, each
//! opening the lure's own type with the methods of its family: the drives
//! (`bktri_drive`), the substrate seat (`bktrb_substrate`), the kibble seats
//! (`bktrq_haynet`), the posed toolchains (`bktrh_toolchain`), the launchables
//! (`bktrx_exemplar`) and the wheel an index serves (`bktrw_wheel`).
//!
//! A PROGRAM IS WRITTEN BY A CHILD, NEVER BY THIS PROCESS. Hurdles run as
//! threads of one process, and every spawn of the surface forks it, so every
//! file a hurdle means to run is written or copied by Pastern's program writers
//! (`brp::brprs_scrivener`), whose module states the race and why a child closes
//! it. The kennel's muzzle bars the calls that arm or copy a file in-process,
//! and `bktu_write` refuses a file already armed.
//!
//! TWO SHAPES ARE COMPOSED. The bare lure is one. The other is a substrate seat
//! laid down inside it: the trampoline, moorings, station file, coordinator and
//! tabtarget a dispatch needs, so the substrate can be driven through its own
//! door rather than sourced bare. A hurdle asking for one gets it from the
//! surface for the same reason it gets a lure from it.

use super::bktri_drive::bktri_suite_said;
use brp::brprs_scrivener::brprs_program_write;
use std::path::{
    Path,
    PathBuf, //
};
use std::process::Command;

/// The dispatch's temp root, read from the suite's own dispatch file. ABSENT IS
/// A REFUSAL, never a fallback: a surface that cannot find it refuses the hurdle
/// naming it and reaches for no ambient temp directory, so the kennel's hurdles
/// are always launched through the substrate.
pub const BKTU_TEMP_ROOT_VAR: &str = "BURD_TEMP_DIR";

/// The toolchains the kennel's own hurdles require: the estate's pin and one
/// other.
///
/// THIS IS A HURDLE'S DEMAND, NEVER THE KENNEL'S. At runtime the kennel binds
/// whatever pin a collar's repository names and asks nothing of the station
/// beyond that pin. Its hurdles ask more, because proving that a bumped pin
/// changes the compiler needs a second toolchain present to bump to — a property
/// no single-toolchain station can demonstrate at all.
///
/// SPELLED ONCE, HERE, AND READ BY TWO BASH DOORS AS IT STANDS: the kennelman,
/// which refuses a station lacking one, and rebed, which lays every one of them.
/// Both anchor on this line and walk its quoted literals, so the declaration
/// stays on one line and each channel stays a literal.
pub const BKTU_REQUIRED_TOOLCHAINS: &[&str] = &[
    "1.90.0",
    "1.89.0", //
];

/// An exact patch no CPython release carries, so no store holds it: a pin moved
/// to it poses a station lacking the interpreter without touching the store,
/// which is the station's, shared and never cleared.
#[allow(dead_code)]
pub const BKTU_PIN_UNPLACED: &str = "3.12.99";

/// The kennel kit's brood, and the hello exemplar's project, where the kit
/// stands them in a tree — the paths a lure plants the kit's own files at.
#[allow(dead_code)]
pub const BKTU_KIT_BROOD: &str = "Tools/bkk/bkd_brood";
#[allow(dead_code)]
pub const BKTU_EXEMPLAR_PROJECT: &str = "Tools/bkk/bke0/bkep";

/// The seat's moorings directory — its config layer, holding the regime file,
/// the station file and the seat's coordinator.
///
/// `.buk` is a moorings name the estate already admits (the trampoline names
/// it beside `rbmm_moorings` as one of the shapes a consumer may keep), so a
/// composed seat spells an established name here rather than minting one.
///
/// EVERY LURE CARRIES ONE, not only a substrate seat: the kennel reads the
/// declarations a repository runs from its moorings' weaned set, so a lure
/// posing a declaration poses it there, committed.
pub(crate) const ZBKTU_MOORINGS: &str = ".buk";

/// The dirname a lure composed apart takes beneath its own parent.
const ZBKTU_APART_LURE: &str = "lure";

/// The dirname stem a linked worktree stood beside a lure takes, its name
/// following.
const ZBKTU_APART_WORKTREE: &str = "worktree";

/// The weaned set's name under the moorings — the kennel's own constant read
/// from the other side, asserted equal by a hurdle rather than merely intended
/// to agree.
pub(crate) const ZBKTU_WEANED: &str = "bkd_weaned";

/// A kit's brood name under its tools directory, read from the other side on
/// the same terms.
pub(crate) const ZBKTU_BROOD: &str = "bkd_brood";

/// A composed seat, removed when the hurdle drops it.
pub struct bktu_Lure {
    /// The hurdle's own name for this lure.
    ///
    /// KEPT SO THAT EVERY SEAT COMPOSED BESIDE THE LURE IS THIS HURDLE'S. The
    /// repository, the output pair, the temp root and the served registry are
    /// keyed on it: a registry keyed on a CONSTANT is one two hurdles composing a
    /// kibble share, and the harness runs them in parallel, so one removes and
    /// re-tars the archive the other is midway through converging — which
    /// presents as a tar that cannot open a file the seal has just read. Where a
    /// kibble lands is not keyed here at all: that is the haynet's root.
    pub(crate) name: String,
    pub(crate) root: PathBuf,
    pub(crate) output: PathBuf,
    pub(crate) temp: PathBuf,
    pub(crate) loosebox: PathBuf,
    /// The parent of its own this lure was composed under, removed with it, or
    /// `None` where it stands directly under the temp root.
    apart: Option<PathBuf>,
}

impl bktu_Lure {
    /// Compose a lure: a git repository under the temp root, carrying a pin and
    /// one commit.
    ///
    /// The name is the hurdle's, so a directory left behind by a panicking test
    /// says which hurdle made it.
    pub fn bktu_compose(name: &str) -> bktu_Lure {
        let declared = zbktu_declared_temp();

        let root = Path::new(&declared).join(format!(
            "bktu-lure-{}",
            name, //
        ));
        bktu_Lure::zbktu_compose_at(&declared, name, root, None)
    }

    /// Compose a lure under a parent directory of its own, keyed on the hurdle's
    /// name, rather than directly under the temp root beside every other lure of
    /// the run.
    ///
    /// THE SHAPE FOR A HURDLE POSING SOMETHING BESIDE THE REPOSITORY. A lure
    /// composed the plain way stands beside every other lure, so a directory one
    /// hurdle stood beside it would stand beside all of them, and every hurdle the
    /// runner drives in parallel would meet it. Here the parent is the hurdle's
    /// alone: what it stands there (`bktu_beside`) reaches this lure and the
    /// linked worktree `bktu_worktree_beside` stands next to it, and nothing else.
    ///
    /// THE PARENT GOES WHEN THIS LURE IS DROPPED, taking whatever the hurdle stood
    /// in it.
    #[allow(dead_code)]
    pub fn bktu_compose_apart(name: &str) -> bktu_Lure {
        let declared = zbktu_declared_temp();

        let apart = Path::new(&declared).join(format!(
            "bktu-apart-{}",
            name, //
        ));
        let _ = std::fs::remove_dir_all(&apart);
        let root = apart.join(ZBKTU_APART_LURE);
        bktu_Lure::zbktu_compose_at(&declared, name, root, Some(apart))
    }

    /// The directory this lure stands in — the parent of its own a lure composed
    /// apart stands under, where a hurdle poses what stands beside the repository.
    #[allow(dead_code)]
    pub fn bktu_beside(&self) -> &Path {
        self.root.parent().unwrap_or(&self.root)
    }

    /// Stand a linked worktree of this lure beside it, in the same parent
    /// directory, so whatever a hurdle stood beside the lure stands beside the
    /// worktree too.
    #[allow(dead_code)]
    pub fn bktu_worktree_beside(&self, name: &str) -> bktu_Lure {
        let root = self.bktu_beside().join(format!(
            "{}-{}",
            ZBKTU_APART_WORKTREE,
            name, //
        ));
        self.bktu_worktree_at(name, &root)
    }

    /// Compose a lure at `root`: the directory, its seat beneath the temp root, a
    /// pin and one commit; `apart` names the parent the lure removes when
    /// dropped, where it was composed under one of its own.
    fn zbktu_compose_at(
        declared: &str,
        name: &str,
        root: PathBuf,
        apart: Option<PathBuf>,
    ) -> bktu_Lure {
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap_or_else(|err| {
            panic!(
                "could not compose a lure at {}: {}",
                root.display(),
                err, //
            )
        });

        // A SEAT HAS AN OUTPUT DIRECTORY, so the lure composes one rather than
        // letting a drive inherit the session's. A door that banks a fact file
        // writes into the two directories a dispatch names, and a child that
        // inherited them would write its hurdle's measurements into the
        // directories of the run executing it — asserting around whatever else
        // stood there, and leaving its seedings behind. THE PAIR STANDS OUTSIDE
        // THE REPOSITORY, because everything inside it is tracked ground the
        // door law reads.
        //
        // THE PAIR STANDS BENEATH ONE LURE-LOCAL SEAT, and the extra level is
        // what makes this lure a faithful dispatch rather than an approximate
        // one. A dispatch hands a door a per-invocation directory beneath a
        // per-seat root that outlives it, and a door keeping its own memory
        // across invocations — the delouse's day among them — stands that memory
        // at the root. A lure handing the root itself would put every lure's
        // memory in the directory of the run executing them, where they would
        // read each other's and race.
        let (output, temp, loosebox) = zbktu_seat(&declared, name);

        let lure = bktu_Lure {
            name: name.to_string(),
            root,
            output,
            temp,
            loosebox,
            apart,
        };

        lure.bktu_write("rust-toolchain.toml", "[toolchain]\nchannel = \"1.90.0\"\n");

        lure.bktu_git(&["init", "--quiet"]);
        lure.bktu_git(&["config", "user.email", "kennel@example.invalid"]);
        lure.bktu_git(&["config", "user.name", "kennel hurdle"]);
        lure.bktu_commit("compose the lure");

        lure
    }

    /// Stand a LINKED WORKTREE of this lure and hand it back as a lure of its own
    /// — the shape a linked worktree takes, this lure being its main worktree and
    /// therefore its delivered root.
    ///
    /// A REAL WORKTREE AND NEVER A POSED ONE. The kennel derives its geography by
    /// asking git from inside the tree a door entered, so the only honest way to
    /// put a door in a linked worktree is to stand the tree git will answer about:
    /// a hurdle that composed some other stand-in would be proving the stand-in.
    ///
    /// IT STANDS OUTSIDE THIS LURE'S TREE, beside it under the temp root, the way
    /// a linked worktree commonly stands beside its main worktree: a worktree inside
    /// the main worktree would be untracked ground in the delivered root, and a
    /// hurdle wanting that misplacement stands it with `bktu_worktree_at`.
    ///
    /// DETACHED, because a branch per hurdle would be a name one hurdle could
    /// hold against another's, and nothing a hurdle proves turns on a branch.
    #[allow(dead_code)]
    pub fn bktu_worktree(&self, name: &str) -> bktu_Lure {
        let declared = zbktu_declared_temp();
        self.bktu_worktree_at(
            name,
            &Path::new(&declared).join(format!(
                "bktu-worktree-{}",
                name, //
            )),
        )
    }

    /// Stand a linked worktree of this lure at a path the hurdle names.
    ///
    /// THE MISPLACED SHAPE IS THIS METHOD'S REASON: a worktree added inside its
    /// own main worktree is a real thing git permits, and the one geography a
    /// converge must refuse to write through, so a hurdle proving that refusal
    /// needs to stand one exactly there.
    #[allow(dead_code)]
    pub fn bktu_worktree_at(&self, name: &str, root: &Path) -> bktu_Lure {
        let declared = zbktu_declared_temp();
        let _ = std::fs::remove_dir_all(root);
        let spelled = root.display().to_string();
        self.bktu_git(&["worktree", "prune"]);
        self.bktu_git(&["worktree", "add", "--quiet", "--detach", &spelled]);
        let (output, temp, loosebox) = zbktu_seat(
            &declared,
            &format!(
                "worktree-{}",
                name, //
            ),
        );

        bktu_Lure {
            name: name.to_string(),
            root: root.to_path_buf(),
            output,
            temp,
            loosebox,
            apart: None,
        }
    }

    /// Stand a linked worktree added from a BARE clone of this lure — the one
    /// geography git answers without naming a main worktree, which the kennel
    /// refuses rather than reading as self.
    ///
    /// THE BARE CLONE STANDS INSIDE THE WORKTREE'S OWN SEAT, so the seat's removal
    /// takes it and no second path needs remembering; it is spelled with the
    /// `.git` suffix a bare repository conventionally wears, which is exactly the
    /// spelling that must not be mistaken for a main worktree's own directory.
    #[allow(dead_code)]
    pub fn bktu_worktree_of_bare(&self, name: &str) -> bktu_Lure {
        let declared = zbktu_declared_temp();
        let root = Path::new(&declared).join(format!(
            "bktu-worktree-{}",
            name, //
        ));
        let _ = std::fs::remove_dir_all(&root);
        let (output, temp, loosebox) = zbktu_seat(
            &declared,
            &format!(
                "worktree-{}",
                name, //
            ),
        );
        let bare = loosebox.join("lure.git");

        zbktu_git_in(
            Path::new(&declared),
            &[
                "clone",
                "--quiet",
                "--bare",
                &self.root.display().to_string(),
                &bare.display().to_string(),
            ],
        );
        zbktu_git_in(
            &bare,
            &[
                "worktree",
                "add",
                "--quiet",
                "--detach",
                &root.display().to_string(),
            ],
        );

        bktu_Lure {
            name: name.to_string(),
            root,
            output,
            temp,
            loosebox,
            apart: None,
        }
    }

    /// Where the lure stands.
    pub fn bktu_root(&self) -> &Path {
        &self.root
    }

    /// This lure's moorings — the config directory every drive over it is
    /// handed.
    #[allow(dead_code)]
    pub fn bktu_moorings(&self) -> PathBuf {
        self.root.join(ZBKTU_MOORINGS)
    }

    /// This lure's weaned set — the declarations a drive over it runs, and the
    /// set an in-process reading is handed.
    #[allow(dead_code)]
    pub fn bktu_weaned(&self) -> PathBuf {
        self.bktu_moorings().join(ZBKTU_WEANED)
    }

    /// A lure-relative path inside the weaned set, for a hurdle posing a
    /// declaration of its own: `instance/family` in, the path to write out.
    #[allow(dead_code)]
    pub fn bktu_weaned_at(&self, held: &str) -> String {
        format!(
            "{}/{}/{}",
            ZBKTU_MOORINGS,
            ZBKTU_WEANED,
            held, //
        )
    }

    /// A lure-relative path inside one kit's brood, for a hurdle posing the
    /// declaration a weaned copy is proven against.
    #[allow(dead_code)]
    pub fn bktu_brood_at(&self, kit: &str, held: &str) -> String {
        format!(
            "Tools/{}/{}/{}",
            kit,
            ZBKTU_BROOD,
            held, //
        )
    }
    /// Where a drive over this lure banks a fact file: the seat's output
    /// directory, and the durable twin beside it.
    ///
    /// A HURDLE READS THE RECORD HERE, and it is the same pair every drive is
    /// handed, so a hurdle asserting over a file is looking exactly where the
    /// child was told to write it.
    #[allow(dead_code)]
    pub fn bktu_output(&self) -> &Path {
        &self.output
    }

    /// The durable twin of the output directory above.
    #[allow(dead_code)]
    pub fn bktu_temp(&self) -> &Path {
        &self.temp
    }

    /// The seat the lure's output pair, temp twin and loosebox stand beneath.
    pub(crate) fn zbktu_seat_dir(&self) -> PathBuf {
        self.temp.parent().unwrap_or(&self.temp).to_path_buf()
    }

    /// This lure's own loosebox — the seat-level directory a door keeps memory
    /// in across invocations, handed to every drive over this lure.
    ///
    /// IT IS A SIBLING OF THE PAIR ABOVE AND NOT THEIR PARENT. A door reads the
    /// loosebox from its own variable and climbs out of nothing, so a lure
    /// handing the seat itself would let a reading that still climbed pass.
    #[allow(dead_code)]
    pub fn bktu_loosebox(&self) -> &Path {
        &self.loosebox
    }
}

impl bktu_Lure {
    /// Plant every file beneath one directory of the tree this suite was built
    /// from at the same path in this lure — the kit's own bytes, never
    /// restated, on the kibble seats' own ground: a hurdle proving what the
    /// kennel reads of the kit's declarations reads the declarations the kit
    /// ships, and a bump of any of them reaches the hurdle unremembered.
    #[allow(dead_code)]
    pub fn bktu_kit_plant(&self, relative: &str) {
        let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let mut pending = vec![tree.join(relative)];

        while let Some(dir) = pending.pop() {
            let listing = std::fs::read_dir(&dir).unwrap_or_else(|err| {
                panic!(
                    "{} could not be listed: {}",
                    dir.display(),
                    err, //
                )
            });
            for entry in listing {
                let path = entry.expect("an entry reads").path();
                if path.is_dir() {
                    pending.push(path);
                    continue;
                }
                let at = path
                    .strip_prefix(&tree)
                    .expect("the file stands beneath the tree")
                    .display()
                    .to_string();
                let text = std::fs::read_to_string(&path).unwrap_or_else(|err| {
                    panic!(
                        "the kit's {} reads: {}",
                        at,
                        err, //
                    )
                });
                self.bktu_write(&at, &text);
            }
        }
    }

    /// Write a file into the lure, creating the directories above it.
    ///
    /// AN ORDINARY FILE ONLY. This process holds the file open while it writes,
    /// so a program written here could meet the race Pastern's program writers
    /// exist to close; a path already standing armed refuses rather than being
    /// rewritten in place, its mode surviving the write.
    pub fn bktu_write(&self, relative: &str, content: &str) {
        let path = self.root.join(relative);
        zbktu_unarmed(&path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap_or_else(|err| {
                panic!(
                    "could not make {}: {}",
                    parent.display(),
                    err, //
                )
            });
        }
        std::fs::write(&path, content).unwrap_or_else(|err| {
            panic!(
                "could not write {}: {}",
                path.display(),
                err, //
            )
        });
    }

    /// Write a program into the lure and arm it, the write taken by a child.
    pub(crate) fn zbktu_program(&self, relative: &str, body: &str) {
        zbktu_armed(&self.root.join(relative), body);
    }

    /// Stage everything standing and commit it.
    pub fn bktu_commit(&self, intent: &str) {
        self.bktu_git(&["add", "-A"]);
        self.bktu_git(&["commit", "--quiet", "--allow-empty", "-m", intent]);
    }

    /// Run git inside the lure, dying on a refusal — a hurdle whose ground could
    /// not be composed has proven nothing, and must not read as a pass.
    pub fn bktu_git(&self, args: &[&str]) {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(args)
            .output()
            .unwrap_or_else(|err| {
                panic!(
                    "could not run git {:?}: {}",
                    args,
                    err, //
                )
            });

        if !out.status.success() {
            panic!(
                "git {:?} refused in the lure at {}: {}",
                args,
                self.root.display(),
                String::from_utf8_lossy(&out.stderr).trim(), //
            );
        }
    }
}

/// The per-seat directories a lure is handed: the output pair and the loosebox,
/// beneath one lure-local seat under the dispatch's temp root.
///
/// ONE COMPOSITION FOR BOTH LURE SHAPES, a composed repository and a linked
/// worktree of one, so a linked worktree is handed exactly the directories a lure is and
/// the two cannot come to differ in what a drive over them inherits.
fn zbktu_seat(declared: &str, name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let seat = Path::new(declared).join(format!(
        "bktu-seat-{}",
        name, //
    ));
    let output = seat.join("out");
    let temp = seat.join("temp");
    // SPELLED, NOT CITED, and the position is why: this file is compiled a
    // second time as a module of the integration-test crate by `#[path]`,
    // where the kennel's breviary is another crate's and unreachable by
    // `crate::`, and the lure imports nothing of the kennel by design. A
    // literal standing outside the declaring crate is the printed-string
    // rule's third position, owed nothing until the twins are published.
    let loosebox = seat.join("loosebox");

    for dir in [&output, &temp, &loosebox] {
        let _ = std::fs::remove_dir_all(dir);
        std::fs::create_dir_all(dir).unwrap_or_else(|err| {
            panic!(
                "could not compose a lure's seat at {}: {}",
                dir.display(),
                err, //
            )
        });
    }

    (output, temp, loosebox)
}

/// The run's temp root as the suite's dispatch file names it, canonicalized —
/// the one reading every harness rooting its fixtures beneath the run's temp
/// directory takes, refusing where the dispatch names none.
///
/// CANONICALIZED because macOS's ambient temp directory is a symlink git
/// resolves, so a root left as spelled mismatches every path git hands back.
#[allow(dead_code)]
pub fn bktu_temp_root() -> PathBuf {
    let declared = PathBuf::from(zbktu_declared_temp());
    declared.canonicalize().unwrap_or(declared)
}

/// The dispatch's temp root, refusing where the suite's dispatch names none.
fn zbktu_declared_temp() -> String {
    bktri_suite_said(BKTU_TEMP_ROOT_VAR).unwrap_or_else(|| {
        panic!(
            "the suite's dispatch file names no {}. The kennel's hurdles stand under the \
             dispatch's temp root and reach for no ambient temp directory; drive the suite \
             through its own door",
            BKTU_TEMP_ROOT_VAR, //
        )
    })
}

/// Run git in a directory that is not a lure's own root, dying on a refusal.
fn zbktu_git_in(at: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(args)
        .output()
        .unwrap_or_else(|err| {
            panic!(
                "could not run git {:?}: {}",
                args,
                err, //
            )
        });

    if !out.status.success() {
        panic!(
            "git {:?} refused at {}: {}",
            args,
            at.display(),
            String::from_utf8_lossy(&out.stderr).trim(), //
        );
    }
}

/// Write a composed file OUTSIDE the lure's repository, creating the
/// directories above it.
///
/// Distinct from `bktu_write`, which writes INTO the lure: everything there is
/// tracked ground the door law reads, and the seats composed beside the lure —
/// its served registry, its tackroom — must never be.
pub(crate) fn zbktu_put(path: &Path, body: &str) {
    zbktu_unarmed(path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap_or_else(|err| {
            panic!(
                "could not make {}: {}",
                parent.display(),
                err, //
            )
        });
    }
    std::fs::write(path, body).unwrap_or_else(|err| {
        panic!(
            "could not compose {}: {}",
            path.display(),
            err, //
        )
    });
}

/// Write a hurdle's program at `path` and arm it, refusing the hurdle if the
/// writer fails.
pub(crate) fn zbktu_armed(path: &Path, body: &str) {
    brprs_program_write(path, body).unwrap_or_else(|err| {
        panic!(
            "{}",
            err, //
        )
    });
}

/// Refuse an in-process write over a file already standing armed.
///
/// The muzzle bars the calls that arm a file, but rewriting one that is already
/// armed keeps its mode and calls nothing barred; this closes that road at the
/// lure's own writers.
fn zbktu_unarmed(path: &Path) {
    use std::os::unix::fs::PermissionsExt;

    if let Ok(standing) = std::fs::metadata(path) {
        assert!(
            standing.permissions().mode() & 0o111 == 0,
            "{} stands armed, so it is a program and not an ordinary file: rewrite it with \
             brprs_program_write, which writes in a child",
            path.display(), //
        );
    }
}

impl Drop for bktu_Lure {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);

        // THE SEAT GOES WHOLE, which takes the output directory and the temp
        // directory with it and whatever a door left standing at the root
        // between them — a door's own memory being exactly such a thing.
        match self.temp.parent() {
            Some(seat) => {
                let _ = std::fs::remove_dir_all(seat);
            }
            None => {
                let _ = std::fs::remove_dir_all(&self.output);
                let _ = std::fs::remove_dir_all(&self.temp);
            }
        }

        // A LURE COMPOSED APART TAKES ITS PARENT, and whatever the hurdle stood
        // there beside it, so nothing posed beside one lure outlives its hurdle.
        if let Some(apart) = &self.apart {
            let _ = std::fs::remove_dir_all(apart);
        }
    }
}

// eof
