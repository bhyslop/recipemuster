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

//! The resolver — the one road to a collar, and the validation every door gets
//! for free by taking it.
//!
//! NO DOOR VALIDATES AS ITS OWN ACT. A door asks for a collar by name and is
//! handed the collar with every conformance finding against it already
//! gathered; what the door decides is what to do about them, never whether to
//! look. That is what makes "never operate on an invalid collar" a property of
//! the shape rather than a rule each door has to remember, and it is why a door
//! reaching a `bkrr.env` around this module would be a defect however carefully
//! it read one.
//!
//! EVERY FINDING IS REPORTED BEFORE ANYTHING REFUSES. A first-finding exit hands
//! its reader one repair at a time and a fresh drive between each, which is the
//! shape the substrate's own validate door was built to avoid; this module
//! gathers and the door prints. What stops the gathering is a name the weaned
//! set does not hold, or a weaned copy that is not its kit's declaration,
//! because there is then no collar to gather findings against.
//!
//! What stands in the weaned set, and the dispatch that names it, is
//! `bkcrd_dispatch`'s to read; what cargo says of a collar's manifest, and the
//! measure taken from it, is `bkcrm_measure`'s.

use crate::bkcrd_dispatch::{
    bkcrd_Dispatch,
    bkcrd_drift,
    bkcrd_weaned_family,
    zbkcrd_within, //
};
use crate::bkcrm_measure::{
    bkcrm_Measure,
    bkcrm_Set,
    bkcrm_set_read,
    zbkcrm_cargo,
    zbkcrm_packages, //
    BKCRM_SET,
};
use brp::brprc_catena::{
    brprc_Regime,
    brprc_read, //
};
use std::path::{
    Path,
    PathBuf, //
};

/// The rust family's file. Its parent directory is the instance and that
/// directory's name is the collar name.
pub const BKCRE_FAMILY: &str = "bkrr.env";

/// The linter's own file, which a declared muzzle directory must hold. Foreign
/// schema, foreign name.
pub const BKCRE_MUZZLE_FILE: &str = "clippy.toml";

/// The fields every collar declares, whatever its kind.
pub const BKCRE_FIELDS_BOTH: &[&str] = &[
    "BKRR_COLLAR",
    "BKRR_KIND",
    "BKRR_MANIFEST",
    "BKRR_TARGET",
    "BKRR_FEATURES",
    "BKRR_PROFILE",
    "BKRR_SPEND",
    "BKRR_TAMED_CRATES",
    "BKRR_FERAL_CRATES",
    "BKRR_MUZZLE",
    "BKRR_EXERGUE", //
];

/// What `BKRR_EXERGUE` carries where the crate holds no generated source at
/// all — which is the ordinary case, and is DECLARED rather than left silent on
/// the roster's own rule.
pub const BKCRE_UNSTRUCK: &str = "bknre_unstruck";

/// What `BKRR_FERAL_CRATES` carries where nothing in the closure is feral —
/// which at MVP is every collar, the field admitting this value alone and
/// refusing every crate named beside it (BKr_4n2).
pub const BKCRE_TAMED: &str = "bknre_tamed";

/// The fields an app declares and a suite does not.
pub const BKCRE_FIELDS_APP: &[&str] = &[
    "BKRR_RESIDENCE",
    "BKRR_BYNAME", //
];

/// The fields a suite declares and an app does not.
pub const BKCRE_FIELDS_SUITE: &[&str] = &[
    "BKRR_RUNNER",
    "BKRR_TONGUE", //
];

/// The suite fields an app may declare as well: the tongue, whose presence makes
/// the app ATTENDED — a child whose stream the voice reads as a suite's is read,
/// where an app declaring none holds the terminal. Owed by a suite and admitted
/// on an app, so it is neither owed nor foreign there.
pub const BKCRE_FIELDS_APP_ADMITS: &[&str] = &[
    "BKRR_TONGUE", //
];

/// The tongues each kind admits. A suite speaks a runner's shape and an app the
/// kennel's own, so a tongue declared on the wrong kind names a reader that kind
/// never feeds, and is a finding naming what the kind admits.
const ZBKCRE_TONGUES_SUITE: &[&str] = &[
    crate::bkcro_tongue::BKCRO_TONGUE_HARNESS,
    crate::bkcro_tongue::BKCRO_TONGUE_NEXTEST, //
];
const ZBKCRE_TONGUES_APP: &[&str] = &[
    crate::bkcro_tongue::BKCRO_TONGUE_PASSFAIL, //
];

