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

//! The python family's reading of a project's sources and its lock — the
//! findings a collar's project raises from what it builds from and what its lock
//! accounts for.
//!
//! THE LOCK IS UV'S, READ AS DATA. What a package entry carries is read for the
//! questions the kennel asks of it and no more: which packages the project's
//! own dependencies name, which arrive built, and which the converge would have
//! to build.

use crate::bkcrp_pyproject::{
    zbkcrp_at,
    zbkcrp_backend,
    zbkcrp_below,
    zbkcrp_flag,
    zbkcrp_sub,
    zbkcrp_text,
    zbkcrp_uv,
    zbkcrp_version, //
    ZBKCRP_BUILD_SYSTEM,
    ZBKCRP_UV_BACKEND,
};
use crate::bkcx_python::{
    bkcx_Collar, //
    BKCX_BAKED,
    BKCX_LOCK_FILE,
    BKCX_MANIFEST_FILE,
};
use crate::bkg_breviary::{
    BKG_BAKED_BASE,
    BKG_CRUDE_BASE, //
};
use std::path::Path;
use toml::de::{
    DeTable,
    DeValue, //
};

/// uv's own keys for a source the converge would have to build — a sibling
/// project by path, a workspace member, a git checkout — and the tables they
/// stand in.
///
/// ONE PROJECT STANDS PER ENVIRONMENT. Each of these arrives as source the lock
/// does not hash and is built on the station at install, so it is refused at
/// the converge by uv's sentence under the bar and here by the kennel's, ahead
/// of any spawn.
///
/// ONE PATH SOURCE IS ADMITTED, TRUSTED BY POSITION as the rust family's tamed
/// local crate is: a sibling project inside the same repository, installed
/// editable, on uv's own backend. Its bytes are the tree's own, committed under
/// the door law, and its build is the project's own build performed once more
/// by the backend the pinned uv carries. A copy uv installs from a directory is
/// refused still, since uv reinstalls one only when its declaration changes,
/// so an edit to its source would stand unseen in the environment.
const ZBKCRL_BUILT_SOURCES: &[&str] = &[
    "path",
    "workspace",
    "git", //
];

const ZBKCRL_SOURCE_PATH: &str = "path";

const ZBKCRL_SOURCE_EDITABLE: &str = "editable";

const ZBKCRL_SOURCES: &str = "sources";

const ZBKCRL_WORKSPACE: &str = "workspace";

/// uv's own keys inside its lock, read for the project's own entry, its account
/// of the manifest, and which packages carry a wheel.
///
/// THE OWN KEYS NAME A DIRECTORY, AND THE DIRECTORY PARTS THE TWO TREE-OWN
/// ENTRIES. The project's own entry stands at the lock's root, `.`; an editable
/// sibling wears the same key at its own directory, and is no second entry for
/// the project.
const ZBKCRL_LOCK_PACKAGE: &str = "package";

const ZBKCRL_LOCK_SOURCE: &str = "source";

const ZBKCRL_LOCK_OWN: &[&str] = &[
    "editable",
    "virtual", //
];

const ZBKCRL_LOCK_ROOT: &str = ".";

const ZBKCRL_LOCK_WHEELS: &str = "wheels";

const ZBKCRL_LOCK_METADATA: &str = "metadata";

const ZBKCRL_LOCK_REQUIRES_DIST: &str = "requires-dist";

const ZBKCRL_LOCK_REQUIRES_DEV: &str = "requires-dev";

