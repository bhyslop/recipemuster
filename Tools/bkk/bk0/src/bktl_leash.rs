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

//! Hurdles over the leash (`bkcl_leash`) — the chokepoint's three disciplines.

use crate::bkcf_guard;
use crate::bkcl_leash;
use crate::bkco_output::BKCO_COLOPHON_REBED;
use crate::bktre_resolve::bktre_lured;
use crate::bktu_lure::bktu_Lure;

#[test]
fn bktl_a_recalled_run_hands_back_the_childs_own_words() {
    let lure = bktu_Lure::bktu_compose("leash-recall");
    lure.bktu_write(
        "Cargo.toml",
        "[package]\nname = \"recalled\"\nversion = \"0.0.1\"\nedition = \"2021\"\n\
         license = \"Apache-2.0\"\n",
    );
    // Cargo refuses a manifest naming no target at all, so the crate carries a
    // source file. That is a fact about cargo's requirements rather than about
    // this reading.
    lure.bktu_write("src/lib.rs", "pub fn planted() {}\n");
    lure.bktu_commit("a crate for the recall to ask about");

    let recall = bkcl_leash::bkcl_recall(
        lure.bktu_root(),
        &bktre_lured(&lure),
        &lure.bktu_root().join("Cargo.toml"),
        "metadata",
        ["--no-deps", "--format-version", "1", "--offline"],
        &[],
    )
    .expect("the lure is pinned and the tackroom holds its channel");

    assert!(
        recall.run.bkcl_landed(),
        "cargo refused the lure, saying: {}",
        recall.grievance, //
    );

    // THE ANSWER ARRIVES AS DATA, which is the whole difference between the two
    // faces: a driven run would have put this on a terminal, where the caller
    // that asked for it could not read it.
    let said = String::from_utf8(recall.said).expect("cargo's metadata is text");
    assert!(
        said.contains("recalled"),
        "the answer describes the crate that was asked about: {}",
        said, //
    );
    assert!(
        said.contains("Apache-2.0"),
        "the answer carries the field the manifest declares: {}",
        said, //
    );

    // THE SPELLING IS NOT IN THE ANSWER. The kennel's own account of what it ran
    // goes to its record and never into the child's stdout, which is what lets a
    // caller parse that stream whole rather than hunting for where it begins.
    assert!(
        recall.run.spelling.contains("+1.90.0"),
        "the pin is stated at the invocation: {}",
        recall.run.spelling, //
    );
    assert!(
        recall.run.spelling.contains("--locked"),
        "the lock rides the invocation: {}",
        recall.run.spelling, //
    );
    assert!(
        !said.contains("--locked"),
        "nothing of the leash's own reached the child's stdout: {}",
        said, //
    );
}

#[test]
fn bktl_a_recalled_run_stands_on_the_same_discipline_as_a_driven_one() {
    let lure = bktu_Lure::bktu_compose("leash-recall-discipline");
    lure.bktu_write("rust-toolchain.toml", "[toolchain]\nchannel = \"1.1.1\"\n");
    lure.bktu_commit("pin a channel no wembrot holds");

    // The refusal the driven face takes, taken here at the same place: ahead of
    // the spawn, so nothing is fetched. A face that skipped a discipline because
    // its caller wanted an answer rather than an exit would be exactly the
    // half-applied leash the chokepoint exists to make unspellable, and the two
    // would drift the moment one of them was edited.
    let refusal = bkcl_leash::bkcl_recall(
        lure.bktu_root(),
        &bktre_lured(&lure),
        &lure.bktu_root().join("Cargo.toml"),
        "metadata",
        Vec::<String>::new(),
        &[],
    )
    .expect_err("a channel the tackroom does not hold is refused");

    assert!(
        refusal.contains("never downloads unasked"),
        "the refusal says why it stopped rather than reporting a failed read: {}",
        refusal, //
    );
    assert!(
        refusal.contains(BKCO_COLOPHON_REBED),
        "the refusal names the door that re-lays what is missing: {}",
        refusal, //
    );
}