/// The kind values, in the substrate's enum sprue form under this kit's own
/// plane. No bare word is admitted anywhere in this roster: bare, a value is
/// invisible to its enum family, and a recognizable prefix makes one grep return
/// the whole cluster.
pub const BKCRE_KIND_APP: &str = "bknre_app";
pub const BKCRE_KIND_SUITE: &str = "bknre_suite";

/// The value `BKRR_TARGET` carries where the suite is a whole manifest's tests
/// rather than one named target. The token is what keeps the field from standing
/// vacant, so that a door can tell a declaration from an omission.
pub const BKCRE_TARGET_MANIFEST: &str = "bknre_manifest";

/// The enum-valued fields and the values each admits.
const ZBKCRE_ENUMS: &[(&str, &[&str])] = &[
    (
        "BKRR_KIND",
        &[
            BKCRE_KIND_APP,
            BKCRE_KIND_SUITE, //
        ],
    ),
    (
        "BKRR_SPEND",
        &[
            "bknre_reader",
            "bknre_writer", //
        ],
    ),
    (
        "BKRR_RUNNER",
        &[
            "bknre_cargo",
            "bknre_nextest", //
        ],
    ), //
];

/// A collar as it stands, with the regime it declared.
#[derive(Debug, Clone)]
pub struct bkcre_Collar {
    /// The collar name, which is the instance directory's own name.
    pub name: String,
    /// The instance directory, repo-relative.
    pub instance: PathBuf,
    /// Everything the family file declared.
    pub regime: brprc_Regime,
    /// What this collar's currency is measured over, read at resolution.
    pub measure: bkcrm_Measure,
}

impl bkcre_Collar {
    /// Whether this collar takes an elected set: an app that strikes an exergue.
    /// A suite, and an app striking none, measures over its closure instead.
    pub fn bkcre_takes_set(&self) -> bool {
        self.bkcre_app() && !self.bkcre_exergue().is_empty()
    }

    /// One field's value, or the empty string where the field is absent. The
    /// absence is a finding of its own, so a reader here is never guessing.
    pub fn bkcre_field(&self, key: &str) -> &str {
        self.regime.brprc_scalar(key).unwrap_or("")
    }

    /// Whether this collar declares an app.
    pub fn bkcre_app(&self) -> bool {
        self.bkcre_field("BKRR_KIND") == BKCRE_KIND_APP
    }

    /// Whether this collar declares an ATTENDED app: an app holding a tongue,
    /// which the launch door runs as a captured child and reads as it reads a
    /// suite. An app holding none holds the terminal. Asked here once, so no
    /// door reads the field to decide it.
    pub fn bkcre_attended(&self) -> bool {
        self.bkcre_app() && self.regime.brprc_holds("BKRR_TONGUE")
    }

    /// Every exergue this collar's compile requires and cargo does not produce,
    /// as repo-relative paths — empty where the collar declares that none
    /// stands.
    ///
    /// A LIST BECAUSE ONE COMPILE CAN OWE SEVERAL. A collar's crate is compiled
    /// with its local dependencies, and a dependency carrying an exergue of its
    /// own puts a second generated file in the way of the same invocation: a
    /// collar over a crate that carries an exergue AND depends on one owes both,
    /// struck by two different doors. A single-valued field would have made one
    /// invisible, and the invisible one is exactly the case that presented as an
    /// unrelated compiler error.
    ///
    /// The unstruck token answers empty and so does an absent field, which is
    /// not a second reading of silence: the field is on the owed roster, so an
    /// absent one is already a finding, and a door reached in spite of it
    /// behaves as it did before this field existed rather than inventing a
    /// meaning the collar never declared.
    pub fn bkcre_exergue(&self) -> Vec<&str> {
        match self.regime.brprc_catena("BKRR_EXERGUE") {
            None => Vec::new(),
            Some(declared) => declared
                .into_iter()
                .filter(|held| *held != BKCRE_UNSTRUCK)
                .collect(),
        }
    }

    /// The doors that strike this collar's exergues, as an operator would type
    /// them.
    ///
    /// A SET BESIDE A SET, NEVER A PAIRING. The two lists are not read
    /// positionally and the kennel never asks which door writes which file: what
    /// an operator does about any absence is run the doors, and a cold seat owes
    /// the whole chain in the order the tree already fixes. Pairing them would
    /// have bought nothing a refusal renders and would have made the collar's
    /// two lists silently order-dependent.
    pub fn bkcre_strike(&self) -> Vec<&str> {
        match self.regime.brprc_catena("BKRR_STRIKE") {
            None => Vec::new(),
            Some(declared) => declared
                .into_iter()
                .filter(|held| *held != BKCRE_UNSTRUCK)
                .collect(),
        }
    }
}

