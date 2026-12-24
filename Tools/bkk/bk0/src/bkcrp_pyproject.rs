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

//! The python family's reading of a project's manifest — the findings a
//! collar's project raises from `pyproject.toml` alone.
//!
//! THE MANIFEST IS READ, NEVER RESTATED. Each check below reads one shape the
//! kennel refuses or requires in the project's own declaration file, and raises
//! a finding in a sentence its reader can act on. The collar module gathers
//! them; nothing here reads the lock, which the lockfile module reads.

use crate::bkcq_kibble::bkcq_resolve;
use crate::bkcrl_lockfile::{
    zbkcrl_admits,
    zbkcrl_built_sources,
    zbkcrl_partition,
    zbkcrl_requirement_name, //
};
use crate::bkcx_python::{
    bkcx_Collar, //
    BKCX_LOCK_FILE,
    BKCX_MANIFEST_FILE,
    BKCX_PIN_FILE,
    BKCX_UV,
};
use std::path::Path;
use toml::de::{
    DeTable,
    DeValue, //
};
use toml::Spanned;

/// The knobs the kennel states in the environment on every uv invocation, as
/// uv's own `[tool.uv]` table spells the ones it spells at all.
///
/// THE ROSTER IS THE PADDOCK'S SETTLED LIST AND NOT A GUESS AT UV'S SCHEMA. The
/// kennel states the venv path, the interpreter store, the wheel and archive
/// caches, the interpreter preference, the download posture, the bin directory,
/// the path and env-file postures, the locked sync and the offline posture. Most
/// of those reach uv through a variable alone and have NO table key at all, so
/// they cannot be carried by a project and are absent here rather than spelled
/// speculatively; what stands below is exactly the intersection of that list
/// with the keys a `pyproject.toml` can hold.
///
/// `index-strategy` is deliberately NOT here though the kennel states it: it
/// carries a refusal of its own below, beside the index rules it belongs with,
/// and a key in both rosters would be reported twice for one condition.
const ZBKCRP_KENNEL_KNOBS: &[&str] = &[
    "cache-dir",
    "python-preference",
    "python-downloads", //
];

/// uv's own key for the strategy the kennel states, refused beside the index
/// rules rather than among the knobs above.
const ZBKCRP_INDEX_STRATEGY: &str = "index-strategy";

/// uv's own keys for the build bar and its inverse, refused in a project's
/// table because the kennel states the bar itself.
///
/// FOUR KEYS AND ONE REASON. The kennel bars every dependency's build (BKr_hpt)
/// and states that bar in the environment, where it beats a project's table —
/// benched: the environment wins over a table saying the bar is off — but a key
/// stated in both places is the two-authorities failure the knob roster above
/// refuses, and the two inverse keys would demand the very builds the bar
/// refuses. The refusal here is for the reader, not the resolver.
const ZBKCRP_BUILD_KNOBS: &[&str] = &[
    "no-build",
    "no-build-package",
    "no-binary",
    "no-binary-package", //
];

/// uv's own key for a flat index — a directory of files — and the index format
/// word that declares one the modern way.
///
/// REFUSED BECAUSE A FLAT INDEX PROVES NO COVERAGE. Over a flat index uv
/// enforces a declared environment only for a package carrying no sdist, even
/// under the bar (benched on uv 0.11.30, both spellings), so a project served
/// from one has its missing wheel found at the converge of the station that
/// lacks it and never at the lock. A Palisade membrane, retired when uv
/// enforces the environment over a flat index as it does over a simple one.
const ZBKCRP_FIND_LINKS: &str = "find-links";

const ZBKCRP_INDEX_FORMAT: &str = "format";

const ZBKCRP_FORMAT_FLAT: &str = "flat";

/// The manifest format's own keys for metadata computed at build time and for
/// the build backend, and uv's name for its own backend.
///
/// A PROJECT WHOSE METADATA MUST BE BUILT TO BE READ cannot be locked under the
/// bar at all — uv refuses that build like any other — so every field stands
/// static. And THE PROJECT'S OWN BUILD IS THE ONE BUILD THE CONVERGE PERFORMS,
/// its requirements standing in no lock: a backend other than uv's own would be
/// fetched unpinned from an index the lock records nothing of, so the backend
/// is uv's, in a range the kibble's uv satisfies, which fetches nothing.
const ZBKCRP_DYNAMIC: &str = "dynamic";

