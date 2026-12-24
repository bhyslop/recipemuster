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

//! What a collar's currency is measured over, and the readings of cargo's own
//! account that answer it: the elected set where one stands beside the collar,
//! the closure's local package directories where none does, and the crates that
//! closure compiles, held to the collar's lists.
//!
//! EVERY READING HERE IS OF CARGO'S ANSWER OR OF A SET A BUILD WROTE from the
//! record cargo left, never of a declaration restating either: a second
//! statement of what the closure already says would be free to drift from it.

use crate::bkcj_json::{
    bkcj_Value,
    bkcj_read, //
};
use crate::bkcl_leash;
use crate::bkcrd_dispatch::{
    bkcrd_Dispatch,
    zbkcrd_broods, //
};
use crate::bkcre_resolve::{
    bkcre_Collar, //
    BKCRE_KIND_APP,
    BKCRE_TAMED,
};
use brp::brprc_catena::{
    brprc_Regime,
    brprc_admit, //
};
use std::path::{
    Path,
    PathBuf, //
};

/// The elected set's file, standing beside the family file of an app collar that
/// strikes an exergue and of no other collar: what that collar's artifact is made
/// from, derived from the record cargo writes beside the artifact and never
/// declared. It is no family file, so an instance holding one still holds one
/// family.
pub const BKCRM_SET: &str = "bkrs.env";

/// The schema version this module's reading is written against, asked for by
/// number rather than accepted as whatever the installed cargo defaults to.
const ZBKCRM_FORMAT_VERSION: f64 = 1.0;

/// Cargo's own machine-readable account of a manifest, and the flags this module
/// asks for it under. Stated once so a second caller cannot ask a
/// differently-shaped question.
const ZBKCRM_METADATA: &str = "metadata";

const ZBKCRM_NO_DEPS: &str = "--no-deps";

const ZBKCRM_FORMAT_FLAG: &str = "--format-version";

const ZBKCRM_FORMAT: &str = "1";

const ZBKCRM_OFFLINE: &str = "--offline";

/// Cargo's own name for a manifest, which is how a path dependency's directory
/// becomes the manifest to ask about next.
const ZBKCRM_MANIFEST_FILE: &str = "Cargo.toml";

/// Cargo's own word for a dependency compiled only into a crate's TESTS.
///
/// WHICH DEPENDENCIES COUNT IS DECIDED BY THE KIND, and the first roster is the
/// evidence rather than a reading of the sheaf: an app collar and a suite collar
/// can declare one manifest between them while only the suite's compile reaches
/// a crate that manifest declares dev — because cargo compiles a dev-dependency
/// into a test target and never into a binary. A validator blind to that would
/// demand of an app a declaration that would be false about it.
///
/// The reach is the ROOT'S OWN, one level and no further: cargo builds a
/// dependency's dev-dependencies for nothing, so following a dev edge past the
/// crate under test would elect source no artifact is made from.
const ZBKCRM_KIND_DEV: &str = "dev";

/// What a collar's currency is measured over: the paths a position is walked
/// over and two trees are compared over.
///
/// TWO ARMS, AND THE COLLAR CHOOSES NEITHER. Where an elected set stands beside
/// the collar its files are the measure, read off the set; where none stands the
/// measure is the closure's local package directories, read off cargo metadata.
/// No field of the collar names either, because a declaration restating what the
/// record or the closure already says is a second statement free to drift.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum bkcrm_Measure {
    /// The elected set's files.
    Elected(Vec<String>),
    /// The closure's local package directories, the measure of a collar holding
    /// no set — wider than what is compiled, which is the safe direction.
    Packages(Vec<String>),
}

impl bkcrm_Measure {
    /// The measured paths whitespace-joined, the form the position walk and the
    /// tree comparison split. No path in either arm carries whitespace: a catena
    /// cannot hold one, and the closure's directories are this estate's own.
    pub fn bkcrm_pathspecs(&self) -> String {
        match self {
            bkcrm_Measure::Elected(paths) | bkcrm_Measure::Packages(paths) => paths.join(" "),
        }
    }