/// Whether this collar's exergue stands, and what to do about it where it does
/// not.
///
/// THE ONE PLACE EVERY COMPILE ROAD ASKS, and it is asked AHEAD OF CARGO on all
/// three. A crate whose exergue is absent does not fail to build in any way a
/// reader can act on: cargo reaches rustc, rustc meets a `mod` line naming a
/// file nobody wrote, and the operator is handed E0583 — a diagnostic about a
/// missing module, from a compiler that has no idea a bash door was supposed to
/// write it. Every other cold-seat refusal in this estate names the door to run,
/// and this is the reading that lets these three do the same.
///
/// THE KENNEL STRIKES NOTHING. This reads and refuses; the strike is the
/// declaring tree's own act, through the door the collar names, and doors report
/// and refuse rather than converging on their own.
///
/// STALENESS IS NOT ASKED HERE. An exergue that stands but records an older
/// position is caught by the fence in the tenant's own crate, which already
/// refuses on it correctly; a second implementation here would be a second thing
/// to keep in step, and would have to parse a generated file whose shape is the
/// striking door's rather than this kit's. What the kennel owes that case is
/// legibility, and heel pays it by naming the striking door on its verdict.
pub fn bkcre_exergue_stands(repository: &Path, collar: &bkcre_Collar) -> Result<(), String> {
    let absent: Vec<&str> = collar
        .bkcre_exergue()
        .into_iter()
        .filter(|declared| !repository.join(declared).is_file())
        .collect();

    if absent.is_empty() {
        return Ok(());
    }

    // EVERY ABSENT ONE IS NAMED, not the first. A cold seat holds none of them,
    // and a refusal that named one file at a time would make the operator drive
    // the door once per exergue to discover a chain the collar could have stated
    // whole.
    Err(format!(
        "the collar '{}' declares {} exergue(s) that do not stand: {} — these are generated and \
         never committed, so a seat that has not run the doors that write them holds none. Run {} \
         and drive this door again. Refused ahead of cargo deliberately: the compiler's own answer \
         to an absent module names the file and not the door that writes it",
        collar.name,
        absent.len(),
        absent.join(", "),
        collar.bkcre_strike().join(" "), //
    ))
}

/// A collar and every conformance finding against it.
#[derive(Debug, Clone)]
pub struct bkcre_Resolved {
    pub collar: bkcre_Collar,
    pub findings: Vec<String>,
}

/// Every rust instance the weaned set holds, repo-relative where the set stands
/// inside the repository, and sorted.
///
/// Sorted so that two drives over one tree report in one order — a listing
/// whose answer depended on the filesystem's own ordering would make a refusal
/// name its instances differently on different stations.
pub fn bkcre_walk(repository: &Path, weaned: &Path) -> Result<Vec<PathBuf>, String> {
    bkcrd_weaned_family(repository, weaned, BKCRE_FAMILY)
}

/// Resolve a collar by name, and gather every finding against it.
///
/// THE INSTANCE IS PROVEN AGAINST ITS BROOD BEFORE ANYTHING ELSE IS READ, so a
/// drifted copy refuses rather than being validated: the findings of a copy that
/// is not the kit's declaration would be findings about a declaration nobody
/// made.
pub fn bkcre_resolve(
    repository: &Path,
    dispatch: &bkcrd_Dispatch,
    name: &str,
) -> Result<bkcre_Resolved, String> {
    let instances = bkcre_walk(repository, dispatch.bkcrd_weaned())?;

    let Some(instance) = instances
        .iter()
        .find(|instance| zbkcre_named(instance) == name)
        .cloned()
    else {
        return Err(format!(
            "no collar named '{}' stands in the weaned set {} — it holds {} collar(s): {}",
            name,
            zbkcrd_within(repository, dispatch.bkcrd_weaned()).display(),
            instances.len(),
            zbkcre_listed(&instances), //
        ));
    };

    bkcrd_drift(repository, &repository.join(&instance), BKCRE_FAMILY)?;

    let regime = brprc_read(&repository.join(&instance).join(BKCRE_FAMILY))?;
    let set = bkcrm_set_read(&repository.join(&instance).join(BKCRM_SET))?;

    // THE MEASURE IS READ HERE, ONCE, and carried on the collar, because every
    // door that walks a position or compares two trees needs it and only this
    // reading holds the dispatch the closure is asked through. A closure that
    // cannot be read leaves the measure empty and says why as a finding, so a
    // door refuses on the reason rather than on an empty walk.
    let mut unmeasured: Option<String> = None;
    let measure = match &set {
        Some(set) => bkcrm_Measure::Elected(set.files.clone()),
        None => bkcrm_Measure::Packages(zbkcrm_packages(
            repository,
            dispatch,
            &regime,
            &mut unmeasured,
        )),
    };

    let collar = bkcre_Collar {
        name: name.to_string(),
        instance,
        regime,
        measure,
    };

    let mut findings = zbkcre_findings(repository, dispatch, &collar);
    findings.extend(unmeasured);
    zbkcre_set(&collar, set.as_ref(), &mut findings);

    Ok(bkcre_Resolved { collar, findings })
}