/// No source the converge would have to build, and no workspace, save an
/// editable sibling inside the repository.
pub(crate) fn zbkcrl_built_sources(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    project: &Path,
    manifest: &DeTable<'_>,
    findings: &mut Vec<String>,
) {
    let Some(uv) = zbkcrp_uv(manifest) else {
        return;
    };

    if uv.contains_key(ZBKCRL_WORKSPACE) {
        findings.push(format!(
            "[tool.uv.{}] is declared — one project stands per environment, and a workspace \
             member is built on the station from source the lock does not hash, which is a {} \
             package the converge never builds (BKr_hpt)",
            ZBKCRL_WORKSPACE,
            BKG_CRUDE_BASE, //
        ));
    }

    let Some(sources) = zbkcrp_sub(uv, ZBKCRL_SOURCES) else {
        return;
    };

    for (named, declared) in sources.iter() {
        // A source is one table or a list of them, uv admitting both shapes.
        let value = declared.get_ref();
        let mut tables: Vec<&DeTable<'_>> = Vec::new();
        if let Some(table) = value.as_table() {
            tables.push(table);
        }
        if let Some(list) = value.as_array() {
            tables.extend(list.iter().filter_map(|held| held.get_ref().as_table()));
        }

        for table in tables {
            for key in ZBKCRL_BUILT_SOURCES {
                if !table.contains_key(*key) {
                    continue;
                }

                if *key == ZBKCRL_SOURCE_PATH {
                    zbkcrl_sibling(
                        repository,
                        dispatch,
                        project,
                        named.get_ref(),
                        table,
                        findings,
                    );
                    continue;
                }

                findings.push(format!(
                    "[tool.uv.{}] draws '{}' from a {} source — a dependency built on the \
                     station from source the lock does not hash is a {} package, which the \
                     converge never builds (BKr_hpt); one project stands per environment, and \
                     the one source by path admitted is a sibling inside the repository, \
                     installed editable",
                    ZBKCRL_SOURCES,
                    named.get_ref(),
                    key,
                    BKG_CRUDE_BASE, //
                ));
            }
        }
    }
}

/// A source by path stands as a sibling of the tree's own: editable, a
/// directory inside the repository holding a project of its own, and that
/// project on uv's own backend in the range the project itself is held to.
///
/// THE REPOSITORY BOUND IS READ ON SETTLED PATHS, so neither a symlink nor a
/// `..` can make a directory outside the tree read as one inside it; a path
/// that settles to nothing is outside by the same reading.
fn zbkcrl_sibling(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    project: &Path,
    named: &str,
    table: &DeTable<'_>,
    findings: &mut Vec<String>,
) {
    let declared = zbkcrp_text(table, ZBKCRL_SOURCE_PATH).unwrap_or("");

    if zbkcrp_flag(table, ZBKCRL_SOURCE_EDITABLE) != Some(true) {
        findings.push(format!(
            "[tool.uv.{}] draws '{}' from a path source not installed editable — uv installs \
             such a directory as a copy built on the station and reinstalls it only when its \
             declaration changes, a {} package the converge never builds (BKr_hpt); a sibling \
             inside the repository is declared with {} = true",
            ZBKCRL_SOURCES,
            named,
            BKG_CRUDE_BASE,
            ZBKCRL_SOURCE_EDITABLE, //
        ));
        return;
    }

    let settled = std::fs::canonicalize(project.join(declared)).ok();
    let root = std::fs::canonicalize(repository).ok();

    let Some(sibling) =
        settled.filter(|held| root.as_ref().is_some_and(|root| held.starts_with(root)))
    else {
        findings.push(format!(
            "[tool.uv.{}] draws '{}' from the path '{}', which settles to no directory inside \
             the repository — a source by path is trusted by position or not at all, and \
             anything outside the tree is a {} package the converge never builds (BKr_hpt)",
            ZBKCRL_SOURCES,
            named,
            declared,
            BKG_CRUDE_BASE, //
        ));
        return;
    };

    let read =
        match std::fs::read_to_string(sibling.join(BKCX_MANIFEST_FILE)) {
            Ok(read) => read,
            Err(err) => {
                findings.push(format!(
                "the sibling '{}' at '{}' carries no readable {}: {} — a source by path names a \
                 project of its own",
                named, declared, BKCX_MANIFEST_FILE, err, //
            ));
                return;
            }
        };

    let parsed = match DeTable::parse(&read) {
        Ok(parsed) => parsed,
        Err(err) => {
            findings.push(format!(
                "the sibling '{}' at '{}' carries a {} that could not be read as toml: {}",
                named,
                declared,
                BKCX_MANIFEST_FILE,
                err, //
            ));
            return;
        }
    };

    let manifest = parsed.get_ref();

    // THE PROJECT MAY DECLARE NO BUILD AT ALL AND THE SIBLING MAY NOT: an
    // editable install is a build, and a manifest naming no backend has uv reach
    // for a default one it fetches.
    if zbkcrp_sub(manifest, ZBKCRP_BUILD_SYSTEM).is_none() {
        findings.push(format!(
            "the sibling '{}' at '{}' declares no [{}] — an editable sibling is built by the \
             converge as the project is, so it names uv's own backend ({})",
            named,
            declared,
            ZBKCRP_BUILD_SYSTEM,
            ZBKCRP_UV_BACKEND, //
        ));
        return;
    }

    let mut held: Vec<String> = Vec::new();
    zbkcrp_backend(repository, dispatch, manifest, &mut held);

    for finding in held {
        findings.push(format!(
            "the sibling '{}' at '{}': {}",
            named,
            declared,
            finding, //
        ));
    }
}