    /// Whether the measure is an elected set's.
    pub fn bkcrm_elected(&self) -> bool {
        matches!(self, bkcrm_Measure::Elected(_))
    }
}

/// An elected set as it stands on disk, or as a derivation composed it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct bkcrm_Set {
    /// The files the artifact is made from, repo-relative and sorted.
    pub files: Vec<String>,
    /// The closure's local package directories, repo-relative and sorted.
    ///
    /// THEY RIDE FOR ONE QUESTION A FILE LIST CANNOT ANSWER: a file added
    /// beneath one of them since the record was taken, which no build has yet
    /// proven read. The landing refuses such a file only where a source the set
    /// lists compiles it in, the one case in which a build would have listed it.
    pub packages: Vec<String>,
}

/// The set file's opening lines. The set is generated and committed, so a
/// reader who meets it learns here that it is edited by a build and never by
/// hand.
const ZBKCRM_SET_HEADER: &str = "\
# The elected set of the collar beside it: every file its artifact is made
# from and the local package directories that artifact's closure stands in.
#
# Generated by the kennel's scent door from the dep-info cargo writes beside the
# artifact, filtered by rule, with the manifests, the lockfile, the toolchain
# pin, the collar's own file and this file beside it. Commit it as you commit a
# lockfile and never edit it by hand: a build at a linked worktree that finds
# the dep-info naming a file this set does not rewrites it and refuses, and the
# remedy is to commit what it wrote and build again.
";

/// Read the elected set standing at a path, `None` where no set stands there.
///
/// A SET THAT STANDS AND DOES NOT READ REFUSES rather than reading as absent: a
/// malformed set read as no set would hand its collar the package measure
/// silently, and a collar whose election quietly widened is a collar whose
/// currency nobody asked about.
pub fn bkcrm_set_read(at: &Path) -> Result<Option<bkcrm_Set>, String> {
    if !at.is_file() {
        return Ok(None);
    }

    let source = std::fs::read_to_string(at).map_err(|err| {
        format!(
            "could not read the elected set at {}: {}",
            at.display(),
            err, //
        )
    })?;

    bkcrm_set_admit(&source, &at.display().to_string()).map(Some)
}

/// Read an elected set's text already in hand, `whence` naming where it came
/// from for the refusals.
///
/// Split from the disk reading so a consumer holding bytes — a set read out of a
/// commit's tree rather than a working tree, and a hurdle composing one — reaches
/// the same parse and the same catena names rather than a second copy of either.
pub fn bkcrm_set_admit(source: &str, whence: &str) -> Result<bkcrm_Set, String> {
    let regime = brprc_admit(source, whence)?;

    let catena = |key: &str| -> Result<Vec<String>, String> {
        regime
            .brprc_catena(key)
            .map(|held| held.into_iter().map(str::to_string).collect())
            .ok_or_else(|| {
                format!(
                    "the elected set at {} declares no {} — the set states both its catenas, \
                     and a build at a linked worktree writes it whole",
                    whence,
                    key, //
                )
            })
    };

    Ok(bkcrm_Set {
        files: catena("BKRS_FILES")?,
        packages: catena("BKRS_PACKAGES")?,
    })
}

/// The set's text, as the derivation writes it: the header, then each catena one
/// element per line, so a change to the set reads as lines added and removed.
pub fn bkcrm_set_render(set: &bkcrm_Set) -> String {
    let catena = |key: &str, held: &[String]| -> String {
        let mut said = format!("{}=\"", key);
        for (index, element) in held.iter().enumerate() {
            if index > 0 {
                said.push_str(" \\\n  ");
            }
            said.push_str(element);
        }
        said.push_str("\"\n");
        said
    };

    format!(
        "{}\n{}\n{}",
        ZBKCRM_SET_HEADER,
        catena("BKRS_FILES", &set.files),
        catena("BKRS_PACKAGES", &set.packages), //
    )
}