/// An elected set stands beside exactly the collars that take one, and names
/// at least one file where it stands.
///
/// A SET BESIDE A COLLAR THAT TAKES NONE IS A FINDING AND NEVER A MEASURE IT IS
/// HELD TO: only an app striking an exergue has a build door that derives one, so
/// a set beside any other collar is a file no build will ever bring current.
fn zbkcre_set(collar: &bkcre_Collar, set: Option<&bkcrm_Set>, findings: &mut Vec<String>) {
    let Some(set) = set else {
        return;
    };

    if !collar.bkcre_takes_set() {
        findings.push(format!(
            "an elected set {} stands beside a collar that takes none — only an app collar \
             striking an exergue holds one, and every other collar measures over its closure's \
             package directories",
            BKCRM_SET, //
        ));
    }

    if set.files.is_empty() {
        findings.push(format!(
            "the elected set {} names no file — a position measured over nothing would call \
             every binary current",
            BKCRM_SET, //
        ));
    }
}

/// Every conformance finding against one collar, gathered whole.
fn zbkcre_findings(
    repository: &Path,
    dispatch: &bkcrd_Dispatch,
    collar: &bkcre_Collar,
) -> Vec<String> {
    let mut findings: Vec<String> = Vec::new();

    zbkcre_declared(collar, &mut findings);
    zbkcre_identity(collar, &mut findings);
    zbkcre_muzzle(repository, collar, &mut findings);
    zbkcrm_cargo(repository, dispatch, collar, &mut findings);

    findings
}

