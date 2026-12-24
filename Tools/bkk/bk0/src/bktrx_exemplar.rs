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

//! The launchables a lure lays down: a crate or a uv project with a conforming
//! collar over it, and the package index a project resolves against.
//!
//! Each is one honest exemplar, and a hurdle supplies the shape it needs and
//! never the conformance: where a project must be wrong, the wrongness is a bend
//! handed in, so no hurdle spells a collar of its own.

use super::bktu_lure::{
    bktu_Lure, //
    ZBKTU_MOORINGS,
    ZBKTU_WEANED,
};

/// What one hurdle bends about an otherwise conforming uv project.
///
/// THE DEFAULT IS THE CONFORMING PROJECT, so a hurdle states the ONE thing it
/// is about and the reader sees that one thing rather than a seven-field
/// literal with six fields the same as its neighbours'.
#[allow(dead_code)]
pub struct bktrx_Bent {
    /// What `.python-version` carries.
    pub pin: String,
    /// What the manifest's `requires-python` carries.
    pub requires: String,
    /// Whatever `[tool.uv]` text the project declares, appended whole.
    pub uv: String,
    /// Whether the lock file is withheld.
    pub lockless: bool,
    /// What the collar's baked list carries — the direct dependencies the
    /// bent manifest declares, as the lock spells them, whitespace-separated.
    pub baked: String,
}

impl Default for bktrx_Bent {
    fn default() -> Self {
        bktrx_Bent {
            pin: "3.12.7".to_string(),
            requires: ">=3.12".to_string(),
            uv: String::new(),
            lockless: false,
            baked: String::new(),
        }
    }
}

impl bktu_Lure {
    /// The collar names a `bktrx_collar_seat` lays down: one crate, reached under
    /// each of the two admitted runners.
    ///
    /// Named here rather than spelled at each hurdle so that a hurdle asserting
    /// against a collar and the surface composing it cannot come to disagree
    /// about what it is called.
    #[allow(dead_code)]
    pub const BKTRX_COLLAR_NEXTEST: &'static str = "suite-lure-nextest";

    #[allow(dead_code)]
    pub const BKTRX_COLLAR_CARGO: &'static str = "suite-lure-cargo";

    /// The one case the seat's crate carries, on the same rule as the collars
    /// above: a hurdle asserting that the console named a case — or that it did
    /// not — asks about THIS name, and spelling it at the hurdle would let the
    /// two drift until the assertion passed over a console that had gone quiet
    /// about something else entirely.
    #[allow(dead_code)]
    pub const BKTRX_CASE: &'static str = "lure_the_crate_carries_one_case";

    /// Lay a launchable down in this lure: one trivial crate, and a suite collar
    /// over it under each admitted runner.
    ///
    /// WHAT THIS COMPOSES IS A RESOLVABLE COLLAR, which is more than a file of
    /// declarations: every door validates through the resolver, and the resolver
    /// asks cargo about the manifest, elects the closure against the roots, and
    /// wants the declared muzzle directory to hold a lint list. A seat missing
    /// any of those refuses at the findings and a hurdle beyond it would be
    /// reading the wrong refusal.
    ///
    /// THE CRATE CARRIES NO DEPENDENCY AND ITS LOCK IS WRITTEN BY HAND. The
    /// leash passes `--locked` at every invocation, and the estate holds no road
    /// to regenerate a lock; for a crate with an empty closure the file is three
    /// lines and deterministic, which is why the seat can carry one at all.
    ///
    /// THE TWO COLLARS DIFFER IN THEIR RUNNER AND IN NOTHING ELSE, which is what
    /// makes the cargo one a control: a refusal met at the nextest collar and not
    /// at this one is about the runner rather than about the seat around it.
    #[allow(dead_code)]
    pub fn bktrx_collar_seat(&self) {
        self.bktu_write(
            "Tools/lure/Cargo.toml",
            "[package]\nname = \"lure\"\nversion = \"0.0.1\"\nedition = \"2021\"\n\n\
             [dependencies]\n",
        );
        // ONE REAL CASE, because a green course must now have RUN something: a
        // suite that counted no case is red at every door on the operator's
        // ruling, so a seat whose crate declared nothing could no longer serve as
        // any hurdle's "this runs green" control. The case asserts a tautology on
        // purpose — what it exists to establish is that a case EXISTS, not
        // anything about the lure.
        self.bktu_write(
            "Tools/lure/src/lib.rs",
            &format!(
                "// the lure's own crate\n\
                 #[test]\n\
                 fn {}() {{\n\
                 \x20   assert!(true, \"a green course must have run something\");\n\
                 }}\n",
                Self::BKTRX_CASE, //
            ),
        );
        self.bktu_write(
            "Tools/lure/Cargo.lock",
            "version = 4\n\n[[package]]\nname = \"lure\"\nversion = \"0.0.1\"\n",
        );

        // The linter's own file, which a declared muzzle directory must hold. It
        // is empty because what the muzzle would find in this crate is nothing;
        // what the resolver asks is that the file stand.
        self.bktu_write("clippy.toml", "");

        // BUILD OUTPUT IS IGNORED, as it is in every repository this kennel runs
        // over. The door law refuses an UNCOMMITTED repository, and a hurdle
        // that drives twice over one seat builds on the first drive and would
        // meet its own artifact as untracked work on the second — a refusal
        // about the hurdle's own leavings rather than about anything under test.
        // The estate's own trees ignore it; a lure that did not was the odd one.
        self.bktu_write(".gitignore", "target/\n");

        for (collar, runner, tongue) in [
            (Self::BKTRX_COLLAR_NEXTEST, "bknre_nextest", "bknre_nextest"),
            (Self::BKTRX_COLLAR_CARGO, "bknre_cargo", "bknre_harness"),
        ] {
            self.bktu_write(
                &format!(
                    "{}/{}/{}/bkrr.env",
                    ZBKTU_MOORINGS,
                    ZBKTU_WEANED,
                    collar, //
                ),
                &format!(
                    "BKRR_COLLAR=\"{}\"\n\
                     BKRR_KIND=\"bknre_suite\"\n\
                     BKRR_MANIFEST=\"Tools/lure/Cargo.toml\"\n\
                     BKRR_TARGET=\"bknre_manifest\"\n\
                     BKRR_FEATURES=\"\"\n\
                     BKRR_PROFILE=\"test\"\n\
                     BKRR_SPEND=\"bknre_reader\"\n\
                     BKRR_TAMED_CRATES=\"\"\n\
                     BKRR_FERAL_CRATES=\"bknre_tamed\"\n\
                     BKRR_MUZZLE=\".\"\nBKRR_EXERGUE=\"bknre_unstruck\"\n\
                     BKRR_RUNNER=\"{}\"\n\
                     BKRR_TONGUE=\"{}\"\n",
                    collar,
                    runner,
                    tongue, //
                ),
            );
        }

        self.bktu_commit("lay a launchable down");
    }

