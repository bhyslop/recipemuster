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

//! Hurdles for the weaned set and its broods: what discovery reads, what a set may
//! hold, and the drift a copy is refused for.

use super::bkcrd_dispatch::{
    bkcrd_weaned_audit, //
    BKCRD_BROOD,
    BKCRD_TOOLS,
    BKCRD_WEANED,
};
use super::bkcre_resolve::{
    bkcre_resolve,
    bkcre_walk, //
};
use super::bktre_resolve::{
    bktre_lured,
    zbktre_kennel, //
    ZBKTRE_SOUND,
};
use super::bktu_lure::bktu_Lure;

/// DISCOVERY READS THE WEANED SET AND NOTHING ELSE. A declaration standing
/// anywhere else in the tree — beside a crate, or under a build directory — is
/// no declaration to any door, and the set's own instance is found.
#[test]
fn bktrd_discovery_reads_the_weaned_set_and_nothing_else() {
    let lure = zbktre_kennel("weaned-only");
    lure.bktu_write("inner/app-inner/bkrr.env", ZBKTRE_SOUND);
    lure.bktu_write("target/suite-lure/bkrr.env", ZBKTRE_SOUND);

    let found = bkcre_walk(lure.bktu_root(), &lure.bktu_weaned()).expect("the set is readable");

    let named: Vec<String> = found
        .iter()
        .map(|held| held.file_name().unwrap().to_string_lossy().into_owned())
        .collect();

    assert_eq!(
        named,
        vec!["suite-lure".to_string()],
        "found: {:?}",
        found, //
    );
    assert!(
        bkcre_resolve(lure.bktu_root(), &bktre_lured(&lure), "app-inner").is_err(),
        "a declaration outside the weaned set resolves to no collar", //
    );
}

/// A weaned set that does not stand holds nothing, which is a reading and not a
/// refusal: a repository that weaned nothing gives a derby nothing to run.
#[test]
fn bktrd_an_absent_weaned_set_holds_nothing() {
    let lure = bktu_Lure::bktu_compose("unweaned");

    let found = bkcre_walk(lure.bktu_root(), &lure.bktu_weaned()).expect("an absent set reads");

    assert!(
        found.is_empty(),
        "found: {:?}",
        found, //
    );
}

/// THE LURE SPELLS THE KENNEL'S OWN SET NAMES, read from the other side — the
/// lure's constants asserted equal to the resolver's rather than merely intended
/// to agree.
#[test]
fn bktrd_the_lure_spells_the_kennels_own_set_names() {
    let lure = bktu_Lure::bktu_compose("set-names");

    assert!(
        lure.bktu_weaned().ends_with(BKCRD_WEANED),
        "{}",
        lure.bktu_weaned().display(), //
    );
    assert!(
        lure.bktu_brood_at("lk", "suite-lure").starts_with(&format!(
            "{}/lk/{}/",
            BKCRD_TOOLS,
            BKCRD_BROOD, //
        )),
        "{}",
        lure.bktu_brood_at("lk", "suite-lure"), //
    );
}

/// A weaned copy equal to the brood carrying its name resolves — the control for
/// both drift refusals below.
#[test]
fn bktrd_a_copy_equal_to_its_brood_resolves() {
    let lure = zbktre_kennel("brood-equal");
    lure.bktu_write(
        &lure.bktu_brood_at("lk", "suite-lure/bkrr.env"),
        ZBKTRE_SOUND,
    );

    bkcre_resolve(lure.bktu_root(), &bktre_lured(&lure), "suite-lure")
        .expect("a copy equal to its brood resolves");
    bkcrd_weaned_audit(lure.bktu_root(), &lure.bktu_weaned())
        .expect("a set of copies equal to their broods conforms");
}

/// ACTIVATION IS COPYING, NEVER AUTHORING. A weaned copy differing from its
/// brood refuses before any finding is gathered, naming both files and the copy
/// that repairs it.
#[test]
fn bktrd_a_copy_drifted_from_its_brood_refuses_naming_the_repair() {
    let lure = zbktre_kennel("brood-drift");
    lure.bktu_write(
        &lure.bktu_brood_at("lk", "suite-lure/bkrr.env"),
        &ZBKTRE_SOUND.replace("BKRR_SPEND=\"bknre_reader\"", "BKRR_SPEND=\"bknre_writer\""),
    );

    let refusal = bkcre_resolve(lure.bktu_root(), &bktre_lured(&lure), "suite-lure")
        .expect_err("a drifted copy refuses");

    let brood = lure.bktu_brood_at("lk", "suite-lure/bkrr.env");
    let copy = lure.bktu_weaned_at("suite-lure/bkrr.env");
    assert!(
        refusal.contains(&brood),
        "it reads: {}",
        refusal, //
    );
    assert!(
        refusal.contains(&copy),
        "it reads: {}",
        refusal, //
    );
    assert!(
        refusal.contains(&format!(
            "cp {} {}",
            brood,
            copy, //
        )),
        "it reads: {}",
        refusal, //
    );

    let audited = bkcrd_weaned_audit(lure.bktu_root(), &lure.bktu_weaned())
        .expect_err("the audit refuses the same drift");
    assert!(
        audited.contains(&brood),
        "it reads: {}",
        audited, //
    );
}