pub(crate) const ZBKCRP_BUILD_SYSTEM: &str = "build-system";

const ZBKCRP_BUILD_BACKEND: &str = "build-backend";

const ZBKCRP_BUILD_REQUIRES: &str = "requires";

pub(crate) const ZBKCRP_UV_BACKEND: &str = "uv_build";

/// The reading over the project the collar names — the whole of what the
/// settling sitting listed, in the order a reader meets it.
///
/// THE DOCUMENT IS PARSED ONCE AND NEVER ESCAPES THIS BODY. The parse borrows
/// from the text it read, which is exactly the shape that keeps the reading
/// honest: the checks below are handed the table, and nothing downstream holds
/// a document after the bytes it came from are gone.
pub(crate) fn zbkcrp_project(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    collar: &bkcx_Collar,
    findings: &mut Vec<String>,
) {
    let declared = collar.bkcx_field("BKRP_MANIFEST");

    if declared.is_empty() {
        return;
    }

    if !declared.ends_with(BKCX_MANIFEST_FILE) {
        findings.push(format!(
            "BKRP_MANIFEST names '{}', which is no {} — a python collar points at the project's \
             own manifest as a rust collar points at its Cargo.toml",
            declared,
            BKCX_MANIFEST_FILE, //
        ));
        return;
    }

    let project = repository.join(collar.bkcx_project());

    // THE THREE FILES ARE REPORTED TOGETHER AND NOT ONE AT A TIME. A project
    // half-composed is the ordinary shape of this failure — a lock authored and
    // never committed, a pin file nobody wrote — and naming the first absent one
    // would hand its reader one repair and a fresh drive between each.
    let mut absent: Vec<&str> = Vec::new();
    for file in [BKCX_MANIFEST_FILE, BKCX_LOCK_FILE, BKCX_PIN_FILE] {
        if !project.join(file).is_file() {
            absent.push(file);
        }
    }

    // A LOCK ABSENT ALONE IS NO HALF-COMPOSED PROJECT but one awaiting its first
    // lock, so the reading below runs whole over it: the lock-authoring door has
    // to meet every other finding before it writes. The lock's own finding is
    // raised last, by the caller.
    if absent == [BKCX_LOCK_FILE] {
        absent.clear();
    }

    if !absent.is_empty() {
        findings.push(format!(
            "the project at '{}' carries no {} — a uv project is these three files standing \
             together ({}, {}, {}), and the environment is declared by all of them or by none",
            collar.bkcx_project().display(),
            absent.join(", "),
            BKCX_MANIFEST_FILE,
            BKCX_LOCK_FILE,
            BKCX_PIN_FILE, //
        ));
        return;
    }

    let read = match std::fs::read_to_string(project.join(BKCX_MANIFEST_FILE)) {
        Ok(read) => read,
        Err(err) => {
            findings.push(format!(
                "the project's {} could not be read: {}",
                BKCX_MANIFEST_FILE,
                err, //
            ));
            return;
        }
    };

    let parsed = match DeTable::parse(&read) {
        Ok(parsed) => parsed,
        Err(err) => {
            findings.push(format!(
                "the project's {} could not be read as toml: {}",
                BKCX_MANIFEST_FILE,
                err, //
            ));
            return;
        }
    };

    let manifest = parsed.get_ref();

    let pin = match std::fs::read_to_string(project.join(BKCX_PIN_FILE)) {
        Ok(read) => read.trim().to_string(),
        Err(err) => {
            findings.push(format!(
                "the project's {} could not be read: {}",
                BKCX_PIN_FILE,
                err, //
            ));
            return;
        }
    };

    zbkcrp_pin(&pin, manifest, findings);
    zbkcrp_uv_table(manifest, findings);
    zbkcrp_indexes(manifest, findings);
    zbkcrp_required(repository, dispatch, manifest, findings);
    zbkcrp_build_knobs(manifest, findings);
    zbkcrp_flat(manifest, findings);
    zbkcrl_built_sources(repository, dispatch, &project, manifest, findings);
    zbkcrp_dynamic(manifest, findings);
    zbkcrp_backend(repository, dispatch, manifest, findings);
    zbkcrl_partition(&project, collar, findings);
}