/// Every place a collar's elected set stands: its weaned copy first, then the
/// brood it was copied from where one carries the collar's name.
///
/// THE TWO ARE WRITTEN TOGETHER OR NOT AT ALL, which is what keeps the resolver's
/// drift proof from refusing the very build that derived the set: a copy that a
/// derivation wrote without its brood would read at the next door as a weaned
/// file that is not the kit's declaration.
pub fn bkcrm_set_homes(repository: &Path, collar: &bkcre_Collar) -> Result<Vec<PathBuf>, String> {
    let mut homes = vec![repository.join(&collar.instance).join(BKCRM_SET)];

    let broods = zbkcrd_broods(repository, &collar.name)?;
    if let Some(brood) = broods.first() {
        homes.push(brood.join(BKCRM_SET));
    }

    Ok(homes)
}

/// The closure's local package directories, the measure of a collar holding no
/// set, read through cargo metadata as the closure always is.
///
/// A MANIFEST THAT IS NOT THERE IS ALREADY A FINDING, so it measures nothing and
/// says nothing more; a closure that will not read is said once, as the reason
/// the measure stands empty.
pub(crate) fn zbkcrm_packages(
    repository: &Path,
    dispatch: &bkcrd_Dispatch,
    regime: &brprc_Regime,
    unmeasured: &mut Option<String>,
) -> Vec<String> {
    let declared = regime.brprc_scalar("BKRR_MANIFEST").unwrap_or("");
    let manifest = repository.join(declared);

    if declared.is_empty() || !manifest.is_file() {
        return Vec::new();
    }

    let tested = regime.brprc_scalar("BKRR_KIND") != Some(BKCRE_KIND_APP);

    match bkcrm_closure(repository, dispatch, &manifest, tested) {
        Ok(packages) => packages.into_iter().map(bkcrm_package_spec).collect(),
        Err(err) => {
            *unmeasured = Some(format!(
                "the closure's package directories could not be read, so this collar holds no \
                 measure for its currency: {}",
                err, //
            ));
            Vec::new()
        }
    }
}

/// A package directory as a pathspec git and a catena can both carry: the
/// closure answers a crate standing at the repository's root as the empty
/// directory, which a whitespace-joined measure would drop and a catena could
/// not hold, so it reads as the root itself.
pub fn bkcrm_package_spec(package: String) -> String {
    if package.is_empty() {
        ".".to_string()
    } else {
        package
    }
}

/// The proof that needs cargo: the permitted crates against the manifest's
/// direct dependencies.
///
/// CARGO IS THE ORACLE AND NOTHING HERE RECOMPUTES IT. What each manifest
/// declares is read back from cargo's own account of it; a reader that parsed
/// manifests itself would be a second resolver, and the whole election of this
/// backend is that nothing reimplements what cargo knows.
///
/// IT GOES THROUGH THE LEASH, never a bare command, so the pin is stated, the
/// lock is enforced and the fence is proven for this reading exactly as for a
/// build.
///
/// THE CLOSURE IS WALKED LOCALLY RATHER THAN RESOLVED WHOLE, and that is forced
/// rather than preferred. A resolved closure is every package in the lock, and
/// asking for one offline refuses wherever the lock names a crate this station
/// never fetched — a platform-gated dependency is the standing case, resolved
/// into the lock on every platform and downloaded on none but its own. Asking
/// for it ONLINE is worse: a routine invocation verifies and never downloads,
/// and tattoo is as routine as an invocation gets. So each LOCAL manifest is
/// asked about on its own, with no closure resolved at any step, and the local
/// edges are followed from one answer to the next. Every registry package is
/// thereby out of the question by construction, which is also the honest scope:
/// what a collar measures is the source compiled from OUR trees, and a registry
/// crate is pinned by the lock rather than elected by a collar.
pub(crate) fn zbkcrm_cargo(
    repository: &Path,
    dispatch: &bkcrd_Dispatch,
    collar: &bkcre_Collar,
    findings: &mut Vec<String>,
) {
    let declared = collar.bkcre_field("BKRR_MANIFEST");

    if declared.is_empty() {
        return;
    }

    let manifest = repository.join(declared);

    if !manifest.is_file() {
        findings.push(format!(
            "BKRR_MANIFEST names '{}', where no manifest stands",
            declared, //
        ));
        return;
    }

    let account = match zbkcrm_account(repository, dispatch, &manifest) {
        Ok(account) => account,
        Err(err) => {
            findings.push(err);
            return;
        }
    };

    // A suite is compiled with the crate's dev-dependencies and an app is not,
    // so the kind decides what the proof below is taken over.
    let tested = !collar.bkcre_app();

    zbkcrm_crates(collar, &account, tested, findings);
}