/// The composed seat reading, laid down as one lure crate the two hurdles below
/// vary in exactly one respect: whether the tree holds the kennel's election.
///
/// THE BUILD SCRIPT WRITES WHAT IT SAW rather than dying on it, because both
/// arms are readings rather than one reading and one refusal: a crate that died
/// when the variable was absent could prove the stated arm and could say nothing
/// at all about the removed one. What makes the stated arm a demand is the
/// assertion, which requires a position and never accepts the word.
fn zbktl_seat_crate(lure: &bktu_Lure) {
    lure.bktu_write(
        "Cargo.toml",
        "[package]\nname = \"seated\"\nversion = \"0.0.1\"\nedition = \"2021\"\n\
         license = \"Apache-2.0\"\nbuild = \"build.rs\"\n",
    );
    lure.bktu_write(
        "Cargo.lock",
        "# This file is automatically @generated by Cargo.\n\
         # It is not intended for manual editing.\n\
         version = 4\n\n\
         [[package]]\nname = \"seated\"\nversion = \"0.0.1\"\n",
    );
    lure.bktu_write("src/lib.rs", "pub fn seated() {}\n");

    // A build script's working directory is its package root, so the answer
    // lands beside the manifest the drive named and the hurdle reads it back
    // from a path it composed rather than one it searched for.
    lure.bktu_write(
        "build.rs",
        "fn main() {\n\
         \x20   println!(\"cargo:rerun-if-env-changed=BKCL_SEAT_POSITION\");\n\
         \x20   let said = std::env::var(\"BKCL_SEAT_POSITION\")\n\
         \x20       .unwrap_or_else(|_| \"unset\".to_string());\n\
         \x20   std::fs::write(\"seat-said.txt\", said)\n\
         \x20       .expect(\"the build script writes what it was handed\");\n\
         }\n",
    );
}

/// What the child's build script was handed, read back off the lure.
fn zbktl_seat_said(lure: &bktu_Lure) -> String {
    std::fs::read_to_string(lure.bktu_root().join("seat-said.txt"))
        .expect("the build script ran and wrote what it saw")
}

/// A TREE THAT HOLDS THE KENNEL IS HANDED THE POSITION, AND NO CALLER SPELLS IT.
///
/// This is the whole of what the composition bought. Before it, a door that
/// wanted to build a crate linking the kennel had to compose the reading itself
/// — the election read, the position walked, the variable exported — and a door
/// that did not know the demand existed could not build such a crate at all.
/// The engine was that door, which is why the course record's roster stood
/// spelled twice.
///
/// THE STATED ARM IS PROVEN AGAINST THE LURE'S OWN WALK rather than against the
/// word "set": the composition must hand the child a position measured over the
/// tree the child is being built in, and an ambient one inherited from whatever
/// door launched this suite would satisfy a weaker reading perfectly.
#[test]
fn bktl_a_tree_holding_the_kennels_election_is_handed_the_position() {
    let lure = bktu_Lure::bktu_compose("leash-seat-stated");
    zbktl_seat_crate(&lure);

    // The election names a root the lure actually carries: a position is walked
    // over the election with git's own pathspec grammar, so an election naming
    // nothing in this tree would refuse rather than answer.
    lure.bktu_write(bkcl_leash::BKCL_KENNEL_ELECTION, "src\n");
    lure.bktu_commit("a tree holding the kennel's election and a crate that reads the position");

    let run = bkcl_leash::bkcl_recall(
        lure.bktu_root(),
        &bktre_lured(&lure),
        &lure.bktu_root().join("Cargo.toml"),
        "build",
        ["--offline"],
        &[],
    )
    .expect("the lure is pinned and the tackroom holds its channel");

    assert!(
        run.run.bkcl_landed(),
        "cargo refused the lure, saying: {}",
        run.grievance, //
    );

    let election =
        bkcf_guard::bkcf_election(&lure.bktu_root().join(bkcl_leash::BKCL_KENNEL_ELECTION))
            .expect("the election the lure just committed reads");
    let walked = bkcf_guard::bkcf_seat_position(lure.bktu_root(), &election)
        .expect("the lure's own line touches its elected root");

    assert_eq!(
        zbktl_seat_said(&lure),
        walked,
        "the child was handed the position walked over the tree it was built in", //
    );
}

/// A TREE THAT HOLDS NO KENNEL IS HANDED NOTHING, WHICH IS THE ARM THAT BITES.
///
/// Every door that spawns this composition was itself launched by a door that
/// may hold the variable — the kennelman that runs this very hurdle exports it —
/// so leaving an absent election to mean "inherit" would hand a tree that has
/// never heard of the kennel a position measured over a repository it does not
/// carry, and let it stamp an artifact with one. The removal is what makes the
/// absence an answer rather than a gap.
#[test]
fn bktl_a_tree_holding_no_election_is_handed_no_position() {
    let lure = bktu_Lure::bktu_compose("leash-seat-removed");
    zbktl_seat_crate(&lure);
    lure.bktu_commit("a tree with no kennel in it at all");

    assert!(
        !lure
            .bktu_root()
            .join(bkcl_leash::BKCL_KENNEL_ELECTION)
            .exists(),
        "the control's whole variance is that this tree holds no election", //
    );

    let run = bkcl_leash::bkcl_recall(
        lure.bktu_root(),
        &bktre_lured(&lure),
        &lure.bktu_root().join("Cargo.toml"),
        "build",
        ["--offline"],
        &[],
    )
    .expect("the lure is pinned and the tackroom holds its channel");

    assert!(
        run.run.bkcl_landed(),
        "cargo refused the lure, saying: {}",
        run.grievance, //
    );

    assert_eq!(
        zbktl_seat_said(&lure),
        "unset",
        "the child of a kennel-less tree carries no position, inherited or otherwise", //
    );
}

// eof
