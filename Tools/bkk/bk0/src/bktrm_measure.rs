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

//! Hurdles for the measure and the crates: what a collar's currency is measured
//! over, and the closure's crates held to the lists the collar declares.

use super::bkcre_resolve::bkcre_resolve;
use super::bktre_resolve::{
    bktre_lured,
    zbktre_findings,
    zbktre_kennel, //
    ZBKTRE_APP,
    ZBKTRE_SOUND,
};

/// A COLLAR HOLDING NO SET MEASURES OVER ITS CLOSURE'S PACKAGE DIRECTORIES, read
/// from cargo metadata at resolution: no field declares the measure, and a suite
/// takes no set, so the crate's own directory, its local dependency and — the
/// kind deciding — its local dev-dependency are what its position walks.
#[test]
fn bktrm_a_collar_holding_no_set_measures_over_its_closures_package_directories() {
    let lure = zbktre_kennel("closure-measure");

    let resolved = bkcre_resolve(lure.bktu_root(), &bktre_lured(&lure), "suite-lure")
        .expect("a sound collar resolves");

    let crate::bkcrm_measure::bkcrm_Measure::Packages(mut packages) = resolved.collar.measure
    else {
        panic!(
            "a collar holding no set measures over its closure: {:?}",
            resolved.collar.measure, //
        );
    };
    packages.sort();

    assert_eq!(
        packages,
        vec![".".to_string(), "inner".to_string(), "probe".to_string()],
        "the crate's own directory, its dependency and its dev-dependency", //
    );
}

/// AN ELECTED SET STANDING BESIDE A COLLAR IS ITS MEASURE, the files read off the
/// set and no field of the collar's consulted: an app striking an exergue is the
/// one collar that takes one.
#[test]
fn bktrm_a_standing_set_is_the_measure_of_an_app_striking_an_exergue() {
    let lure = zbktre_kennel("set-measure");
    lure.bktu_write(
        &lure.bktu_weaned_at("app-lure/bkrr.env"),
        &ZBKTRE_APP.replace(
            "BKRR_EXERGUE=\"bknre_unstruck\"",
            "BKRR_EXERGUE=\"gen_exergue.rs\"\nBKRR_STRIKE=\"tt/lure-b.Strike.sh\"",
        ),
    );
    lure.bktu_write(
        &lure.bktu_weaned_at("app-lure/bkrs.env"),
        "BKRS_FILES=\"src/lib.rs \\\n  Cargo.toml\"\nBKRS_PACKAGES=\"inner\"\n",
    );

    let resolved = bkcre_resolve(lure.bktu_root(), &bktre_lured(&lure), "app-lure")
        .expect("a sound collar resolves");

    assert!(
        resolved.findings.is_empty(),
        "an app striking an exergue holds a set soundly: {:?}",
        resolved.findings, //
    );
    assert_eq!(
        resolved.collar.measure,
        crate::bkcrm_measure::bkcrm_Measure::Elected(vec![
            "src/lib.rs".to_string(),
            "Cargo.toml".to_string()
        ]),
        "the measure is the set's files", //
    );
}

/// A direct dependency NEITHER LIST NAMES is a finding, local or not: the
/// field's job is that nothing links in unnoticed, and the guard reads the union
/// of the two (BKSCL-Collar.adoc "The tamed and the feral").
#[test]
fn bktrm_an_unpermitted_direct_dependency_is_a_finding() {
    let lure = zbktre_kennel("unpermitted");

    assert!(
        zbktre_findings(&lure, "suite-lure").is_empty(),
        "the sound collar names every direct dependency and owes no finding", //
    );

    lure.bktu_write(
        &lure.bktu_weaned_at("suite-lure/bkrr.env"),
        &ZBKTRE_SOUND.replace(
            "BKRR_TAMED_CRATES=\"inner probe\"",
            "BKRR_TAMED_CRATES=\"probe\"",
        ),
    );

    let findings = zbktre_findings(&lure, "suite-lure");

    assert_eq!(
        findings.len(),
        1,
        "findings: {:?}",
        findings, //
    );
    assert!(
        findings[0].contains("BKRR_TAMED_CRATES"),
        "it reads: {}",
        findings[0], //
    );
    assert!(
        findings[0].contains("BKRR_FERAL_CRATES"),
        "it reads: {}",
        findings[0], //
    );
    assert!(
        findings[0].contains("inner"),
        "it reads: {}",
        findings[0], //
    );
}

/// A FERAL CRATE IS REFUSED, NEVER PROVISIONED (BKr_4n2).
/// The field admits the none-sprue alone at MVP, so a crate named beside it
/// refuses at validation — and the finding CITES THE RIVET, which is what
/// carries a reader from the refusal to the class and to its repair.
#[test]
fn bktrm_a_feral_crate_is_refused_citing_the_rivet() {
    let lure = zbktre_kennel("feral-named");

    assert!(
        zbktre_findings(&lure, "suite-lure").is_empty(),
        "the sound collar declares nothing feral and owes no finding", //
    );

    lure.bktu_write(
        &lure.bktu_weaned_at("suite-lure/bkrr.env"),
        &ZBKTRE_SOUND.replace(
            "BKRR_FERAL_CRATES=\"bknre_tamed\"",
            "BKRR_FERAL_CRATES=\"fetcher\"",
        ),
    );

    let findings = zbktre_findings(&lure, "suite-lure");

    assert_eq!(
        findings.len(),
        1,
        "findings: {:?}",
        findings, //
    );
    assert!(
        findings[0].contains("BKr_4n2"),
        "it reads: {}",
        findings[0], //
    );
    assert!(
        findings[0].contains("fetcher"),
        "it reads: {}",
        findings[0], //
    );
}

