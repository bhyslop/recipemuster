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

//! The python family — the collar for a launchable uv builds an environment for,
//! and the reading of one.
//!
//! A PYTHON COLLAR POINTS AT A PROJECT AND RESTATES NOTHING UV OWNS. What
//! builds the environment is uv's question, answered by reference: the manifest
//! path joined from the repo root, and the two files that stand beside it. Dependencies, versions and
//! hashes live in `uv.lock` and are read by uv; the collar names none of them.
//!
//! THE VALIDATION IS OVER THE PROJECT FILES AND NEVER OVER A FORMAT OF OUR OWN.
//! The kennel's control of uv is the environment it hands it on every invocation
//! and the reading it takes of the three files a project carries; a project
//! declaring a knob the kennel already states would be two authorities over one
//! setting, and the second is the one no reader thinks to look at.
//!
//! WHAT THIS MODULE PROVES AND WHAT IT LEAVES TO UV is a line drawn once, at
//! the smallest honest reading. Exactness is the kennel's: a pin naming three
//! numeric components is a fact this module can settle from the bytes, and a
//! bare floor is a refusal it can raise. SATISFACTION is uv's, because deciding
//! whether a version answers an arbitrary PEP 440 specifier is a resolver's job
//! and a second implementation of one here would be a second answer free to
//! disagree with the converge's. What this module reads of a specifier is the
//! one unambiguous shape — a lower bound, alone — and every other shape defers
//! to uv's own refusal rather than being guessed at.
//!
//! THE FIELD ROSTER STANDS HERE AND NOT IN THE READER CRATE, on the kibble
//! family's own ground: `brp` reads regime files and stops, and what a family's
//! fields MEAN belongs to the family that declared them.
//!
//! THE WEANED READING IS THE COLLAR RESOLVER'S, PARAMETERIZED. Two readings of
//! one set are two things to keep in step, and a family read by rules of its own
//! would let one set hold two answers about what stands in it.

use crate::bkco_output::{
    bkco_call,
    BKCO_VERB_GANGLINE, //
};
use crate::bkcrd_dispatch::{
    bkcrd_drift,
    bkcrd_weaned_family, //
};
use crate::bkcre_resolve::{
    BKCRE_KIND_APP,
    BKCRE_KIND_SUITE, //
};
use crate::bkcrp_pyproject::zbkcrp_project;
use brp::brprc_catena::{
    brprc_Regime,
    brprc_read, //
};
use std::path::{
    Path,
    PathBuf, //
};

/// The python family's file. Its parent directory is the instance and that
/// directory's name is the collar name.
pub const BKCX_FAMILY: &str = "bkrp.env";

/// The fields every python collar declares, whatever its kind.
///
/// THE ROSTER IS THE TENANT-BLIND CORE AND THE LAUNCH COORDINATES, AND NOTHING
/// MORE. The rust family's `BKRR_FEATURES` and `BKRR_PROFILE` declare a BUILD
/// SHAPE, and a python launchable has no build to shape: what the environment is
/// made of is the lock, which uv owns whole. `BKRR_TAMED_CRATES` and its feral
/// sibling have their counterpart in the two list fields below, which part the
/// direct dependencies by how they ARRIVE rather than by what their build
/// reaches, the fact this family partitions being its own (`zbkcrl_partition`).
/// `BKRR_MUZZLE` and `BKRR_EXERGUE` name a linter
/// list and a generated source, neither of which stands in this tenant: the
/// python guide's linter election is deliberately deferred
/// (`guides/vok/PCG_PythonCodingGuide.md`), and nothing generates python source
/// here.
pub const BKCX_FIELDS_BOTH: &[&str] = &[
    "BKRP_COLLAR",
    "BKRP_KIND",
    "BKRP_MANIFEST",
    "BKRP_ROOTS",
    "BKRP_SPEND",
    "BKRP_BAKED_PACKAGES",
    "BKRP_CRUDE_PACKAGES", //
];

/// The one value the second list field admits: every direct dependency arrives
/// made.
///
/// THE RUST PAIR'S SHAPE WITH THE RUST PAIR'S REASON MOVED. A crate is compiled
/// wherever it is built, so the rust lists part a build that fetches from one
/// that does not; a python dependency mostly arrives as a wheel the lock
/// hashes, and is built only where no wheel answers, so these part arriving
/// made from being made here. The second list admits this one value, as the
/// feral list admits `bknre_tamed`, so that the question is asked at every
/// collar and a reopening changes what the reading does with a name rather
/// than the collar's shape (BKr_hpt).
pub const BKCX_BAKED: &str = "bknre_baked";