/// The pin names an exact patch, and does not fall below what the manifest
/// requires.
///
/// EXACTNESS IS THE KENNEL'S AND SATISFACTION IS UV'S, which is the line this
/// module's head draws. Three numeric components is a fact settled from the
/// bytes; whether a version answers an arbitrary PEP 440 specifier is a
/// resolver's judgment, and the one specifier shape read below is the
/// unambiguous one — a lower bound standing alone. Every other shape is left to
/// uv's own refusal at the converge rather than guessed at here, because a
/// second resolver would be free to disagree with the first and the disagreement
/// would surface as a project that validated clean and would not sync.
fn zbkcrp_pin(pin: &str, manifest: &DeTable<'_>, findings: &mut Vec<String>) {
    let Some(components) = zbkcrp_version(pin) else {
        findings.push(format!(
            "{} carries '{}', which names no version at all — the pin is the exact interpreter the \
             environment is built on, and it is read as three numeric components",
            BKCX_PIN_FILE, pin, //
        ));
        return;
    };

    if components.len() != 3 {
        findings.push(format!(
            "{} carries '{}', which is a {}-component floor and not an exact patch — a bare minor \
             version admits whichever patch the station happens to hold, which is the drift the \
             three-layer chain exists to close",
            BKCX_PIN_FILE,
            pin,
            components.len(), //
        ));
        return;
    }

    let Some(requirement) =
        zbkcrp_sub(manifest, "project").and_then(|project| zbkcrp_text(project, "requires-python"))
    else {
        return;
    };

    let Some(floor) = zbkcrp_floor(requirement) else {
        // A specifier this reading does not settle is not a finding: uv reads
        // the whole dialect and refuses at the converge, and a guess here would
        // be a second answer free to disagree with that one.
        return;
    };

    if zbkcrp_below(&components, &floor) {
        findings.push(format!(
            "{} carries '{}' and the manifest requires '{}' — the pin falls below the project's \
             own floor, so the environment the pin builds is one the project declares it does not \
             run on",
            BKCX_PIN_FILE,
            pin,
            requirement, //
        ));
    }
}

/// The project's uv table carries none of the knobs the kennel states.
///
/// TWO AUTHORITIES OVER ONE SETTING IS THE FAILURE, and the second is the one no
/// reader thinks to look at: the kennel states these on every invocation, so a
/// project restating one is either agreeing redundantly or disagreeing silently,
/// and nothing downstream can tell which.
fn zbkcrp_uv_table(manifest: &DeTable<'_>, findings: &mut Vec<String>) {
    let Some(uv) = zbkcrp_uv(manifest) else {
        return;
    };

    for knob in ZBKCRP_KENNEL_KNOBS {
        if uv.contains_key(*knob) {
            findings.push(format!(
                "[tool.uv] carries '{}', which the kennel states in the environment on every uv \
                 invocation — the project's table carries only what is the project's own, a \
                 setting declared in both places being one no reader can say which of the two won",
                knob, //
            ));
        }
    }
}

/// A declared non-default index is explicit and has a matching sources entry,
/// and the index strategy is absent.
///
/// AN IMPLICIT NON-DEFAULT INDEX IS THE SUPPLY-CHAIN SHAPE THIS REFUSES. An
/// index uv may consult for any package it likes is an index that can answer for
/// a package the default index also carries; marking it explicit and naming the
/// packages that come from it in `[tool.uv.sources]` is what turns "somewhere in
/// this set" into "this package, from this index". The strategy key is refused
/// beside them because it is the other half of the same reach: it widens which
/// indexes are consulted for a package already found.
fn zbkcrp_indexes(manifest: &DeTable<'_>, findings: &mut Vec<String>) {
    let Some(uv) = zbkcrp_uv(manifest) else {
        return;
    };

    if uv.contains_key(ZBKCRP_INDEX_STRATEGY) {
        findings.push(format!(
            "[tool.uv] carries '{}' — the kennel states the strategy, and a project widening which \
             indexes answer for a package it already located is the reach the explicit-index rule \
             exists to close",
            ZBKCRP_INDEX_STRATEGY, //
        ));
    }

    let Some(indexes) = zbkcrp_at(uv, "index").and_then(DeValue::as_array) else {
        return;
    };

    // Which index names the sources table actually draws from. Gathered once:
    // an index is answered for by any source entry naming it, and asking per
    // index would walk the table once per declaration.
    let drawn: Vec<&str> = zbkcrp_sub(uv, "sources")
        .map(|sources| {
            sources
                .values()
                .map(Spanned::get_ref)
                .filter_map(DeValue::as_table)
                .filter_map(|source| zbkcrp_text(source, "index"))
                .collect()
        })
        .unwrap_or_default();

    for declared in indexes.iter() {
        let Some(index) = declared.get_ref().as_table() else {
            continue;
        };

        if zbkcrp_flag(index, "default").unwrap_or(false) {
            continue;
        }

        let named = zbkcrp_text(index, "name").unwrap_or("");

        if named.is_empty() {
            findings.push(
                "[[tool.uv.index]] declares a non-default index carrying no name — an index \
                 nothing can name is one no source entry can draw from, so it is reachable only by \
                 the implicit search the explicit rule forbids"
                    .to_string(),
            );
            continue;
        }

        if !zbkcrp_flag(index, "explicit").unwrap_or(false) {
            findings.push(format!(
                "the index '{}' is non-default and not explicit — an implicit index is consulted \
                 for any package at all, including one the default index already answers for",
                named, //
            ));
        }

        if !drawn.contains(&named) {
            findings.push(format!(
                "the index '{}' is declared and no [tool.uv.sources] entry draws from it — an \
                 explicit index nothing names is an index nothing is fetched from, and the \
                 declaration is either stale or the sources entry was forgotten",
                named, //
            ));
        }
    }
}