/// Whether a dependency of this kind is compiled into what the collar declares.
///
/// `own` says whether the edge leaves the crate the collar names, which is the
/// only place a dev edge is ever followed.
fn zbkcrm_compiled(kind: &str, own: bool, tested: bool) -> bool {
    if kind == ZBKCRM_KIND_DEV {
        return own && tested;
    }
    true
}

/// One dependency's kind, cargo's own word for it. A normal dependency states
/// null, which reads here as the empty word.
fn zbkcrm_kind(dependency: &bkcj_Value) -> &str {
    dependency
        .bkcj_field("kind")
        .and_then(bkcj_Value::bkcj_string)
        .unwrap_or("")
}

/// THE BUILD DIRECTORY CARGO ITSELF REPORTS for a manifest, absolute and as
/// cargo spells it.
///
/// TAKEN FROM CARGO RATHER THAN COMPOSED. A manifest's directory plus `target`
/// is right for most crates and wrong for exactly the ones a sweep must not get
/// wrong: a crate whose build directory is moved by configuration or by
/// environment would be missed, and a workspace member's would be named where
/// nothing stands. Cargo holds the answer, so it is asked.
///
/// It is a fact about the ANSWER rather than about a package, which is why it is
/// read from the account's own root: the field stands beside `packages` and not
/// inside one, and a workspace answers one build directory for every member.
pub fn bkcrm_target_directory(
    repository: &Path,
    dispatch: &bkcrd_Dispatch,
    manifest: &Path,
) -> Result<PathBuf, String> {
    let answer = zbkcrm_answer(repository, dispatch, manifest)?;

    answer
        .bkcj_field("target_directory")
        .and_then(bkcj_Value::bkcj_string)
        .map(PathBuf::from)
        .ok_or_else(|| {
            format!(
                "cargo's account of '{}' names no build directory",
                manifest.display(), //
            )
        })
}

/// Cargo's own account of ONE manifest, no closure resolved.
///
/// The package asked for is the one whose manifest path is the one asked about,
/// matched after both are settled: a manifest naming a workspace answers for its
/// members too, and the answer must be about the crate the collar declares.
fn zbkcrm_account(
    repository: &Path,
    dispatch: &bkcrd_Dispatch,
    manifest: &Path,
) -> Result<bkcj_Value, String> {
    let answer = zbkcrm_answer(repository, dispatch, manifest)?;

    let packages = answer
        .bkcj_field("packages")
        .and_then(bkcj_Value::bkcj_array)
        .ok_or_else(|| {
            format!(
                "cargo's account of '{}' names no packages",
                manifest.display(), //
            )
        })?;

    let wanted = zbkcrm_settled(manifest).ok_or_else(|| {
        format!(
            "'{}' settles to no real path, so cargo's answer cannot be matched to it",
            manifest.display(), //
        )
    })?;

    packages
        .iter()
        .find(|package| {
            package
                .bkcj_field("manifest_path")
                .and_then(bkcj_Value::bkcj_string)
                .and_then(|seen| zbkcrm_settled(Path::new(seen)))
                .is_some_and(|seen| seen == wanted)
        })
        .cloned()
        .ok_or_else(|| {
            format!(
                "cargo's account names {} package(s) and none of them stands at '{}'",
                packages.len(),
                manifest.display(), //
            )
        })
}