/// The fields an app declares and a suite does not.
///
/// ONE FIELD WHERE THE RUST FAMILY CARRIES TWO, and the parting is the store's
/// rather than a simplification. A rust app's residence is a directory the
/// collar must name because a binary stands in one of several — the build output
/// at a source seat, the emplaced home at a delivered one. A python app's entry
/// point stands in exactly one place, the venv the kennel itself sited under the
/// loosebox, so a residence field would ask a collar to declare a fact the
/// kennel already decided. What is left to declare is the name the entry point
/// answers to there, which is `[project.scripts]`' own key.
pub const BKCX_FIELDS_APP: &[&str] = &["BKRP_BYNAME"];

/// The fields a suite declares and an app does not.
pub const BKCX_FIELDS_SUITE: &[&str] = &[
    "BKRP_TARGET",
    "BKRP_RUNNER",
    "BKRP_TONGUE", //
];

/// The runner value for this family, in the substrate's enum sprue form under
/// this kit's own plane.
///
/// ONE VALUE VOICED BY TWO FIELDS, which is the sprue convention's own
/// family-sharing rather than an accident: `bknre_nextest` already stands as
/// both a runner and a tongue, and uniqueness lives in the value with its owning
/// variable rather than in the plane. pytest is the command spawned and pytest's
/// is the output shape recognized, so one spelling answers both honestly.
pub const BKCX_RUNNER_PYTEST: &str = "bknre_pytest";

/// The tongue value for this family. The same spelling as the runner, on the
/// reasoning stated above it.
pub const BKCX_TONGUE_PYTEST: &str = "bknre_pytest";

/// The enum-valued fields and the values each admits.
///
/// The kind and the spend values are the rust family's own constants read from
/// here rather than respelled: they are the collar genus's, not any tenant's,
/// and a second spelling would let one tenant's roster drift from the other's.
const ZBKCX_ENUMS: &[(&str, &[&str])] = &[
    (
        "BKRP_KIND",
        &[
            BKCRE_KIND_APP,
            BKCRE_KIND_SUITE, //
        ],
    ),
    (
        "BKRP_SPEND",
        &[
            "bknre_reader",
            "bknre_writer", //
        ],
    ),
    ("BKRP_RUNNER", &[BKCX_RUNNER_PYTEST]),
    ("BKRP_TONGUE", &[BKCX_TONGUE_PYTEST]), //
];

/// The three files a uv project carries, all of which stand or the project is
/// not one.
///
/// THE MANIFEST IS THE ONE THE COLLAR NAMES and the other two are its siblings,
/// which is why only one is a field. uv fixes their names and their placement,
/// so a collar naming all three would be restating uv's own layout — and would
/// admit a project whose three files stood in three directories, which uv would
/// then refuse at the converge for reasons the collar had made harder to read.
pub const BKCX_MANIFEST_FILE: &str = "pyproject.toml";

pub const BKCX_LOCK_FILE: &str = "uv.lock";

pub const BKCX_PIN_FILE: &str = ".python-version";

/// The kibble whose pin a declared `required-version` must admit. The kennel
/// spawns uv from its own residence and from nowhere else, so the version a
/// project may demand is the one that declaration carries.
pub const BKCX_UV: &str = "bki_uv";

/// A python collar as it stands, with the regime it declared.
#[derive(Debug, Clone)]
pub struct bkcx_Collar {
    /// The collar name, which is the instance directory's own name.
    pub name: String,
    /// The instance directory, repo-relative.
    pub instance: PathBuf,
    /// Everything the family file declared.
    pub regime: brprc_Regime,
}

impl bkcx_Collar {
    /// One field's value, or the empty string where the field is absent. The
    /// absence is a finding of its own, so a reader here is never guessing.
    pub fn bkcx_field(&self, key: &str) -> &str {
        self.regime.brprc_scalar(key).unwrap_or("")
    }

    /// Whether this collar declares an app.
    pub fn bkcx_app(&self) -> bool {
        self.bkcx_field("BKRP_KIND") == BKCRE_KIND_APP
    }

    /// The project directory this collar names, repo-relative — the manifest's
    /// own parent, which is where the other two files stand.
    pub fn bkcx_project(&self) -> PathBuf {
        Path::new(self.bkcx_field("BKRP_MANIFEST"))
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default()
    }
}