/// A declared `required-version` admits the pin the uv kibble carries.
///
/// THE KENNEL SPAWNS UV FROM ITS OWN RESIDENCE AND FROM NOWHERE ELSE, so a
/// project demanding a uv the kibble does not declare is a project that cannot
/// be converged on this station whatever else is true of it — and it is worth
/// saying at validation rather than minutes into a converge.
fn zbkcrp_required(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    manifest: &DeTable<'_>,
    findings: &mut Vec<String>,
) {
    let Some(uv) = zbkcrp_uv(manifest) else {
        return;
    };

    let Some(requirement) = zbkcrp_text(uv, "required-version") else {
        return;
    };

    let kibble = match bkcq_resolve(repository, dispatch.bkcrd_weaned(), BKCX_UV) {
        Ok(resolved) => resolved.kibble,
        Err(err) => {
            findings.push(format!(
                "[tool.uv] requires uv '{}' and the kibble that pins uv could not be read: {}",
                requirement,
                err, //
            ));
            return;
        }
    };

    let pinned = kibble.bkcq_field("BKRK_VERSION").to_string();

    let (Some(components), Some(floor)) = (zbkcrp_version(&pinned), zbkcrp_floor(requirement))
    else {
        // As with the interpreter pin: a specifier shape this reading does not
        // settle defers to uv's own refusal rather than being guessed at.
        return;
    };

    if zbkcrp_below(&components, &floor) {
        findings.push(format!(
            "[tool.uv] requires uv '{}' and the kibble '{}' pins {} — the kennel spawns uv from \
             its own residence and from nowhere else, so a project requiring a version the kibble \
             does not carry cannot be converged here",
            requirement,
            BKCX_UV,
            pinned, //
        ));
    }
}

/// The project's uv table carries none of the build bar's keys.
fn zbkcrp_build_knobs(manifest: &DeTable<'_>, findings: &mut Vec<String>) {
    let Some(uv) = zbkcrp_uv(manifest) else {
        return;
    };

    for knob in ZBKCRP_BUILD_KNOBS {
        if uv.contains_key(*knob) {
            findings.push(format!(
                "[tool.uv] carries '{}' — the kennel bars every dependency's build and states the \
                 bar in the environment on every uv invocation (BKr_hpt), so a key that lifts or \
                 demands a build is the kennel's to state and never a project's",
                knob, //
            ));
        }
    }
}

