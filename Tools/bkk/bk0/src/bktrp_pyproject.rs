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

//! Hurdles for the python family's manifest findings: each composes a project
//! whose `pyproject.toml` carries one shape the kennel refuses or requires, and
//! reads the finding the collar's resolve raises over it.

use crate::bkcx_python::BKCX_LOCK_FILE;
use crate::bktrx_exemplar::bktrx_Bent;
use crate::bktx_python::{
    zbktx_findings,
    zbktx_names,
    zbktx_seated, //
};

#[test]
fn bktrp_an_absent_project_file_refuses() {
    let lure = zbktx_seated(
        "lockless",
        &bktrx_Bent {
            lockless: true,
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&lure);

    assert!(
        zbktx_names(&findings, BKCX_LOCK_FILE),
        "a project missing its lock reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrp_a_pin_disagreeing_with_the_manifests_requirement_refuses() {
    let lure = zbktx_seated(
        "pin-below",
        &bktrx_Bent {
            pin: "3.11.9".to_string(),
            requires: ">=3.12".to_string(),
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&lure);

    assert!(
        zbktx_names(&findings, "falls below the project's own floor"),
        "a pin below the manifest's floor reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrp_a_bare_minor_version_floor_refuses() {
    let lure = zbktx_seated(
        "pin-floor",
        &bktrx_Bent {
            pin: "3.12".to_string(),
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&lure);

    assert!(
        zbktx_names(&findings, "not an exact patch"),
        "a bare minor pin reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrp_a_non_default_index_declared_without_explicit_refuses() {
    let lure = zbktx_seated(
        "implicit-index",
        &bktrx_Bent {
            uv: "\n[[tool.uv.index]]\nname = \"house\"\nurl = \"https://example.invalid/simple\"\n\
             \n[tool.uv.sources]\nheld = { index = \"house\" }\n"
                .to_string(),
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&lure);

    assert!(
        zbktx_names(&findings, "non-default and not explicit"),
        "an implicit non-default index reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrp_an_index_strategy_refuses() {
    let lure = zbktx_seated(
        "strategy",
        &bktrx_Bent {
            uv: "\n[tool.uv]\nindex-strategy = \"unsafe-best-match\"\n".to_string(),
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&lure);

    assert!(
        zbktx_names(&findings, "index-strategy"),
        "a declared index strategy reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrp_a_kennel_owned_knob_in_the_uv_table_refuses() {
    let lure = zbktx_seated(
        "knob",
        &bktrx_Bent {
            uv: "\n[tool.uv]\npython-downloads = \"automatic\"\n".to_string(),
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&lure);

    assert!(
        zbktx_names(&findings, "the kennel states in the environment"),
        "a kennel-owned knob reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrp_a_build_bar_key_in_the_uv_table_refuses_citing_the_rivet() {
    let lure = zbktx_seated(
        "build-knob",
        &bktrx_Bent {
            uv: "\n[tool.uv]\nno-build = false\n".to_string(),
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&lure);

    assert!(
        zbktx_names(&findings, "no-build") && zbktx_names(&findings, "BKr_hpt"),
        "a build bar key in the project's table reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrp_a_flat_index_refuses_in_either_spelling() {
    let legacy = zbktx_seated(
        "flat-find-links",
        &bktrx_Bent {
            uv: "\n[tool.uv]\nfind-links = [\"/posed/flat\"]\n".to_string(),
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&legacy);

    assert!(
        zbktx_names(&findings, "serve the files from a simple index"),
        "a find-links index reported: {:?}",
        findings, //
    );

    let modern = zbktx_seated(
        "flat-format",
        &bktrx_Bent {
            uv: "\n[[tool.uv.index]]\nname = \"house\"\nurl = \"/posed/flat\"\nformat = \"flat\"\n\
             default = true\n"
                .to_string(),
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&modern);

    assert!(
        zbktx_names(&findings, "is declared flat"),
        "a flat-format index reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrp_dynamic_metadata_refuses() {
    let lure = zbktx_seated(
        "dynamic",
        &bktrx_Bent {
            uv: "dynamic = [\"version\"]\n".to_string(),
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&lure);

    assert!(
        zbktx_names(&findings, "cannot be locked under the build bar"),
        "dynamic metadata reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrp_a_backend_other_than_uvs_own_refuses_and_uvs_own_in_range_passes() {
    let foreign = zbktx_seated("backend-foreign", &bktrx_Bent {
        uv: "\n[build-system]\nrequires = [\"hatchling\"]\nbuild-backend = \"hatchling.build\"\n"
            .to_string(),
        ..Default::default()
    });
    let findings = zbktx_findings(&foreign);

    assert!(
        zbktx_names(&findings, "the backend is uv's own"),
        "a foreign backend reported: {:?}",
        findings, //
    );

    let beyond = zbktx_seated("backend-beyond", &bktrx_Bent {
        uv: "\n[build-system]\nrequires = [\"uv_build>=0.12.0,<0.13.0\"]\nbuild-backend = \"uv_build\"\n"
            .to_string(),
        ..Default::default()
    });
    let findings = zbktx_findings(&beyond);

    assert!(
        zbktx_names(&findings, "so the range admits the pin"),
        "a backend range beyond the kibble's pin reported: {:?}",
        findings, //
    );

    // THE CONTROL: uv's own backend in the range the kibble's pin satisfies
    // raises nothing.
    let own = zbktx_seated("backend-own", &bktrx_Bent {
        uv: "\n[build-system]\nrequires = [\"uv_build>=0.11.0,<0.12.0\"]\nbuild-backend = \"uv_build\"\n"
            .to_string(),
        ..Default::default()
    });
    let findings = zbktx_findings(&own);

    assert!(
        findings.is_empty(),
        "uv's own backend in range reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrp_a_required_version_excluding_the_kibbles_pin_refuses() {
    let lure = zbktx_seated(
        "required",
        &bktrx_Bent {
            uv: "\n[tool.uv]\nrequired-version = \">=0.12\"\n".to_string(),
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&lure);

    assert!(
        zbktx_names(&findings, "cannot be converged here"),
        "a required-version beyond the kibble's pin reported: {:?}",
        findings, //
    );
}

#[test]
fn bktrp_a_declared_index_no_source_draws_from_refuses() {
    let lure = zbktx_seated(
        "undrawn-index",
        &bktrx_Bent {
            uv: "\n[[tool.uv.index]]\nname = \"house\"\nurl = \"https://example.invalid/simple\"\n\
             explicit = true\n"
                .to_string(),
            ..Default::default()
        },
    );
    let findings = zbktx_findings(&lure);

    assert!(
        zbktx_names(&findings, "no [tool.uv.sources] entry draws from it"),
        "an index nothing draws from reported: {:?}",
        findings, //
    );
}

// eof