/// A python collar and every conformance finding against it.
///
/// AN ABSENT LOCK IS A FINDING LIKE ANY OTHER, AND IT STANDS LAST. Every door
/// refuses on `findings` whole, so a door that never learned of a first lock
/// refuses it exactly as it refuses anything else. The two doors whose acts are
/// the repair — the lock-authoring door, and the converge whose install step
/// must precede it on a cold store — read past it through
/// `bkcx_findings_but_lock` and through nothing else.
#[derive(Debug, Clone)]
pub struct bkcx_Resolved {
    pub collar: bkcx_Collar,
    pub findings: Vec<String>,
    /// Whether the project stands whole save its lock, in which case the lock's
    /// own finding is the last of `findings`.
    pub lockless: bool,
}

impl bkcx_Resolved {
    /// Every finding but the absent lock's: what bars a door whose own act
    /// writes the project's first lock, or must precede it.
    pub fn bkcx_findings_but_lock(&self) -> &[String] {
        let standing = self.findings.len() - usize::from(self.lockless);

        &self.findings[..standing]
    }
}

/// Every python collar instance the weaned set holds, repo-relative where the set stands
/// inside the repository, and sorted — the collar resolver's reading,
/// parameterized, and not a second one.
pub fn bkcx_walk(repository: &Path, weaned: &Path) -> Result<Vec<PathBuf>, String> {
    bkcrd_weaned_family(repository, weaned, BKCX_FAMILY)
}

/// Resolve a python collar by name, and gather every finding against it.
///
/// THE INSTANCE IS PROVEN AGAINST ITS BROOD BEFORE ANYTHING ELSE IS READ, on the
/// collar resolver's own ground: the findings of a copy that is not the kit's
/// declaration would be findings about a declaration nobody made.
pub fn bkcx_resolve(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    name: &str,
) -> Result<bkcx_Resolved, String> {
    let instances = bkcx_walk(repository, dispatch.bkcrd_weaned())?;

    let Some(instance) = instances
        .iter()
        .find(|instance| zbkcx_named(instance) == name)
        .cloned()
    else {
        return Err(format!(
            "no python collar named '{}' stands in the weaned set {} — it holds {} python collar(s): {}",
            name,
            dispatch.bkcrd_weaned().display(),
            instances.len(),
            zbkcx_listed(&instances), //
        ));
    };

    bkcrd_drift(repository, &repository.join(&instance), BKCX_FAMILY)?;

    let regime = brprc_read(&repository.join(&instance).join(BKCX_FAMILY))?;

    let collar = bkcx_Collar {
        name: name.to_string(),
        instance,
        regime,
    };

    let findings = bkcx_findings(repository, dispatch, &collar);
    let lockless = zbkcx_lockless(repository, &collar);

    Ok(bkcx_Resolved {
        collar,
        findings,
        lockless,
    })
}

/// Every conformance finding against one python collar, gathered whole.
///
/// EVERY FINDING IS REPORTED BEFORE ANYTHING REFUSES, which is the rust
/// resolver's discipline held over this family: a first-finding exit hands its
/// reader one repair at a time and a fresh drive between each.
pub fn bkcx_findings(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    collar: &bkcx_Collar,
) -> Vec<String> {
    let mut findings: Vec<String> = Vec::new();

    zbkcx_declared(collar, &mut findings);
    zbkcx_identity(collar, &mut findings);
    zbkcrp_project(repository, dispatch, collar, &mut findings);

    // THE ABSENT LOCK STANDS LAST, which is the order the doors reading past it
    // depend on (`bkcx_Resolved`).
    if zbkcx_lockless(repository, collar) {
        findings.push(format!(
            "the project at '{}' carries no {} — a project's first lock is written by the \
             lock-authoring door, and nothing converges or launches until one stands: {}",
            collar.bkcx_project().display(),
            BKCX_LOCK_FILE,
            bkco_call(
                dispatch.bkcrd_tabtargets(),
                BKCO_VERB_GANGLINE,
                Some(&collar.name)
            ), //
        ));
    }

    findings
}

/// Whether the project stands whole save its lock: the manifest the collar
/// names and the pin beside it stand, and the lock does not.
///
/// A COLLAR NAMING NO MANIFEST IS NEVER LOCKLESS, whatever stands beside it. Its
/// own declaration's finding bars it, and the lock-authoring door has no project
/// to author over.
fn zbkcx_lockless(repository: &Path, collar: &bkcx_Collar) -> bool {
    if !collar
        .bkcx_field("BKRP_MANIFEST")
        .ends_with(BKCX_MANIFEST_FILE)
    {
        return false;
    }

    let project = repository.join(collar.bkcx_project());

    project.join(BKCX_MANIFEST_FILE).is_file()
        && project.join(BKCX_PIN_FILE).is_file()
        && !project.join(BKCX_LOCK_FILE).is_file()
}

