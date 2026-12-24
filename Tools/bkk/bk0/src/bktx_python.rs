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

//! Hurdles over the python family: the reading of a collar, and every refusal
//! the settling sitting listed.
//!
//! EVERY ONE OF THEM IS HERMETIC. The reading is over three files of text and a
//! declaration, so a lure holding them proves the whole of it without a network
//! and without a venv. What is NOT proven here is the converge, which is uv's
//! act and the heel pace's hurdle; nothing below spawns uv or reaches a station.
//!
//! EACH REFUSAL IS ONE CONFORMING PROJECT WITH ONE THING WRONG WITH IT, and the
//! conforming project is asserted clean first. A hurdle whose project was wrong
//! in two ways would go green on the wrong finding and stay green after the
//! finding it was written for stopped being raised.

use crate::bkce_election::bkce_Geography;
use crate::bkco_output::BKCO_VERB_GANGLINE;
use crate::bkct_tattoo::{
    bkct_proclamation_python,
    BKCT_LANGUAGE_PYTHON, //
};
use crate::bkcx_python::{
    bkcx_resolve,
    BKCX_LOCK_FILE, //
};
use crate::bktre_resolve::bktre_lured;
use crate::bktrx_exemplar::bktrx_Bent;
use crate::bktu_lure::bktu_Lure;

/// The collar every hurdle below composes, and the project it points at.
pub(crate) const ZBKTX_COLLAR: &str = "suite-lure";

pub(crate) const ZBKTX_AT: &str = "plindox";

/// The uv kibble a lure lays down so that a `required-version` has something to
/// be weighed against.
///
/// FABRICATED, AND DELIBERATELY NOT THE ESTATE'S PIN. A hurdle carrying the real
/// version would be a second home for it, left behind saying something that used
/// to be true at the next bump; what these hurdles prove is what the READER does
/// with a declaration, never what uv the estate stands on.
const ZBKTX_UV_VERSION: &str = "0.11.30";

const ZBKTX_UV_SEAL: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// A lure carrying one uv project, one python collar over it, and the uv kibble.
///
/// THE LURE IS NAMED BY ITS HURDLE, and the parameter is not decoration: the
/// harness runs these in parallel, so a shared name is a shared directory and
/// every hurdle then races its neighbours through one git init. That is not
/// hypothetical — it was driven, and all ten went red together on a failure
/// belonging to none of them.
pub(crate) fn zbktx_seated(named: &str, bent: &bktrx_Bent) -> bktu_Lure {
    let lure = bktu_Lure::bktu_compose(&format!(
        "python-{}",
        named, //
    ));

    lure.bktrx_project(ZBKTX_AT, ZBKTX_COLLAR, bent);

    lure.bktu_write(
        &lure.bktu_weaned_at("bki_uv/bkrk.env"),
        &format!(
            "BKRK_KIBBLE=\"bki_uv\"\n\
             BKRK_KIND=\"bknre_prebuilt\"\n\
             BKRK_PROGRAM=\"uv\"\n\
             BKRK_VERSION=\"{}\"\n\
             BKRK_SEAL=\"{}\"\n\
             BKRK_BYNAME=\"uv\"\n\
             BKRK_LARDER=\"https://example.invalid/releases\"\n\
             BKRK_BORDEREAU=\"dist-manifest.json\"\n",
            ZBKTX_UV_VERSION,
            ZBKTX_UV_SEAL, //
        ),
    );

    lure
}

/// Every finding the reading gathers against the seated collar.
pub(crate) fn zbktx_findings(lure: &bktu_Lure) -> Vec<String> {
    bkcx_resolve(lure.bktu_root(), &bktre_lured(lure), ZBKTX_COLLAR)
        .expect("the seated collar resolves")
        .findings
}

/// Whether any finding names this text, so a hurdle asserts on the condition it
/// was written for rather than on a count.
pub(crate) fn zbktx_names(findings: &[String], text: &str) -> bool {
    findings.iter().any(|finding| finding.contains(text))
}

#[test]
fn bktx_a_whole_python_collar_over_a_composed_project_carries_no_finding() {
    let lure = zbktx_seated("whole", &bktrx_Bent::default());
    let findings = zbktx_findings(&lure);

    assert!(
        findings.is_empty(),
        "a conforming python collar reported: {:?}",
        findings, //
    );
}