/// The name a requirement string opens with.
pub(crate) fn zbkcrl_requirement_name(requirement: &str) -> &str {
    let requirement = requirement.trim();
    let end = requirement
        .find(|held: char| {
            !(held.is_ascii_alphanumeric() || held == '_' || held == '-' || held == '.')
        })
        .unwrap_or(requirement.len());

    &requirement[..end]
}

/// Whether a version answers a requirement's floor and ceiling, the two
/// unambiguous clause shapes; any other clause defers to uv.
pub(crate) fn zbkcrl_admits(requirement: &str, version: &str) -> bool {
    let Some(components) = zbkcrp_version(version) else {
        return true;
    };

    let name = zbkcrl_requirement_name(requirement);
    let clauses = requirement.trim()[name.len()..].trim();

    for clause in clauses.split(',') {
        let clause = clause.trim();

        if let Some(floor) = clause.strip_prefix(">=").and_then(zbkcrp_version) {
            if zbkcrp_below(&components, &floor) {
                return false;
            }
        } else if let Some(ceiling) = clause.strip_prefix('<').and_then(zbkcrp_version) {
            if !zbkcrp_below(&components, &ceiling) {
                return false;
            }
        }
    }

    true
}

/// The lists part the lock's own account of the manifest's direct dependencies.
///
/// THE PRECEDENT IS THE RUST PARTITION (`zbkcrm_crates`): the none-sprue filtered
/// out before the union is taken, the union read against the tool's own account,
/// a name in both lists a finding of its own, every finding gathered before
/// anything refuses, the refusal citing its rivet. THE ACCOUNT IS THE LOCK'S
/// AND NOT THE MANIFEST'S, which is where this parts from cargo metadata: the
/// lock's entry for the project itself carries its direct dependencies and its
/// groups with every name as uv spells it, so the collar spells them the same
/// way and no second reading of a requirement string stands here. The groups
/// count for an app and a suite alike, one environment per project carrying
/// both.
///
/// COVERAGE IS NOT READ HERE. Whether every declared environment has a wheel is
/// uv's reading at the lock-authoring door, which resolves fresh under the bar;
/// what this reading proves of a baked package is that the lock carries at
/// least one wheel for it, so a package the lock records as source alone — a
/// lock written outside that door — is found before any converge meets it.
pub(crate) fn zbkcrl_partition(project: &Path, collar: &bkcx_Collar, findings: &mut Vec<String>) {
    let lock = project.join(BKCX_LOCK_FILE);

    if !lock.is_file() {
        return;
    }

    let Some(baked) = collar.regime.brprc_catena("BKRP_BAKED_PACKAGES") else {
        return;
    };

    // THE NONE-SPRUE IS NOT A PACKAGE NAME, so it leaves the reading here and the
    // union below is over packages alone.
    let crude: Vec<&str> = match collar.regime.brprc_catena("BKRP_CRUDE_PACKAGES") {
        None => Vec::new(),
        Some(declared) => {
            if !declared.contains(&BKCX_BAKED) {
                findings.push(format!(
                    "{} carries no {} — the list says none is one by that value, and an empty \
                     list says nothing",
                    "BKRP_CRUDE_PACKAGES",
                    BKCX_BAKED, //
                ));
            }
            declared
                .into_iter()
                .filter(|held| *held != BKCX_BAKED)
                .collect()
        }
    };

    for named in &crude {
        findings.push(format!(
            "{} names '{}' — a {} package is refused, never built (BKr_hpt). The converge \
             installs wheels alone and provisions nothing for a build, so the field admits {} \
             alone: the package leaves the closure, or a wheel is served for it and the collar \
             names it {}",
            "BKRP_CRUDE_PACKAGES",
            named,
            BKG_CRUDE_BASE,
            BKCX_BAKED,
            BKG_BAKED_BASE, //
        ));

        if baked.contains(named) {
            findings.push(format!(
                "'{}' is named in {} and {} both — every direct dependency stands in exactly one \
                 of the two, and the pair the read-only door proves disjoint cannot say both of \
                 one package",
                named,
                "BKRP_BAKED_PACKAGES",
                "BKRP_CRUDE_PACKAGES", //
            ));
        }
    }

    let account = match zbkcrl_account(&lock) {
        Ok(account) => account,
        Err(err) => {
            findings.push(err);
            return;
        }
    };

    for named in &baked {
        if !account.direct.iter().any(|held| held == named) {
            findings.push(format!(
                "{} names '{}', which the lock's account of the manifest does not carry as a \
                 direct dependency — the lists name direct dependencies alone, spelled as the \
                 lock spells them, the closure beyond them being the lock's",
                "BKRP_BAKED_PACKAGES",
                named, //
            ));
            continue;
        }

        if !account.wheeled.iter().any(|held| held == named) {
            findings.push(format!(
                "{} names '{}' and the lock carries no wheel for it — a package the lock holds \
                 as source alone arrives {} on every platform, which the converge never builds \
                 (BKr_hpt)",
                "BKRP_BAKED_PACKAGES",
                named,
                BKG_CRUDE_BASE, //
            ));
        }
    }

    for named in &account.direct {
        if baked.contains(&named.as_str()) || crude.contains(&named.as_str()) {
            continue;
        }

        findings.push(format!(
            "'{}' is a direct dependency of the manifest and neither {} nor {} names it — every \
             direct dependency is named in allow form, as the lock spells it",
            named,
            "BKRP_BAKED_PACKAGES",
            "BKRP_CRUDE_PACKAGES", //
        ));
    }
}

