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

//! Hurdles for the python family's sources and lock reading: sibling sources,
//! sources the converge would build, and the lists' partition against the
//! lock's own account.

use crate::bktrx_exemplar::bktrx_Bent;
use crate::bktu_lure::bktu_Lure;
use crate::bktx_python::{
    zbktx_findings,
    zbktx_names,
    zbktx_seated, //
    ZBKTX_AT,
    ZBKTX_COLLAR,
};

#[test]
fn bktrl_a_source_the_converge_would_build_refuses() {
    let pathed = zbktx_seated(
        "source-path",
        &bktrx_Bent {
            uv: "\n[tool.uv.sources]\nsib = { path = \"../sib\" }\n".to_string(),
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&pathed);

    assert!(
        zbktx_names(&findings, "draws 'sib' from a path source")
            && zbktx_names(&findings, "BKr_hpt"),
        "a path source reported: {:?}",
        findings, //
    );

    let spanned = zbktx_seated(
        "source-workspace",
        &bktrx_Bent {
            uv: "\n[tool.uv.workspace]\nmembers = [\"sib\"]\n".to_string(),
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&spanned);

    assert!(
        zbktx_names(&findings, "one project stands per environment"),
        "a workspace reported: {:?}",
        findings, //
    );
}

/// The sibling every hurdle over a source by path stands beside the composed
/// project, inside the lure's repository.
const ZBKTRL_SIBLING: &str = "sib";

/// A sibling project beside the composed one, its build system the text given.
fn zbktrl_sibling(lure: &bktu_Lure, build: &str) {
    lure.bktu_write(
        &format!(
            "{}/pyproject.toml",
            ZBKTRL_SIBLING, //
        ),
        &format!(
            "[project]\nname = \"sib\"\nversion = \"0.0.1\"\nrequires-python = \">=3.12\"\n\
             dependencies = [\"beta\"]\n{}",
            build, //
        ),
    );
}

/// The build system a conforming sibling declares: uv's own backend in the range
/// the fabricated uv kibble satisfies.
const ZBKTRL_SIBLING_BUILD: &str =
    "\n[build-system]\nrequires = [\"uv_build>=0.11.0,<0.12.0\"]\nbuild-backend = \"uv_build\"\n";

/// A lock as uv writes one for a project taking an editable sibling: the
/// project's own entry at the lock's root, the sibling's entry at its own
/// directory carrying an account of its own, and both their dependencies
/// wheeled.
fn zbktrl_sibling_lock() -> String {
    let mut lock = String::from("version = 1\nrevision = 3\nrequires-python = \">=3.12\"\n\n");
    lock.push_str(
        "[[package]]\nname = \"lure\"\nversion = \"0.0.1\"\nsource = { virtual = \".\" }\n\
         dependencies = [{ name = \"alpha\" }, { name = \"sib\" }]\n\n\
         [package.metadata]\nrequires-dist = [{ name = \"alpha\" }, { name = \"sib\", editable = \"../sib\" }]\n\n",
    );
    lock.push_str(
        "[[package]]\nname = \"sib\"\nversion = \"0.0.1\"\nsource = { editable = \"../sib\" }\n\
         dependencies = [{ name = \"beta\" }]\n\n\
         [package.metadata]\nrequires-dist = [{ name = \"beta\" }]\n\n",
    );

    for name in ["alpha", "beta"] {
        lock.push_str(&format!(
            "[[package]]\nname = \"{0}\"\nversion = \"1.0\"\nsource = {{ registry = \"/posed/index\" }}\n\
             wheels = [\n    {{ path = \"/posed/files/{0}-1.0-py3-none-any.whl\" }},\n]\n\n",
            name, //
        ));
    }

    lock
}

#[test]
fn bktrl_an_editable_sibling_inside_the_repository_stands_tree_own() {
    let lure = zbktx_seated(
        "sibling-editable",
        &bktrx_Bent {
            uv: "\n[tool.uv.sources]\nsib = { path = \"../sib\", editable = true }\n".to_string(),
            baked: "alpha".to_string(),
            ..Default::default()
        },
    );
    zbktrl_sibling(&lure, ZBKTRL_SIBLING_BUILD);
    lure.bktu_write(
        &format!(
            "{}/uv.lock",
            ZBKTX_AT, //
        ),
        &zbktrl_sibling_lock(),
    );

    // THE SIBLING PASSES THE SOURCE BAR AND STANDS IN NO LIST. Its entry carries
    // the lock's own-entry key as the project's does, and a reading that took
    // every such entry for the project would merge the sibling's account into
    // the project's: 'beta' would read as a direct dependency the lists owe a
    // name, and the sibling itself as one the baked list forgot.
    let findings = zbktx_findings(&lure);

    assert!(
        findings.is_empty(),
        "an editable sibling inside the repository reported: {:?}",
        findings, //
    );

    // THE ROSTER LEAVES THE SIBLING OFF BY ITS LOCK ENTRY, as it leaves the
    // project, and bars everything the two of them reach.
    let barred = crate::bkcrl_lockfile::bkcrl_lock_packages(&lure.bktu_root().join(ZBKTX_AT))
        .expect("the posed lock reads");

    assert_eq!(barred, vec!["alpha".to_string(), "beta".to_string()]);
}

#[test]
fn bktrl_a_sibling_by_path_outside_its_bounds_still_refuses_citing_the_rivet() {
    // NOT EDITABLE: a sibling uv installs as a copy.
    let copied = zbktx_seated(
        "sibling-copied",
        &bktrx_Bent {
            uv: "\n[tool.uv.sources]\nsib = { path = \"../sib\" }\n".to_string(),
            ..Default::default()
        },
    );
    zbktrl_sibling(&copied, ZBKTRL_SIBLING_BUILD);
    let findings = zbktx_findings(&copied);

    assert!(
        zbktx_names(
            &findings,
            "draws 'sib' from a path source not installed editable"
        ) && zbktx_names(&findings, "BKr_hpt"),
        "a sibling not installed editable reported: {:?}",
        findings, //
    );

    // OUTSIDE THE REPOSITORY: the lure's own parent directory.
    let outside = zbktx_seated(
        "sibling-outside",
        &bktrx_Bent {
            uv: "\n[tool.uv.sources]\nsib = { path = \"../..\", editable = true }\n".to_string(),
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&outside);

    assert!(
        zbktx_names(&findings, "inside the repository") && zbktx_names(&findings, "BKr_hpt"),
        "a sibling outside the repository reported: {:?}",
        findings, //
    );

    // ON A FOREIGN BACKEND: the project's own bound, read off the sibling's own
    // manifest.
    let foreign = zbktx_seated(
        "sibling-backend",
        &bktrx_Bent {
            uv: "\n[tool.uv.sources]\nsib = { path = \"../sib\", editable = true }\n".to_string(),
            ..Default::default()
        },
    );
    zbktrl_sibling(
        &foreign,
        "\n[build-system]\nrequires = [\"hatchling\"]\nbuild-backend = \"hatchling.build\"\n",
    );
    let findings = zbktx_findings(&foreign);

    assert!(
        zbktx_names(&findings, "the sibling 'sib'") && zbktx_names(&findings, "uv_build"),
        "a sibling on a foreign backend reported: {:?}",
        findings, //
    );

    // NO BUILD SYSTEM AT ALL: nothing names the backend uv would build it with.
    let bare = zbktx_seated(
        "sibling-bare",
        &bktrx_Bent {
            uv: "\n[tool.uv.sources]\nsib = { path = \"../sib\", editable = true }\n".to_string(),
            ..Default::default()
        },
    );
    zbktrl_sibling(&bare, "");
    let findings = zbktx_findings(&bare);

    assert!(
        zbktx_names(&findings, "the sibling 'sib'") && zbktx_names(&findings, "declares no"),
        "a sibling declaring no build system reported: {:?}",
        findings, //
    );
}

/// A lock fixture: the project's own entry with its account of the direct
/// dependencies and the dev group, then one entry per package, carrying a wheel
/// or an sdist alone as the hurdle says.
pub(crate) fn zbktrl_lock(
    direct: &[&str],
    dev: &[&str],
    wheeled: &[&str],
    sourced: &[&str],
) -> String {
    let named = |list: &[&str]| -> String {
        list.iter()
            .map(|held| {
                format!(
                    "{{ name = \"{}\" }}",
                    held, //
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    };

    let mut lock = String::from("version = 1\nrevision = 3\nrequires-python = \">=3.12\"\n\n");
    lock.push_str(
        "[[package]]\nname = \"lure\"\nversion = \"0.0.1\"\nsource = { virtual = \".\" }\n\n",
    );
    lock.push_str(&format!(
        "[package.metadata]\nrequires-dist = [{}]\n\n",
        named(direct), //
    ));
    lock.push_str(&format!(
        "[package.metadata.requires-dev]\ndev = [{}]\n\n",
        named(dev), //
    ));

    for name in wheeled {
        lock.push_str(&format!(
            "[[package]]\nname = \"{0}\"\nversion = \"1.0\"\nsource = {{ registry = \"/posed/index\" }}\n\
             wheels = [\n    {{ path = \"/posed/files/{0}-1.0-py3-none-any.whl\" }},\n]\n\n",
            name, //
        ));
    }

    for name in sourced {
        lock.push_str(&format!(
            "[[package]]\nname = \"{0}\"\nversion = \"1.0\"\nsource = {{ registry = \"/posed/index\" }}\n\
             sdist = {{ path = \"/posed/files/{0}-1.0.tar.gz\" }}\n\n",
            name, //
        ));
    }

    lock
}

/// Bend one line of the composed collar, so a hurdle states the one thing it is
/// about rather than spelling the collar a second time.
fn zbktrl_bend_collar(lure: &bktu_Lure, from: &str, to: &str) {
    let at = lure.bktu_root().join(lure.bktu_weaned_at(&format!(
        "{}/bkrp.env",
        ZBKTX_COLLAR, //
    )));
    let said = std::fs::read_to_string(&at).expect("the composed collar reads");

    assert!(
        said.contains(from),
        "the composed collar carries no '{}' to bend",
        from, //
    );

    std::fs::write(&at, said.replace(from, to)).expect("the bent collar writes");
}

/// A seated project whose lock carries the given account, the collar naming the
/// baked list given.
fn zbktrl_partitioned(named: &str, baked: &str, lock: &str) -> bktu_Lure {
    let lure = zbktx_seated(
        named,
        &bktrx_Bent {
            baked: baked.to_string(),
            ..Default::default()
        },
    );

    lure.bktu_write(
        &format!(
            "{}/uv.lock",
            ZBKTX_AT, //
        ),
        lock,
    );

    lure
}

#[test]
fn bktrl_the_lists_together_name_the_locks_account_and_nothing_else() {
    // THE CONTROL: a direct dependency and a dev-group member, both wheeled,
    // both named baked, and nothing stands against the collar.
    let whole = zbktrl_partitioned(
        "partition-whole",
        "alpha pytest",
        &zbktrl_lock(&["alpha"], &["pytest"], &["alpha", "pytest"], &[]),
    );
    let findings = zbktx_findings(&whole);

    assert!(
        findings.is_empty(),
        "a whole partition reported: {:?}",
        findings, //
    );

    // A DIRECT DEPENDENCY NEITHER LIST NAMES, the dev group counting.
    let unlisted = zbktrl_partitioned(
        "partition-unlisted",
        "alpha",
        &zbktrl_lock(&["alpha"], &["pytest"], &["alpha", "pytest"], &[]),
    );
    let findings = zbktx_findings(&unlisted);

    assert!(
        zbktx_names(
            &findings,
            "'pytest' is a direct dependency of the manifest and neither"
        ),
        "an unlisted direct dependency reported: {:?}",
        findings, //
    );

    // A NAME THE LOCK'S ACCOUNT DOES NOT CARRY.
    let stray = zbktrl_partitioned(
        "partition-stray",
        "alpha pytest gamma",
        &zbktrl_lock(&["alpha"], &["pytest"], &["alpha", "pytest"], &[]),
    );
    let findings = zbktx_findings(&stray);

    assert!(
        zbktx_names(&findings, "names 'gamma', which the lock's account"),
        "a name the lock does not carry reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrl_a_name_in_both_lists_and_a_crude_name_each_refuse_citing_the_rivet() {
    let lure = zbktrl_partitioned(
        "partition-both",
        "alpha pytest",
        &zbktrl_lock(&["alpha"], &["pytest"], &["alpha", "pytest"], &[]),
    );

    zbktrl_bend_collar(
        &lure,
        "BKRP_CRUDE_PACKAGES=\"bknre_baked\"",
        "BKRP_CRUDE_PACKAGES=\"bknre_baked alpha\"",
    );

    let findings = zbktx_findings(&lure);

    assert!(
        zbktx_names(&findings, "names 'alpha'") && zbktx_names(&findings, "BKr_hpt"),
        concat!(
            "a name in the second list reported no ",
            crate::bkg_breviary::bkg_mcm_rivet_base!(),
            ": {:?}"
        ),
        findings, //
    );

    assert!(
        zbktx_names(
            &findings,
            "'alpha' is named in BKRP_BAKED_PACKAGES and BKRP_CRUDE_PACKAGES both"
        ),
        "a name in both lists reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrl_a_baked_name_the_lock_carries_no_wheel_for_refuses() {
    let lure = zbktrl_partitioned(
        "partition-sourced",
        "alpha pytest",
        &zbktrl_lock(&["alpha"], &["pytest"], &["pytest"], &["alpha"]),
    );
    let findings = zbktx_findings(&lure);

    assert!(
        zbktx_names(
            &findings,
            "names 'alpha' and the lock carries no wheel for it"
        ) && zbktx_names(&findings, "BKr_hpt"),
        "a listed name with no wheel reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrl_a_crude_list_without_its_none_value_refuses() {
    let lure = zbktrl_partitioned(
        "partition-none",
        "alpha pytest",
        &zbktrl_lock(&["alpha"], &["pytest"], &["alpha", "pytest"], &[]),
    );

    zbktrl_bend_collar(
        &lure,
        "BKRP_CRUDE_PACKAGES=\"bknre_baked\"",
        "BKRP_CRUDE_PACKAGES=\"\"",
    );

    let findings = zbktx_findings(&lure);

    assert!(
        zbktx_names(&findings, "carries no bknre_baked"),
        "an empty second list reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrl_a_lock_with_no_entry_for_the_project_refuses() {
    let lure = zbktrl_partitioned(
        "partition-ownerless",
        "",
        "version = 1\nrevision = 3\nrequires-python = \">=3.12\"\n",
    );
    let findings = zbktx_findings(&lure);

    assert!(
        zbktx_names(&findings, "carries no entry for the project itself"),
        "a lock with no project entry reported: {:?}",
        findings, //
    );
}

// eof