/// THE FIELD IS ASKED AT EVERY COLLAR, which is the whole reason a list admitting
/// one value is owed rather than tidy: an absence cannot be told from a
/// declaration, and the question would then go unasked wherever it was skipped.
#[test]
fn bktrm_a_collar_lacking_the_feral_field_is_a_finding() {
    let lure = zbktre_kennel("feral-absent");

    assert!(
        zbktre_findings(&lure, "suite-lure").is_empty(),
        "the sound collar declares the field and owes no finding", //
    );

    lure.bktu_write(
        &lure.bktu_weaned_at("suite-lure/bkrr.env"),
        &ZBKTRE_SOUND.replace("BKRR_FERAL_CRATES=\"bknre_tamed\"\n", ""),
    );

    let findings = zbktre_findings(&lure, "suite-lure");

    assert_eq!(
        findings.len(),
        1,
        "findings: {:?}",
        findings, //
    );
    assert!(
        findings[0].contains("BKRR_FERAL_CRATES"),
        "it reads: {}",
        findings[0], //
    );
    assert!(
        findings[0].contains("is not declared"),
        "it reads: {}",
        findings[0], //
    );
}

/// THE UNION IS WHAT THE GUARD READS, and this is the arm that proves it: a
/// direct dependency named in the FERAL list alone is declared, so the omission
/// reading stays silent about it and the rivet is what refuses it. Without this
/// hurdle the guard could read the tamed list alone and every other hurdle would
/// still pass, the two lists being disjoint everywhere else they are driven.
#[test]
fn bktrm_the_feral_half_of_the_union_is_a_declaration() {
    let lure = zbktre_kennel("union-feral");

    assert!(
        zbktre_findings(&lure, "suite-lure").is_empty(),
        "the sound collar names every direct dependency and owes no finding", //
    );

    lure.bktu_write(
        &lure.bktu_weaned_at("suite-lure/bkrr.env"),
        &ZBKTRE_SOUND
            .replace(
                "BKRR_TAMED_CRATES=\"inner probe\"",
                "BKRR_TAMED_CRATES=\"probe\"",
            )
            .replace(
                "BKRR_FERAL_CRATES=\"bknre_tamed\"",
                "BKRR_FERAL_CRATES=\"inner\"",
            ),
    );

    let findings = zbktre_findings(&lure, "suite-lure");

    assert_eq!(
        findings.len(),
        1,
        "findings: {:?}",
        findings, //
    );
    assert!(
        findings[0].contains("BKr_4n2"),
        "it reads: {}",
        findings[0], //
    );
    assert!(
        !findings.iter().any(|held| held.contains("neither")),
        "a crate the feral list names is declared, whatever else is owed about it: {:?}",
        findings, //
    );
}

/// THE TWO LISTS ARE DISJOINT, and a crate standing in both says two
/// contradictory things about one dependency. The finding names both fields, so
/// the reading that repairs it is the one the refusal describes.
#[test]
fn bktrm_a_crate_in_both_lists_is_a_finding() {
    let lure = zbktre_kennel("both-lists");

    assert!(
        zbktre_findings(&lure, "suite-lure").is_empty(),
        "the sound collar's two lists are disjoint and owe no finding", //
    );

    lure.bktu_write(
        &lure.bktu_weaned_at("suite-lure/bkrr.env"),
        &ZBKTRE_SOUND.replace(
            "BKRR_FERAL_CRATES=\"bknre_tamed\"",
            "BKRR_FERAL_CRATES=\"inner\"",
        ),
    );

    let findings = zbktre_findings(&lure, "suite-lure");

    // The rivet refuses the name as well, which is no duplicate: one reading is
    // about the class the name was put in, the other about its standing in two
    // lists at once.
    assert_eq!(
        findings.len(),
        2,
        "findings: {:?}",
        findings, //
    );
    assert!(
        findings.iter().any(|held| {
            held.contains("BKRR_TAMED_CRATES")
                && held.contains("BKRR_FERAL_CRATES")
                && held.contains("inner")
        }),
        "findings: {:?}",
        findings, //
    );
}

/// THE KIND DECIDES WHICH DEPENDENCIES COUNT, and this is the pair that shows
/// it: one lure, one manifest, one dev-dependency, and two collars over it that
/// differ in their kind and in nothing else that matters here.
///
/// The app is SOUND while naming neither `probe` in its allow list nor its
/// directory in its roots, because cargo compiles a dev-dependency into a test
/// target and never into a binary. The suite carrying the same omission is not.
/// Driven as a pair rather than as two hurdles: either half alone would pass
/// under a validator that simply ignored dev-dependencies, and only the contrast
/// says the kind did the work.
#[test]
fn bktrm_the_kind_decides_whether_a_dev_dependency_counts() {
    let lure = zbktre_kennel("dev-kind");

    lure.bktu_write(&lure.bktu_weaned_at("app-lure/bkrr.env"), ZBKTRE_APP);
    let app = zbktre_findings(&lure, "app-lure");
    assert!(
        app.is_empty(),
        "an app is not compiled with its crate's dev-dependencies, so it owes no declaration \
         about one: {:?}",
        app, //
    );

    lure.bktu_write(
        &lure.bktu_weaned_at("suite-lure/bkrr.env"),
        &ZBKTRE_SOUND.replace(
            "BKRR_TAMED_CRATES=\"inner probe\"",
            "BKRR_TAMED_CRATES=\"inner\"",
        ),
    );
    let suite = zbktre_findings(&lure, "suite-lure");

    assert_eq!(
        suite.len(),
        1,
        "findings: {:?}",
        suite, //
    );
    assert!(
        suite
            .iter()
            .any(|held| held.contains("BKRR_TAMED_CRATES") && held.contains("probe")),
        "findings: {:?}",
        suite, //
    );
}

// eof