    /// Lay one crate down at the named directory with a conforming collar over
    /// it — `at` empty meaning the lure's own root.
    ///
    /// THE COLLAR IS COMPOSED HERE AND NOT IN A HURDLE, on this surface's own
    /// rule: a hurdle that spelled a collar would be a second statement of what
    /// the resolver demands, free to drift from the first the next time a field
    /// is added. What a hurdle supplies is the shape it needs — where the crate
    /// stands and what the collar is called — and never the conformance.
    #[allow(dead_code)]
    pub fn bktrx_crate(&self, at: &str, collar: &str) {
        let seat = |leaf: &str| {
            if at.is_empty() {
                leaf.to_string()
            } else {
                format!(
                    "{}/{}",
                    at,
                    leaf, //
                )
            }
        };

        self.bktu_write(
            &seat("Cargo.toml"),
            "[package]\nname = \"lure\"\nversion = \"0.0.1\"\nedition = \"2021\"\n\
             [lib]\nname = \"lure\"\npath = \"src/lib.rs\"\n",
        );
        self.bktu_write(
            &seat("Cargo.lock"),
            "# This file is automatically @generated by Cargo.\n\
             # It is not intended for manual editing.\n\
             version = 4\n\n\
             [[package]]\nname = \"lure\"\nversion = \"0.0.1\"\n",
        );
        self.bktu_write(&seat("src/lib.rs"), "pub fn seated() -> u32 {\n    7\n}\n");
        self.bktu_write("clippy.toml", "disallowed-methods = []\n");

        self.bktu_write(
            &format!(
                "{}/{}/{}/bkrr.env",
                ZBKTU_MOORINGS,
                ZBKTU_WEANED,
                collar, //
            ),
            &format!(
                "\
BKRR_COLLAR=\"{}\"
BKRR_KIND=\"bknre_suite\"
BKRR_MANIFEST=\"{}\"
BKRR_TARGET=\"bknre_manifest\"
BKRR_FEATURES=\"\"
BKRR_PROFILE=\"test\"
BKRR_SPEND=\"bknre_reader\"
BKRR_TAMED_CRATES=\"\"
BKRR_FERAL_CRATES=\"bknre_tamed\"
BKRR_MUZZLE=\".\"
BKRR_EXERGUE=\"bknre_unstruck\"
BKRR_RUNNER=\"bknre_cargo\"
BKRR_TONGUE=\"bknre_harness\"
",
                collar,
                seat("Cargo.toml"), //
            ),
        );
    }