/// A WEANED SET DIFFERING FROM ITS BROOD'S REFUSES AT THE DRIFT CHECK, under the
/// family file's own refusal: the set is held to the kit that carries it byte for
/// byte, so a copy that drifted names both files and the copy that repairs it,
/// and the whole-set audit refuses it the same way. The family files agree here,
/// so what refuses is the set and nothing else.
#[test]
fn bktrd_a_weaned_set_drifted_from_its_brood_refuses_naming_the_repair() {
    let lure = zbktre_kennel("set-drift");
    lure.bktu_write(
        &lure.bktu_brood_at("lk", "suite-lure/bkrr.env"),
        ZBKTRE_SOUND,
    );
    lure.bktu_write(
        &lure.bktu_brood_at("lk", "suite-lure/bkrs.env"),
        "BKRS_FILES=\"src/lib.rs\"\nBKRS_PACKAGES=\"\"\n",
    );
    lure.bktu_write(
        &lure.bktu_weaned_at("suite-lure/bkrs.env"),
        "BKRS_FILES=\"src/lib.rs \\\n  Cargo.toml\"\nBKRS_PACKAGES=\"\"\n",
    );

    let refusal = bkcre_resolve(lure.bktu_root(), &bktre_lured(&lure), "suite-lure")
        .expect_err("a drifted set refuses");

    let brood = lure.bktu_brood_at("lk", "suite-lure/bkrs.env");
    let copy = lure.bktu_weaned_at("suite-lure/bkrs.env");
    assert!(
        refusal.contains(&brood),
        "it reads: {}",
        refusal, //
    );
    assert!(
        refusal.contains(&copy),
        "it reads: {}",
        refusal, //
    );
    assert!(
        refusal.contains(&format!(
            "cp {} {}",
            brood,
            copy, //
        )),
        "it reads: {}",
        refusal, //
    );

    let audited = bkcrd_weaned_audit(lure.bktu_root(), &lure.bktu_weaned())
        .expect_err("the audit refuses the same drift");
    assert!(
        audited.contains(&brood),
        "it reads: {}",
        audited, //
    );
}

/// A brood carrying the name under ANOTHER family is a difference, never a
/// match: the copy is not the kit's declaration however the bytes compare.
#[test]
fn bktrd_a_brood_of_another_family_is_a_drift() {
    let lure = zbktre_kennel("brood-family");
    lure.bktu_write(
        &lure.bktu_brood_at("lk", "suite-lure/bkrp.env"),
        ZBKTRE_SOUND,
    );

    let refusal = bkcre_resolve(lure.bktu_root(), &bktre_lured(&lure), "suite-lure")
        .expect_err("a brood of another family is no match");

    assert!(
        refusal.contains("differs from its brood"),
        "it reads: {}",
        refusal, //
    );
}

/// Two kits' broods carrying one name refuse, naming both — a copy can be proven
/// against no declaration when two kits make one.
#[test]
fn bktrd_two_broods_carrying_one_name_refuse_naming_both() {
    let lure = zbktre_kennel("brood-twice");
    lure.bktu_write(
        &lure.bktu_brood_at("lk", "suite-lure/bkrr.env"),
        ZBKTRE_SOUND,
    );
    lure.bktu_write(
        &lure.bktu_brood_at("mk", "suite-lure/bkrr.env"),
        ZBKTRE_SOUND,
    );

    let refusal = bkcre_resolve(lure.bktu_root(), &bktre_lured(&lure), "suite-lure")
        .expect_err("a name two broods declare refuses");

    assert!(
        refusal.contains(&lure.bktu_brood_at("lk", "suite-lure")),
        "it reads: {}",
        refusal, //
    );
    assert!(
        refusal.contains(&lure.bktu_brood_at("mk", "suite-lure")),
        "it reads: {}",
        refusal, //
    );
}

/// One instance directory holds one family file: a second refuses the whole
/// set, whichever family was asked for, since it is one name claimed twice.
#[test]
fn bktrd_an_instance_holding_two_family_files_refuses() {
    let lure = zbktre_kennel("two-families");
    lure.bktu_write(
        &lure.bktu_weaned_at("suite-lure/bkrk.env"),
        "BKRK_KIBBLE=\"suite-lure\"\n",
    );

    let refusal = bkcre_walk(lure.bktu_root(), &lure.bktu_weaned())
        .expect_err("an instance of two families refuses");

    assert!(
        refusal.contains("holds 2 family file(s)"),
        "it reads: {}",
        refusal, //
    );
}

/// A file standing loose in the weaned set is no instance and refuses — the set
/// holds one directory per declaration and nothing else.
#[test]
fn bktrd_a_loose_file_in_the_weaned_set_refuses() {
    let lure = zbktre_kennel("loose");
    lure.bktu_write(&lure.bktu_weaned_at("bkrr.env"), ZBKTRE_SOUND);

    let refusal =
        bkcre_walk(lure.bktu_root(), &lure.bktu_weaned()).expect_err("a loose file refuses");

    assert!(
        refusal.contains("no instance directory"),
        "it reads: {}",
        refusal, //
    );
}

// eof