/// The lock's account of the project it was written for: the direct
/// dependencies its own entry declares, groups included, and every package the
/// lock carries a wheel for.
struct zbkcrl_Account {
    direct: Vec<String>,
    wheeled: Vec<String>,
}

/// Read the lock's account, refusing in a sentence a finding can carry.
fn zbkcrl_account(lock: &Path) -> Result<zbkcrl_Account, String> {
    let packages = zbkcrl_lock_read(lock)?;

    let mut direct: Vec<String> = Vec::new();
    let mut wheeled: Vec<String> = Vec::new();
    let mut own = false;

    for package in &packages {
        if package.wheeled {
            wheeled.push(package.name.clone());
        }

        if package.own {
            own = true;
            direct.extend(package.direct.iter().cloned());
        }
    }

    // A SIBLING IS NO DIRECT DEPENDENCY THE LISTS NAME: it is the tree's own,
    // neither baked nor crude, and its own account stands beside the project's
    // rather than in it.
    direct.retain(|named| {
        !packages
            .iter()
            .any(|package| package.sibling && package.name == *named)
    });

    if !own {
        return Err(format!(
            "the project's {} carries no entry for the project itself, so the account the two \
             lists are read against stands nowhere — a lock the lock-authoring door writes \
             carries one",
            BKCX_LOCK_FILE, //
        ));
    }

    direct.sort();
    direct.dedup();

    Ok(zbkcrl_Account { direct, wheeled })
}