/// Which fields must stand, which must not, and which values each enum admits.
///
/// The kind decides the roster, which is why the kind is a declared field rather
/// than something inferred from what else the file happens to carry: a validator
/// that guessed the kind from the fields present could never report a MISSING
/// one.
fn zbkcre_declared(collar: &bkcre_Collar, findings: &mut Vec<String>) {
    let kind = collar.bkcre_field("BKRR_KIND");

    let (owed, foreign): (&[&str], &[&str]) = match kind {
        BKCRE_KIND_APP => (BKCRE_FIELDS_APP, BKCRE_FIELDS_SUITE),
        BKCRE_KIND_SUITE => (BKCRE_FIELDS_SUITE, BKCRE_FIELDS_APP),
        _ => (&[], &[]),
    };

    for field in BKCRE_FIELDS_BOTH.iter().chain(owed.iter()) {
        if !collar.regime.brprc_holds(field) {
            findings.push(format!(
                "{} is not declared — every collar declares it, and a door reading a meaning out \
                 of an absence cannot tell a declaration from an omission",
                field, //
            ));
        }
    }

    for field in foreign {
        if kind == BKCRE_KIND_APP && BKCRE_FIELDS_APP_ADMITS.contains(field) {
            continue;
        }
        if collar.regime.brprc_holds(field) {
            findings.push(format!(
                "{} is declared and belongs to the other kind — this collar declares {} = {}",
                field,
                "BKRR_KIND",
                kind, //
            ));
        }
    }

    for (field, admitted) in ZBKCRE_ENUMS {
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

    zbkcre_tongue(collar, kind, findings);

    zbkcre_exergue(collar, findings);

    if collar.regime.brprc_holds("BKRR_MUZZLE") && collar.bkcre_field("BKRR_MUZZLE").is_empty() {
        findings.push(
            "BKRR_MUZZLE stands vacant — it is required and never vacant, the consuming tree's \
             own root being the ordinary value"
                .to_string(),
        );
    }
}

/// The tongue a collar declares is one its kind admits.
///
/// THE ROSTER IS THE KIND'S, NEVER ONE FOR EVERY COLLAR. A suite speaks the shape
/// of the runner it declares beside the tongue, and an app speaks the kennel's
/// own, so a runner's tongue on an app and the kennel's tongue on a suite each
/// name a reader that kind never feeds. A collar of no admitted kind is already a
/// finding, and its tongue is not judged against a roster it has none of.
fn zbkcre_tongue(collar: &bkcre_Collar, kind: &str, findings: &mut Vec<String>) {
    let Some(held) = collar.regime.brprc_scalar("BKRR_TONGUE") else {
        return;
    };

    let (admitted, owner): (&[&str], &str) = match kind {
        BKCRE_KIND_APP => (ZBKCRE_TONGUES_APP, "an app"),
        BKCRE_KIND_SUITE => (ZBKCRE_TONGUES_SUITE, "a suite"),
        _ => return,
    };

    if !admitted.contains(&held) {
        findings.push(format!(
            "BKRR_TONGUE carries '{}', which is no tongue {} admits — {} takes one of: {}",
            held,
            owner,
            owner,
            admitted.join(", "), //
        ));
    }
}

/// The exergue and the door that strikes it move together, or neither stands.
///
/// A DECLARATION THAT NAMES A FILE AND NOT A DOOR IS THE WORSE HALF TO BE
/// MISSING, which is why this is validated rather than left to the refusal to
/// discover: the whole point of the field is that a refusal can name the door to
/// run, and one composed from a vacant field would name nothing and read as a
/// defect in the kennel. The other direction is checked too, and is the ordinary
/// authoring slip — a strike left standing under a collar whose generated file
/// has since moved into the tree.
fn zbkcre_exergue(collar: &bkcre_Collar, findings: &mut Vec<String>) {
    if !collar.regime.brprc_holds("BKRR_EXERGUE") {
        return;
    }

    let exergues = collar.bkcre_exergue();
    let strikes = collar.bkcre_strike();

    if exergues.is_empty() && !strikes.is_empty() {
        findings.push(format!(
            "BKRR_STRIKE names {} and BKRR_EXERGUE declares {} — doors that strike nothing are \
             not owed, and the two fields are declared together or not at all",
            strikes.join(" "),
            BKCRE_UNSTRUCK, //
        ));
    }

    if !exergues.is_empty() && strikes.is_empty() {
        findings.push(format!(
            "BKRR_EXERGUE names {} and BKRR_STRIKE stands vacant — a refusal over an absent \
             exergue exists to name the doors that write it, and one composed from a vacant field \
             would name nothing",
            exergues.join(" "), //
        ));
    }
}

/// The identity law: the instance directory's name and the declared name are one.
fn zbkcre_identity(collar: &bkcre_Collar, findings: &mut Vec<String>) {
    let declared = collar.bkcre_field("BKRR_COLLAR");

    if declared != collar.name {
        findings.push(format!(
            "BKRR_COLLAR declares '{}' and the instance directory is named '{}' — a collar's name \
             is its identity, and the two must be one",
            declared,
            collar.name, //
        ));
    }
}

/// The muzzle directory stands, and holds the linter's file.
fn zbkcre_muzzle(repository: &Path, collar: &bkcre_Collar, findings: &mut Vec<String>) {
    let declared = collar.bkcre_field("BKRR_MUZZLE");

    if declared.is_empty() {
        return;
    }

    let directory = repository.join(declared);

    if !directory.is_dir() {
        findings.push(format!(
            "BKRR_MUZZLE names '{}', where no directory stands",
            declared, //
        ));
        return;
    }

    if !directory.join(BKCRE_MUZZLE_FILE).is_file() {
        findings.push(format!(
            "BKRR_MUZZLE names '{}', which holds no {} — a muzzle directory holding no lint list \
             is a muzzle nothing wears",
            declared,
            BKCRE_MUZZLE_FILE, //
        ));
    }
}

/// An instance directory's own name, which is the collar name.
pub(crate) fn zbkcre_named(instance: &Path) -> String {
    instance
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The collar names a walk found, for a refusal that would otherwise leave its
/// reader guessing what IS there.
fn zbkcre_listed(instances: &[PathBuf]) -> String {
    let mut named: Vec<String> = instances.iter().map(|held| zbkcre_named(held)).collect();
    named.sort();
    named.join(", ")
}

// eof