/// CARGO'S WHOLE ANSWER about a manifest, decoded and its schema checked.
///
/// ONE QUESTION, TWO READINGS. The package a collar declares and the build
/// directory that manifest builds into are both answered by this one invocation,
/// and homing it here is what keeps a second caller from asking a
/// differently-shaped question — the flags above say as much, and a second
/// composition of them would make that sentence false.
fn zbkcrm_answer(
    repository: &Path,
    dispatch: &bkcrd_Dispatch,
    manifest: &Path,
) -> Result<bkcj_Value, String> {
    let recalled = bkcl_leash::bkcl_recall(
        repository,
        dispatch,
        manifest,
        ZBKCRM_METADATA,
        [
            ZBKCRM_NO_DEPS,
            ZBKCRM_FORMAT_FLAG,
            ZBKCRM_FORMAT,
            ZBKCRM_OFFLINE,
        ],
        &[],
    )
    .map_err(|err| {
        format!(
            "cargo could not be asked about '{}': {}",
            manifest.display(),
            err, //
        )
    })?;

    // THE CODE IS READ BEFORE THE ANSWER IS, which is the shape the recalling
    // face asks of its callers: it answers `Ok` for a cargo that exited nonzero,
    // the refusal being about reaching cargo at all, so a caller that read the
    // answer first would parse whatever a failed run happened to leave behind.
    if !recalled.run.bkcl_landed() {
        return Err(format!(
            "cargo refused to describe '{}': {}",
            manifest.display(),
            recalled.grievance.trim(), //
        ));
    }

    // THE DECODE IS CHECKED RATHER THAN LOSSY, which is the whole reason the
    // face hands back bytes: a lossy decode would replace an unreadable byte
    // with a valid character and hand the parser text that is still well formed,
    // corrupting an answer where no reader downstream could detect it. An answer
    // that is not text is a refusal here.
    let said = std::str::from_utf8(&recalled.said).map_err(|err| {
        format!(
            "cargo's account of '{}' is not text: {}",
            manifest.display(),
            err, //
        )
    })?;

    let answer = bkcj_read(said).map_err(|err| {
        format!(
            "cargo's account of '{}' could not be read: {}",
            manifest.display(),
            err, //
        )
    })?;

    if answer
        .bkcj_field("version")
        .and_then(bkcj_Value::bkcj_number)
        != Some(ZBKCRM_FORMAT_VERSION)
    {
        return Err(format!(
            "cargo answered about '{}' in a schema this reading was not written against",
            manifest.display(), //
        ));
    }

    Ok(answer)
}

/// Every LOCAL package feeding the artifact this manifest declares, repo-relative
/// and including the manifest's own.
///
/// PUBLISHED SO A SECOND READER NEEDS NO SECOND WALK. The gangline's arrears
/// reading asks which collars a re-derived manifest stands upstream of, which is
/// this same question asked from the other end — and a walk of its own would be a
/// second thing to keep in step, the dev-edge rule among them, so that one tree
/// could come to hold two answers about what feeds what.
///
/// A dependency cargo reports with a path is one standing in a tree of ours, and
/// its own dependencies are followed in turn. The visited set is a CYCLE GUARD
/// rather than an efficiency: a dev-dependency may point back at a crate already
/// walked, which cargo permits and which would otherwise walk forever.
///
/// A local package standing OUTSIDE the repository is walked and then dropped
/// from the answer: no measure of this collar's could hold it, and the leash
/// already refuses to build a crate that stands outside the tree it is bounded
/// by.
pub fn bkcrm_closure(
    repository: &Path,
    dispatch: &bkcrd_Dispatch,
    manifest: &Path,
    tested: bool,
) -> Result<Vec<String>, String> {
    let mut walked: Vec<PathBuf> = Vec::new();
    let mut owed: Vec<(PathBuf, bool)> = vec![(manifest.to_path_buf(), true)];
    let mut local: Vec<String> = Vec::new();

    while let Some((next, own)) = owed.pop() {
        let settled = std::fs::canonicalize(&next).unwrap_or_else(|_| next.clone());
        if walked.contains(&settled) {
            continue;
        }
        walked.push(settled);

        let account = zbkcrm_account(repository, dispatch, &next)?;

        if let Some(directory) = zbkcrm_relative(repository, next.parent()) {
            if !local.contains(&directory) {
                local.push(directory);
            }
        }

        let Some(dependencies) = account
            .bkcj_field("dependencies")
            .and_then(bkcj_Value::bkcj_array)
        else {
            continue;
        };

        for dependency in dependencies {
            if !zbkcrm_compiled(zbkcrm_kind(dependency), own, tested) {
                continue;
            }

            let Some(path) = dependency
                .bkcj_field("path")
                .and_then(bkcj_Value::bkcj_string)
            else {
                continue;
            };

            owed.push((Path::new(path).join(ZBKCRM_MANIFEST_FILE), false));
        }
    }

    Ok(local)
}