    /// Lay a uv PROJECT down in this lure, with a python collar over it.
    ///
    /// WHAT IT WRITES IS A PROJECT AND NEVER AN ENVIRONMENT. The three files a
    /// uv project carries are text this surface can author; the venv they
    /// declare is uv's to build, and building one would put a network fetch
    /// inside a hermetic hurdle. So nothing here reaches the network, and what
    /// the hurdles over it prove is the READING — which is the whole of what
    /// this pace's validation does.
    ///
    /// THE COLLAR IS COMPOSED HERE AND NOT IN A HURDLE, on this surface's own
    /// rule: a hurdle that spelled a collar would be a second statement of what
    /// the resolver demands, free to drift from the first the next time a field
    /// is added. What a hurdle supplies is the shape it needs — where the
    /// project stands, what the collar is called, and which of the project's
    /// files it wants bent — and never the conformance.
    ///
    /// THE BENDS ARE PARAMETERS RATHER THAN A SECOND COMPOSER, because every
    /// refusal the settling sitting listed is one honest project with one thing
    /// wrong with it. A composer per refusal would be seven near-copies of this
    /// body, and the six that were not being edited would drift.
    #[allow(dead_code)]
    pub fn bktrx_project(&self, at: &str, collar: &str, bent: &bktrx_Bent) {
        let seat = |leaf: &str| {
            if at.is_empty() {
                leaf.to_string()
            } else {
                format!(
                    "{}/{}",
                    at,
                    leaf, //
                )
            }
        };

        let mut manifest = format!(
            "[project]\nname = \"lure\"\nversion = \"0.0.1\"\nrequires-python = \"{}\"\n",
            bent.requires, //
        );
        manifest.push_str(&bent.uv);

        self.bktu_write(&seat("pyproject.toml"), &manifest);

        // THE PLACEHOLDER LOCK CARRIES THE PROJECT'S OWN ENTRY, as every lock uv
        // writes does, because the partition reading is read against it: a lock
        // with no entry for the project is a finding, and the conforming project
        // this composer stands for carries none.
        if !bent.lockless {
            self.bktu_write(
                &seat("uv.lock"),
                "version = 1\nrevision = 3\nrequires-python = \">=3.12\"\n\n\
                 [[package]]\nname = \"lure\"\nversion = \"0.0.1\"\nsource = { virtual = \".\" }\n\n\
                 [package.metadata]\n",
            );
        }

        self.bktu_write(
            &seat(".python-version"),
            &format!(
                "{}\n",
                bent.pin, //
            ),
        );

        let roots = if at.is_empty() {
            "pyproject.toml".to_string()
        } else {
            format!(
                "{}/pyproject.toml",
                at, //
            )
        };

        self.bktu_write(
            &format!(
                "{}/{}/{}/bkrp.env",
                ZBKTU_MOORINGS,
                ZBKTU_WEANED,
                collar, //
            ),
            &format!(
                "\
BKRP_COLLAR=\"{}\"
BKRP_KIND=\"bknre_suite\"
BKRP_MANIFEST=\"{}\"
BKRP_ROOTS=\"{}\"
BKRP_SPEND=\"bknre_reader\"
BKRP_BAKED_PACKAGES=\"{}\"
BKRP_CRUDE_PACKAGES=\"bknre_baked\"
BKRP_TARGET=\"bknre_manifest\"
BKRP_RUNNER=\"bknre_pytest\"
BKRP_TONGUE=\"bknre_pytest\"
",
                collar,
                seat("pyproject.toml"),
                roots,
                bent.baked, //
            ),
        );
    }

    /// Lay a local simple index under this lure's seat, serving the files given
    /// for one package, and hand back the URL a manifest declares it by.
    ///
    /// UNDER THE SEAT AND NEVER IN THE TREE: the index is a hurdle's fixture, and
    /// a fixture inside the repository would be untracked ground the door law
    /// refuses. A SIMPLE INDEX AND NEVER A FLAT ONE, because over a flat index uv
    /// enforces no declared environment for a package carrying an sdist, so a
    /// hurdle served from one proves nothing about coverage. No hash fragment
    /// rides a link: uv locks and installs from an index without them, benched.
    #[allow(dead_code)]
    pub fn bktrx_simple_index(&self, package: &str, files: &[(String, Vec<u8>)]) -> String {
        let index = self.temp.join("index");
        let served = index.join("files");
        let listing = index.join("simple").join(package);

        for dir in [&served, &listing] {
            std::fs::create_dir_all(dir).unwrap_or_else(|err| {
                panic!(
                    "could not lay an index at {}: {}",
                    dir.display(),
                    err, //
                )
            });
        }

        let mut rows = String::new();
        for (name, bytes) in files {
            std::fs::write(served.join(name), bytes).unwrap_or_else(|err| {
                panic!(
                    "could not serve {} from the index: {}",
                    name,
                    err, //
                )
            });
            rows.push_str(&format!(
                "<a href=\"../../files/{0}\">{0}</a><br/>\n",
                name, //
            ));
        }

        std::fs::write(
            listing.join("index.html"),
            format!(
                "<!DOCTYPE html><html><body>\n{}</body></html>\n",
                rows, //
            ),
        )
        .unwrap_or_else(|err| {
            panic!(
                "could not write the index's listing for {}: {}",
                package,
                err, //
            )
        });

        format!(
            "file://{}",
            index.join("simple").display(), //
        )
    }
}

// eof