/// One package entry of a lock, read for what the kennel asks of it.
struct zbkcrl_Locked {
    name: String,
    /// Whether this is the project's own entry, sourced from its own directory.
    own: bool,
    /// Whether this is an editable sibling's entry, sourced from a directory of
    /// the tree other than the project's.
    sibling: bool,
    /// Whether the lock carries at least one wheel for it.
    wheeled: bool,
    /// The direct dependencies the entry declares, groups included — populated
    /// for the project's own entry alone.
    direct: Vec<String>,
}

/// Every package entry a lock carries.
fn zbkcrl_lock_read(lock: &Path) -> Result<Vec<zbkcrl_Locked>, String> {
    let read = std::fs::read_to_string(lock).map_err(|err| {
        format!(
            "the project's {} could not be read: {}",
            BKCX_LOCK_FILE,
            err, //
        )
    })?;

    let parsed = DeTable::parse(&read).map_err(|err| {
        format!(
            "the project's {} could not be read as toml: {}",
            BKCX_LOCK_FILE,
            err, //
        )
    })?;

    let table = parsed.get_ref();

    let Some(packages) = zbkcrp_at(table, ZBKCRL_LOCK_PACKAGE).and_then(DeValue::as_array) else {
        return Ok(Vec::new());
    };

    let mut read: Vec<zbkcrl_Locked> = Vec::new();

    for held in packages.iter() {
        let Some(package) = held.get_ref().as_table() else {
            continue;
        };

        let name = zbkcrp_text(package, "name").unwrap_or("").to_string();

        let directory = zbkcrp_sub(package, ZBKCRL_LOCK_SOURCE).and_then(|source| {
            ZBKCRL_LOCK_OWN
                .iter()
                .find_map(|key| zbkcrp_text(source, key))
        });

        let own = directory == Some(ZBKCRL_LOCK_ROOT);
        let sibling = directory.is_some() && !own;

        let wheeled = zbkcrp_at(package, ZBKCRL_LOCK_WHEELS)
            .and_then(DeValue::as_array)
            .map(|list| !list.is_empty())
            .unwrap_or(false);

        let mut direct: Vec<String> = Vec::new();

        if own {
            if let Some(metadata) = zbkcrp_sub(package, ZBKCRL_LOCK_METADATA) {
                if let Some(list) =
                    zbkcrp_at(metadata, ZBKCRL_LOCK_REQUIRES_DIST).and_then(DeValue::as_array)
                {
                    for entry in list.iter() {
                        if let Some(named) = entry
                            .get_ref()
                            .as_table()
                            .and_then(|entry| zbkcrp_text(entry, "name"))
                        {
                            direct.push(named.to_string());
                        }
                    }
                }

                if let Some(groups) = zbkcrp_sub(metadata, ZBKCRL_LOCK_REQUIRES_DEV) {
                    for group in groups.values() {
                        let Some(list) = group.get_ref().as_array() else {
                            continue;
                        };
                        for entry in list.iter() {
                            if let Some(named) = entry
                                .get_ref()
                                .as_table()
                                .and_then(|entry| zbkcrp_text(entry, "name"))
                            {
                                direct.push(named.to_string());
                            }
                        }
                    }
                }
            }
        }

        read.push(zbkcrl_Locked {
            name,
            own,
            sibling,
            wheeled,
            direct,
        });
    }

    Ok(read)
}

/// Every package the project's lock carries but the tree's own entries — the
/// project's and an editable sibling's — the roster the converge bars from
/// building (BKr_hpt).
///
/// READ OFF THE LOCK AND NEVER OFF THE MANIFEST, because the bar is over the
/// closure and the manifest names only its head. Every entry is named whether or
/// not this station's markers admit it: a name uv never installs here is a bar
/// nothing meets, and a roster narrowed by platform would be the reading the
/// kennel does not take.
pub fn bkcrl_lock_packages(project: &Path) -> Result<Vec<String>, String> {
    let packages = zbkcrl_lock_read(&project.join(BKCX_LOCK_FILE))?;

    Ok(packages
        .into_iter()
        .filter(|package| !package.own && !package.sibling)
        .map(|package| package.name)
        .collect())
}

// eof