/// No flat index, in either of uv's spellings.
fn zbkcrp_flat(manifest: &DeTable<'_>, findings: &mut Vec<String>) {
    let Some(uv) = zbkcrp_uv(manifest) else {
        return;
    };

    if uv.contains_key(ZBKCRP_FIND_LINKS) {
        findings.push(format!(
            "[tool.uv] carries '{}' — over a flat index uv proves no declared environment for a \
             package carrying an sdist, even under the build bar, so a missing wheel is found at \
             the converge that lacks it and never at the lock; serve the files from a simple index",
            ZBKCRP_FIND_LINKS, //
        ));
    }

    let Some(indexes) = zbkcrp_at(uv, "index").and_then(DeValue::as_array) else {
        return;
    };

    for declared in indexes.iter() {
        let Some(index) = declared.get_ref().as_table() else {
            continue;
        };

        if zbkcrp_text(index, ZBKCRP_INDEX_FORMAT) == Some(ZBKCRP_FORMAT_FLAT) {
            findings.push(format!(
                "the index '{}' is declared {} — over a flat index uv proves no declared \
                 environment for a package carrying an sdist, even under the build bar, so a \
                 missing wheel is found at the converge that lacks it and never at the lock; serve \
                 the files from a simple index",
                zbkcrp_text(index, "name").unwrap_or(""),
                ZBKCRP_FORMAT_FLAT, //
            ));
        }
    }
}

/// No dynamic metadata.
fn zbkcrp_dynamic(manifest: &DeTable<'_>, findings: &mut Vec<String>) {
    let Some(project) = zbkcrp_sub(manifest, "project") else {
        return;
    };

    let Some(dynamic) = zbkcrp_at(project, ZBKCRP_DYNAMIC).and_then(DeValue::as_array) else {
        return;
    };

    let named: Vec<&str> = dynamic
        .iter()
        .filter_map(|held| held.get_ref().as_str())
        .collect();

    if named.is_empty() {
        return;
    }

    findings.push(format!(
        "[project] declares {} = [{}] — a project whose metadata must be built to be read cannot \
         be locked under the build bar, so every field stands static in the manifest",
        ZBKCRP_DYNAMIC,
        named.join(", "), //
    ));
}

/// The project's own build, where it declares one, runs on uv's own backend in a
/// range the kibble's uv satisfies.
///
/// THE RANGE IS READ AS THE PIN IS: the two unambiguous clauses, a floor and a
/// ceiling, settled from the bytes, and every other clause left to uv.
pub(crate) fn zbkcrp_backend(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    manifest: &DeTable<'_>,
    findings: &mut Vec<String>,
) {
    let Some(system) = zbkcrp_sub(manifest, ZBKCRP_BUILD_SYSTEM) else {
        return;
    };

    let backend = zbkcrp_text(system, ZBKCRP_BUILD_BACKEND).unwrap_or("");

    if backend != ZBKCRP_UV_BACKEND {
        findings.push(format!(
            "[{}] names '{}' as its {} — the project's own build is the one build the converge \
             performs, and its requirements stand in no lock, so the backend is uv's own ({}), \
             which the pinned uv carries built in and fetches nothing for",
            ZBKCRP_BUILD_SYSTEM,
            backend,
            ZBKCRP_BUILD_BACKEND,
            ZBKCRP_UV_BACKEND, //
        ));
        return;
    }

    let requires: Vec<&str> = zbkcrp_at(system, ZBKCRP_BUILD_REQUIRES)
        .and_then(DeValue::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|held| held.get_ref().as_str())
                .collect()
        })
        .unwrap_or_default();

    let Some(requirement) = requires
        .iter()
        .find(|held| zbkcrl_requirement_name(held) == ZBKCRP_UV_BACKEND)
    else {
        findings.push(format!(
            "[{}] names {} and its {} does not require it — the range that keeps the build on the \
             pinned uv's own copy is the requirement's, and a backend required by nothing is \
             fetched from wherever uv looks",
            ZBKCRP_BUILD_SYSTEM,
            ZBKCRP_UV_BACKEND,
            ZBKCRP_BUILD_REQUIRES, //
        ));
        return;
    };

    if requires.len() != 1 {
        findings.push(format!(
            "[{}] requires {} beside other requirements ({}) — the project's build requirements \
             stand in no lock, so the one requirement is the backend the pinned uv carries built \
             in",
            ZBKCRP_BUILD_SYSTEM,
            ZBKCRP_UV_BACKEND,
            requires.join(", "), //
        ));
    }

    let kibble = match bkcq_resolve(repository, dispatch.bkcrd_weaned(), BKCX_UV) {
        Ok(resolved) => resolved.kibble,
        Err(err) => {
            findings.push(format!(
                "[{}] requires '{}' and the kibble that pins uv could not be read: {}",
                ZBKCRP_BUILD_SYSTEM,
                requirement,
                err, //
            ));
            return;
        }
    };

    let pinned = kibble.bkcq_field("BKRK_VERSION").to_string();

    if !zbkcrl_admits(requirement, &pinned) {
        findings.push(format!(
            "[{}] requires '{}' and the kibble '{}' pins {} — a range the pinned uv does not \
             satisfy would have uv fetch its backend from an index the lock holds nothing of, \
             so the range admits the pin",
            ZBKCRP_BUILD_SYSTEM,
            requirement,
            BKCX_UV,
            pinned, //
        ));
    }
}