/// Every direct dependency the manifest declares is named in exactly one of the
/// collar's two crate lists.
///
/// LOCAL AND EXTERNAL ALIKE. The field's job is that nothing links in unnoticed,
/// and a sibling crate in this repository is as much a link as a registry crate
/// is; exempting the local ones would leave the one class of dependency a
/// reviewer is least likely to look for outside the declaration.
///
/// WHAT IS EXEMPT IS DECIDED BY THE KIND AND NEVER BY THE CRATE. An app is not
/// compiled with its crate's dev-dependencies, so demanding that its collar
/// permit one would demand a declaration that is false about the artifact.
///
/// THE GUARD READS THE UNION, which is what makes the partition a partition
/// rather than two rosters: a name in either list has been declared, and a name
/// in both declares two contradictory things about one dependency.
fn zbkcrm_crates(
    collar: &bkcre_Collar,
    account: &bkcj_Value,
    tested: bool,
    findings: &mut Vec<String>,
) {
    let Some(tamed) = collar.regime.brprc_catena("BKRR_TAMED_CRATES") else {
        return;
    };

    // The none-sprue is not a crate name, so it leaves the reading here and the
    // union below is over crates alone.
    let feral: Vec<&str> = match collar.regime.brprc_catena("BKRR_FERAL_CRATES") {
        None => Vec::new(),
        Some(declared) => declared
            .into_iter()
            .filter(|held| *held != BKCRE_TAMED)
            .collect(),
    };

    for named in &feral {
        findings.push(format!(
            "BKRR_FERAL_CRATES names '{}' — a feral crate is refused, never provisioned \
             (BKr_4n2). The kennel provisions nothing for a build script and exports no variable \
             into one, so the field admits {} alone: the crate leaves the closure, or its fetching \
             half is replaced by something the tree holds and the collar declares it tamed",
            named,
            BKCRE_TAMED, //
        ));

        if tamed.contains(named) {
            findings.push(format!(
                "'{}' is named in BKRR_TAMED_CRATES and BKRR_FERAL_CRATES both — every direct \
                 dependency stands in exactly one of the two, and the pair the validate door \
                 proves disjoint cannot say both of one crate",
                named, //
            ));
        }
    }

    let Some(dependencies) = account
        .bkcj_field("dependencies")
        .and_then(bkcj_Value::bkcj_array)
    else {
        return;
    };

    for dependency in dependencies {
        if !zbkcrm_compiled(zbkcrm_kind(dependency), true, tested) {
            continue;
        }

        let Some(named) = dependency
            .bkcj_field("name")
            .and_then(bkcj_Value::bkcj_string)
        else {
            continue;
        };

        if tamed.contains(&named) || feral.contains(&named) {
            continue;
        }

        findings.push(format!(
            "'{}' is a direct dependency of the manifest and neither BKRR_TAMED_CRATES nor \
             BKRR_FERAL_CRATES names it — every direct dependency is named in allow form, the \
             lock pinning the closure beyond them",
            named, //
        ));
    }
}

/// A path as the filesystem settles it, so a symlink cannot make one path read
/// as two.
fn zbkcrm_settled(path: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(path).ok()
}

/// A path made relative to the repository, both settled first so that a symlink
/// on either side cannot make one path read as two.
fn zbkcrm_relative(repository: &Path, path: Option<&Path>) -> Option<String> {
    let path = path?;
    let settled = std::fs::canonicalize(path).ok()?;
    let root = std::fs::canonicalize(repository).ok()?;

    settled
        .strip_prefix(&root)
        .ok()
        .map(|rest| rest.to_string_lossy().replace('\\', "/"))
}

// eof