/// Which fields must stand, which must not, and which values each enum admits.
fn zbkcx_declared(collar: &bkcx_Collar, findings: &mut Vec<String>) {
    let kind = collar.bkcx_field("BKRP_KIND");

    let (owed, foreign, elsewhere): (&[&str], &[&str], &str) = match kind {
        BKCRE_KIND_APP => (BKCX_FIELDS_APP, BKCX_FIELDS_SUITE, "suite"),
        BKCRE_KIND_SUITE => (BKCX_FIELDS_SUITE, BKCX_FIELDS_APP, "app"),
        _ => (&[], &[], ""),
    };

    for field in BKCX_FIELDS_BOTH.iter().chain(owed.iter()) {
        if !collar.regime.brprc_holds(field) {
            findings.push(format!(
                "{} is not declared — every python collar of this kind declares it, and a door \
                 reading a meaning out of an absence cannot tell a declaration from an omission",
                field, //
            ));
        }
    }

    for field in foreign {
        if collar.regime.brprc_holds(field) {
            findings.push(format!(
                "{} is declared and belongs to the {} kind — this collar declares {} = {}",
                field,
                elsewhere,
                "BKRP_KIND",
                kind, //
            ));
        }
    }

    for (field, admitted) in ZBKCX_ENUMS {
        let Some(held) = collar.regime.brprc_scalar(field) else {
            continue;
        };
        if !admitted.contains(&held) {
            findings.push(format!(
                "{} carries '{}', which is no admitted value — it takes one of: {}",
                field,
                held,
                admitted.join(", "), //
            ));
        }
    }

    for field in ["BKRP_BYNAME", "BKRP_TARGET"] {
        if collar.regime.brprc_holds(field) && collar.bkcx_field(field).trim().is_empty() {
            findings.push(format!(
                "{} stands vacant — the launch coordinate is composed from it, so a vacant one \
                 names nothing for a door to run",
                field, //
            ));
        }
    }
}

/// The identity law: the instance directory's name and the declared name are one.
fn zbkcx_identity(collar: &bkcx_Collar, findings: &mut Vec<String>) {
    let declared = collar.bkcx_field("BKRP_COLLAR");

    if declared != collar.name {
        findings.push(format!(
            "BKRP_COLLAR declares '{}' and the instance directory is named '{}' — a collar's name \
             is its identity, and the two must be one",
            declared,
            collar.name, //
        ));
    }
}

/// Every python collar the weaned set holds, named, for a door whose refusal must
/// account for a family the caller may have meant.
///
/// A DOOR SERVING TWO COLLAR FAMILIES OWES BOTH ROSTERS. The rust family's
/// refusal names the rust family's collars and is correct about what it says;
/// what it cannot say is that the name might have been a python collar's, since
/// that family's reading is not its to take. So the door joins the two, and this is
/// the half that was not otherwise reachable.
///
/// A READING THAT REFUSES ANSWERS NOTHING RATHER THAN PROPAGATING. This reader
/// exists to enrich another refusal, and a refusal that failed to compose because
/// its enrichment failed would replace a useful sentence with an unrelated one.
pub fn bkcx_roster(repository: &Path, dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch) -> String {
    match bkcx_walk(repository, dispatch.bkcrd_weaned()) {
        Ok(instances) => zbkcx_listed(&instances),
        Err(_) => String::new(),
    }
}

/// An instance directory's own name, which is the collar name.
fn zbkcx_named(instance: &Path) -> String {
    instance
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Every instance the walk found, for a refusal that hands its reader the roster
/// rather than a search.
fn zbkcx_listed(instances: &[PathBuf]) -> String {
    if instances.is_empty() {
        return "none".to_string();
    }

    let mut named: Vec<String> = instances.iter().map(|held| zbkcx_named(held)).collect();
    named.sort();
    named.join(", ")
}

/// The absolute path to this collar's project, joined from the repository root.
///
/// IT IS WHAT THE LEASH IS TOLD TO STAND IN, and it is absolute because the
/// child's working directory cannot be a relative one — a caller that handed the
/// leash a repo-relative path would be composing a directory that resolves
/// against wherever the door happened to be standing.
pub fn bkcx_at(repository: &Path, collar: &bkcx_Collar) -> PathBuf {
    repository.join(collar.bkcx_project())
}

// eof