#[test]
fn bktx_a_conforming_collar_proclaims_with_the_python_language_value() {
    let lure = zbktx_seated("proclaims", &bktrx_Bent::default());
    let resolved = bkcx_resolve(lure.bktu_root(), &bktre_lured(&lure), ZBKTX_COLLAR)
        .expect("the collar resolves");

    let said = bkct_proclamation_python(
        &resolved.collar,
        "bknre_manifest",
        &bkce_Geography::Undispatched,
    );

    assert!(
        said.contains(&format!(
            "BKRC_LANGUAGE=\"{}\"",
            BKCT_LANGUAGE_PYTHON, //
        )),
        "the proclamation named no python language value: {}",
        said, //
    );

    // THE PROJECT POINTER SURFACES AS THE MANIFEST, which is the whole of what
    // makes the vocabulary tenant-blind: a consumer asks what declares this
    // launchable's dependencies and is never told which language answered.
    assert!(
        said.contains("BKRC_MANIFEST=\"plindox/pyproject.toml\""),
        "the proclamation carried no manifest row: {}",
        said, //
    );

    // NO FAMILY SPELLING REACHES THE ANSWER.
    assert!(
        !said.contains("BKRP_"),
        "a family spelling reached the proclamation: {}",
        said, //
    );
}

/// A project standing whole save its lock raises the lock's finding and no
/// other, and that finding names the door that writes a first lock.
///
/// THE DOORS THAT READ PAST IT READ PAST NOTHING ELSE, which is the property the
/// split exists for: with the lock's finding set aside, a conforming project
/// leaves nothing barring.
#[test]
fn bktx_a_project_awaiting_its_first_lock_raises_that_finding_alone() {
    let lure = zbktx_seated(
        "lockless-alone",
        &bktrx_Bent {
            lockless: true,
            ..Default::default()
        },
    );

    let resolved = bkcx_resolve(lure.bktu_root(), &bktre_lured(&lure), ZBKTX_COLLAR)
        .expect("the seated collar resolves");

    assert!(
        resolved.lockless,
        "a project lacking only its lock did not read as awaiting one: {:?}",
        resolved.findings, //
    );

    assert_eq!(
        resolved.findings.len(),
        1,
        "a project lacking only its lock raised more than the lock: {:?}",
        resolved.findings, //
    );

    assert!(
        resolved.bkcx_findings_but_lock().is_empty(),
        "with the lock set aside, findings still bar: {:?}",
        resolved.bkcx_findings_but_lock(), //
    );

    assert!(
        zbktx_names(&resolved.findings, BKCX_LOCK_FILE)
            && zbktx_names(&resolved.findings, BKCO_VERB_GANGLINE),
        "the lock's finding names neither the file nor the door that writes it: {:?}",
        resolved.findings, //
    );
}

/// The reading runs whole over a project awaiting its first lock, so a door
/// reading past the lock still meets every other finding.
///
/// THE PROJECT IS WRONG IN EXACTLY ONE OTHER WAY, a floor where a patch is owed,
/// and the hurdle asserts that one survives the setting-aside.
#[test]
fn bktx_a_project_awaiting_its_first_lock_still_meets_its_pin_reading() {
    let lure = zbktx_seated(
        "lockless-floor",
        &bktrx_Bent {
            lockless: true,
            pin: "3.12".to_string(),
            ..Default::default()
        },
    );

    let resolved = bkcx_resolve(lure.bktu_root(), &bktre_lured(&lure), ZBKTX_COLLAR)
        .expect("the seated collar resolves");

    assert!(
        resolved.lockless,
        "the control: a project lacking only its lock reads as awaiting one: {:?}",
        resolved.findings, //
    );

    assert!(
        zbktx_names(resolved.bkcx_findings_but_lock(), "floor"),
        "the pin's reading did not run over a project awaiting its lock: {:?}",
        resolved.findings, //
    );

    assert!(
        resolved
            .findings
            .last()
            .is_some_and(|last| last.contains(BKCX_LOCK_FILE)),
        "the lock's finding does not stand last: {:?}",
        resolved.findings, //
    );
}

// eof