/// The `[tool.uv]` table, where one stands.
pub(crate) fn zbkcrp_uv<'t, 'i>(manifest: &'t DeTable<'i>) -> Option<&'t DeTable<'i>> {
    zbkcrp_sub(manifest, "tool").and_then(|tool| zbkcrp_sub(tool, "uv"))
}

/// One value of a table, with the span the parser kept stripped off.
///
/// FOUR NAMED READINGS RATHER THAN A SPAN AT EVERY CALL SITE. The document type
/// below wraps every value in its source span, which this reading never uses;
/// unwrapping it once here keeps the checks above about the settings they are
/// checking rather than about the parser's bookkeeping.
///
/// THE DOCUMENT TYPE IS THE SERDE-FREE ONE, and that is the whole shape of the
/// crate's admission. Its ergonomic sibling is gated behind the crate's serde
/// feature, which this kit does not take: with the feature off, serde is not
/// linked into the kennel at all and no procedural macro is compiled — a
/// stronger reading of "no derive" than merely declining to derive anything.
pub(crate) fn zbkcrp_at<'t, 'i>(table: &'t DeTable<'i>, key: &str) -> Option<&'t DeValue<'i>> {
    table.get(key).map(Spanned::get_ref)
}

/// One sub-table of a table.
pub(crate) fn zbkcrp_sub<'t, 'i>(table: &'t DeTable<'i>, key: &str) -> Option<&'t DeTable<'i>> {
    zbkcrp_at(table, key).and_then(DeValue::as_table)
}

/// One string-valued key of a table.
pub(crate) fn zbkcrp_text<'t>(table: &'t DeTable<'_>, key: &str) -> Option<&'t str> {
    zbkcrp_at(table, key).and_then(DeValue::as_str)
}

/// One boolean-valued key of a table.
pub(crate) fn zbkcrp_flag(table: &DeTable<'_>, key: &str) -> Option<bool> {
    zbkcrp_at(table, key).and_then(DeValue::as_bool)
}

/// A version's numeric components, or `None` where the text names no version.
///
/// Only the numeric release segment is read. A pre-release or local suffix is
/// PEP 440's and not this reading's, and a pin carrying one is caught by the
/// component count rather than parsed.
pub(crate) fn zbkcrp_version(text: &str) -> Option<Vec<u64>> {
    let text = text.trim();

    if text.is_empty() {
        return None;
    }

    let components: Vec<Option<u64>> = text
        .split('.')
        .map(|component| component.parse::<u64>().ok())
        .collect();

    if components.iter().any(Option::is_none) {
        return None;
    }

    Some(components.into_iter().flatten().collect())
}

/// The lower bound a specifier states, where it states one ALONE.
///
/// THE ONE UNAMBIGUOUS SHAPE. A specifier carrying a comma carries a second
/// clause this reading does not settle, and one opening with any other operator
/// is not a floor at all; both answer `None`, which defers to uv rather than
/// guessing. That is the whole of the PEP 440 surface this module claims.
fn zbkcrp_floor(specifier: &str) -> Option<Vec<u64>> {
    let specifier = specifier.trim();

    if specifier.contains(',') {
        return None;
    }

    zbkcrp_version(specifier.strip_prefix(">=")?)
}

/// Whether a version falls below a floor, compared component by component.
///
/// A missing component reads as zero, which is the comparison's own convention
/// and not a guess: `3.12` and `3.12.0` name the same release.
pub(crate) fn zbkcrp_below(version: &[u64], floor: &[u64]) -> bool {
    let width = version.len().max(floor.len());

    for index in 0..width {
        let held = version.get(index).copied().unwrap_or(0);
        let owed = floor.get(index).copied().unwrap_or(0);

        if held != owed {
            return held < owed;
        }
    }

    false
}

// eof
