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

//! The converge's composition hurdles.
//!
//! They compose a collar in hand, on the launch seam's own reasoning: what is
//! under test is what the kennel SPELLS and DERIVES from a collar's
//! declarations, both of them pure functions of the collar. The act itself —
//! a build that lands and an install that moves a file — is proven over a lure by
//! a hurdle that spawns the door, because neither can be observed without a real
//! artifact.

use super::bkce_election::bkce_Geography;
use super::bkch_heel::{
    bkch_compose,
    bkch_profile_dir,
    bkch_struck,
    bkch_yard, //
};
use super::bkcre_resolve::bkcre_Collar;
use super::bkcrn_environed::bkcrn_python_at;
use super::bktre_resolve::bktre_lured;
use super::bktu_lure::bktu_Lure;
use crate::bktrn_environed::bktrn_python_seated;
use brp::brprc_catena::brprc_admit;
use std::path::{
    Path,
    PathBuf, //
};

/// The seat every composition below is joined from. A collar's manifest is a path
/// reference joined from the repository root, so the root has to be something;
/// this is the something, and nothing reads it off a disk.
const ZBKTH_SEAT: &str = "/seat";

/// An app collar whose residence is NOT where cargo leaves the artifact, AND
/// whose binary wears a different name there — the shipped binary's shape at
/// both ends, and the case an install that leaned on the build's side effect
/// would silently get wrong twice over.
const ZBKTH_ELSEWHERE: &str = "\
BKRR_COLLAR=\"app-lure\"
BKRR_KIND=\"bknre_app\"
BKRR_MANIFEST=\"Tools/lure/Cargo.toml\"
BKRR_TARGET=\"lure\"
BKRR_FEATURES=\"alpha beta\"
BKRR_PROFILE=\"release\"
BKRR_SPEND=\"bknre_reader\"
BKRR_TAMED_CRATES=\"\"
BKRR_FERAL_CRATES=\"bknre_tamed\"
BKRR_MUZZLE=\".\"
BKRR_EXERGUE=\"bknre_unstruck\"
BKRR_RESIDENCE=\"Tools/bin\"
BKRR_BYNAME=\"lurex\"
";

/// An app collar whose residence IS cargo's own output directory — the shape a
/// crate takes when it is already built where it is meant to stand, so the
/// install has nothing to move and must say so rather than reporting an act it
/// did not perform.
const ZBKTH_SEATED: &str = "\
BKRR_COLLAR=\"app-lure\"
BKRR_KIND=\"bknre_app\"
BKRR_MANIFEST=\"Tools/lure/Cargo.toml\"
BKRR_TARGET=\"lure\"
BKRR_FEATURES=\"\"
BKRR_PROFILE=\"release\"
BKRR_SPEND=\"bknre_reader\"
BKRR_TAMED_CRATES=\"\"
BKRR_FERAL_CRATES=\"bknre_tamed\"
BKRR_MUZZLE=\".\"
BKRR_EXERGUE=\"bknre_unstruck\"
BKRR_RESIDENCE=\"Tools/lure/target/release\"
BKRR_BYNAME=\"lure\"
";

/// A suite collar, which this door does not serve.
const ZBKTH_SUITE: &str = "\
BKRR_COLLAR=\"suite-lure\"
BKRR_KIND=\"bknre_suite\"
BKRR_MANIFEST=\"Tools/lure/Cargo.toml\"
BKRR_TARGET=\"bknre_manifest\"
BKRR_FEATURES=\"\"
BKRR_PROFILE=\"test\"
BKRR_SPEND=\"bknre_reader\"
BKRR_TAMED_CRATES=\"\"
BKRR_FERAL_CRATES=\"bknre_tamed\"
BKRR_MUZZLE=\".\"
BKRR_EXERGUE=\"bknre_unstruck\"
BKRR_RUNNER=\"bknre_cargo\"
BKRR_TONGUE=\"bknre_harness\"
";

/// Compose a collar without touching a disk.
fn zbkth_collar(name: &str, text: &str) -> bkcre_Collar {
    bkcre_Collar {
        name: name.to_string(),
        instance: PathBuf::from(name),
        regime: brprc_admit(text, "composed").expect("the collar stands inside the subset"),
        measure: crate::bkcrm_measure::bkcrm_Measure::Elected(vec!["Tools/lure/src".to_string()]),
    }
}

/// CARGO'S PROFILE-TO-DIRECTORY RULE, held at every arm. The two that do not
/// name their own directory are the whole of what a derivation can get wrong, and
/// a mapping that returned the profile verbatim would pass on `release` alone.
#[test]
fn bkth_a_profile_names_the_directory_cargo_gives_it() {
    assert_eq!(
        bkch_profile_dir("dev"),
        "debug",
        "dev builds into debug", //
    );
    assert_eq!(
        bkch_profile_dir("test"),
        "debug",
        "test builds into debug", //
    );
    assert_eq!(
        bkch_profile_dir("release"),
        "release",
        "release names its own", //
    );
    assert_eq!(
        bkch_profile_dir("bench"),
        "release",
        "bench names release", //
    );
    assert_eq!(
        bkch_profile_dir("thorough"),
        "thorough",
        "a custom profile takes its own name, which is the general case the two \
         above are exceptions to", //
    );
}

/// THE STRUCK PATH IS THE MANIFEST'S OWN TARGET ROOT, the profile's directory
/// and the collar's target — never the repository's root target directory, which
/// is a different crate's output at every collar the roster carries.
#[test]
fn bkth_the_struck_path_is_rooted_at_the_manifest() {
    let struck = bkch_struck(
        Path::new(ZBKTH_SEAT),
        &zbkth_collar("app-lure", ZBKTH_ELSEWHERE),
    );

    assert_eq!(
        struck,
        PathBuf::from("/seat/Tools/lure/target/release/lure"),
        "cargo's own layout, rooted where the manifest stands", //
    );
}

/// THE DECLARED SHAPE IS SPELLED AND NOTHING IS INFERRED. An artifact built at
/// some other profile or feature set than the collar declares is one the
/// election cannot speak for.
#[test]
fn bkth_the_collars_declared_shape_is_what_is_spelled() {
    let converge = bkch_compose(
        Path::new(ZBKTH_SEAT),
        &bkce_Geography::Undispatched,
        &zbkth_collar("app-lure", ZBKTH_ELSEWHERE),
    )
    .expect("an app collar is what this door serves");

    assert_eq!(
        converge.verb, "build",
        "the converge builds", //
    );
    assert_eq!(
        converge.bkch_spelling(),
        "build --profile release --features alpha beta",
        "every declared field spelled, and none invented", //
    );

    // AN EMPTY FIELD IS A DECLARATION AND SPELLS NOTHING, which is the case the
    // roster carries at nearly every collar.
    let bare = bkch_compose(
        Path::new(ZBKTH_SEAT),
        &bkce_Geography::Undispatched,
        &zbkth_collar("app-lure", ZBKTH_SEATED),
    )
    .expect("an app collar is what this door serves");

    assert_eq!(
        bare.bkch_spelling(),
        "build --profile release",
        "an empty feature set spells no flag: {}",
        bare.bkch_spelling(), //
    );
}

/// THE TWO SEATINGS ARE TOLD APART, and this is the reading the install branches
/// on. A collar whose residence is cargo's own output directory has nothing to
/// move; one whose residence stands elsewhere does, and a door that could not
/// tell them apart would either copy a file onto itself or skip the install that
/// the shipped binary depends on.
#[test]
fn bkth_a_residence_away_from_the_output_is_told_from_one_at_it() {
    let elsewhere = bkch_compose(
        Path::new(ZBKTH_SEAT),
        &bkce_Geography::Undispatched,
        &zbkth_collar("app-lure", ZBKTH_ELSEWHERE),
    )
    .expect("an app collar is what this door serves");

    assert_eq!(
        elsewhere.residence,
        PathBuf::from("/seat/Tools/bin/lurex"),
        "the residence is the collar's, joined with the name its binary WEARS there — never the \
         target cargo built, which is a different declaration and differs here on purpose", //
    );
    assert_eq!(
        elsewhere.struck,
        PathBuf::from("/seat/Tools/lure/target/release/lure"),
        "and what cargo struck keeps the target's name: the converge is a rename as well as a \
         move, which is the whole reason the two fields are two", //
    );
    assert!(
        !elsewhere.bkch_seated(),
        "the artifact does not already stand at this collar's residence", //
    );

    let seated = bkch_compose(
        Path::new(ZBKTH_SEAT),
        &bkce_Geography::Undispatched,
        &zbkth_collar("app-lure", ZBKTH_SEATED),
    )
    .expect("an app collar is what this door serves");

    assert_eq!(
        seated.struck, seated.residence,
        "this collar's residence IS where cargo leaves the artifact", //
    );
    assert!(
        seated.bkch_seated(),
        "and the door reads it as already seated: {} against {}",
        seated.struck.display(),
        seated.residence.display(), //
    );
}

/// A SUITE IS NEVER CONVERGED, and the refusal names why rather than reporting a
/// missing field. A suite declares no residence, so a door that tried anyway
/// would fail on the absence and say something true about a field instead of
/// something true about the act.
#[test]
fn bkth_a_suite_collar_refuses_the_converge() {
    let refusal = bkch_compose(
        Path::new(ZBKTH_SEAT),
        &bkce_Geography::Undispatched,
        &zbkth_collar("suite-lure", ZBKTH_SUITE),
    )
    .expect_err("a suite is never converged");

    assert!(
        refusal.contains("suite-lure"),
        "the refusal names the collar: {}",
        refusal, //
    );
    assert!(
        refusal.contains("residence"),
        "and says what a suite has not got: {}",
        refusal, //
    );
}

/// HEEL WRITES THE SEAT'S OWN RESIDENCE AND REFUSES A TARGET INSIDE THE DELIVERED
/// ROOT. A linked worktree's build never lands on a delivered tree, whatever any position
/// says: the delivered root is the borrow candidate EVERY linked worktree reads,
/// so a binary written there is written into all of their elections at once.
///
/// THE ORDINARY DISPATCHED CASE IS THE FIRST ASSERTION, and it is the one that
/// says the guard is a guard rather than a bar: a seat whose work tree stands
/// apart from the delivered root converges exactly as it always did, and the
/// install target is the join onto the WORK tree.
#[test]
fn bkth_a_dispatched_converge_writes_the_work_tree_and_refuses_the_delivered_root() {
    let composed = bkch_compose(
        Path::new(ZBKTH_SEAT),
        &bkce_Geography::Dispatched(PathBuf::from("/delivered")),
        &zbkth_collar("app-lure", ZBKTH_ELSEWHERE),
    )
    .expect("a linked worktree apart from the delivered root converges");

    assert_eq!(
        composed.residence,
        PathBuf::from("/seat/Tools/bin/lurex"),
        "the install target joins onto the work tree the door entered, never onto the delivered \
         root", //
    );

    // THE DELIVERED ROOT CONTAINING THE WORK TREE IS THE REFUSAL, and it is the
    // shape a misplaced worktree actually takes: one added inside its own main
    // checkout, so the delivered root stands above the tree the door entered.
    let refusal = bkch_compose(
        Path::new(ZBKTH_SEAT),
        &bkce_Geography::Dispatched(PathBuf::from("/seat/Tools")),
        &zbkth_collar("app-lure", ZBKTH_ELSEWHERE),
    )
    .expect_err("a target inside the delivered root is refused");

    assert!(
        refusal.contains("/seat/Tools/bin/lurex"),
        "the refusal names the target it would have written: {}",
        refusal, //
    );
    assert!(
        refusal.contains("/seat/Tools"),
        "the refusal names the delivered root that contains it: {}",
        refusal, //
    );

    // THE ROOT ITSELF IS INSIDE ITSELF, which is the worst case rather than an
    // edge one: a delivered root that is the residence directory outright.
    assert!(
        bkch_compose(
            Path::new(ZBKTH_SEAT),
            &bkce_Geography::Dispatched(PathBuf::from("/seat/Tools/bin/lurex")),
            &zbkth_collar("app-lure", ZBKTH_ELSEWHERE),
        )
        .is_err(),
        "a delivered root that IS the target contains it", //
    );

    // A SIBLING WHOSE NAME IS A PREFIX IS NOT CONTAINMENT. `/seat/Tools/bi` is
    // not above `/seat/Tools/bin`, and a guard comparing spelled text rather
    // than path components would refuse this one — which would make every seat
    // whose delivered root shared an opening with its work tree unable to
    // converge at all.
    assert!(
        bkch_compose(
            Path::new(ZBKTH_SEAT),
            &bkce_Geography::Dispatched(PathBuf::from("/seat/Tools/bi")),
            &zbkth_collar("app-lure", ZBKTH_ELSEWHERE),
        )
        .is_ok(),
        "the control: a path that merely shares an opening with the target contains nothing", //
    );

    // AND SELF-GEOGRAPHY REACHES NO GUARD AT ALL, there being no delivered root
    // to stand inside of. Without this the assertions above could be cleared by
    // a guard that had begun refusing the ordinary case too.
    assert!(
        bkch_compose(
            Path::new(ZBKTH_SEAT),
            &bkce_Geography::Undispatched,
            &zbkth_collar("app-lure", ZBKTH_ELSEWHERE),
        )
        .is_ok(),
        "the control: a main worktree has no delivered root, so nothing is asked", //
    );
}

/// Two heels of one posed root, driven at once, take the checkout's yard in
/// turn: the second says its one line and waits, and both converge green.
///
/// THE PROJECT IS ONE WHOSE LOCK IS ALREADY SATISFIED, seated and installed
/// before either heel starts, so neither converge reaches past the station and
/// what is under test is the ordering alone. Both converge the SAME environment
/// under the same loosebox — the shape two heels of one collar in one checkout
/// take — and the yard is taken exactly as the door takes it, ahead of the
/// converge and held through it.
///
/// THE FIRST HEEL HOLDS THE YARD UNTIL THE SECOND HAS SAID IT IS WAITING, so the
/// wait is observed rather than raced for: a yard that took no lock would let
/// the second heel through without a word, and the first would wait out its
/// bound and fail here, naming that.
#[test]
fn bkth_two_heels_of_one_root_take_the_yard_in_turn_and_both_converge() {
    use std::sync::{
        mpsc,
        Mutex, //
    };
    use std::time::Duration;

    let seated = bktrn_python_seated("heel-two-at-once", ">=3.12", "", "");
    let loosebox = seated.lure.bktu_loosebox().to_path_buf();
    let order: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

    let converge = || {
        bkcrn_python_at(
            seated.lure.bktu_root(),
            &bktre_lured(&seated.lure),
            &seated.collar,
            &seated.seat,
        )
    };

    let first = bkch_yard(&loosebox, |at| {
        panic!(
            "the first heel met a held yard at {}",
            at.display(), //
        )
    })
    .unwrap_or_else(|err| {
        panic!(
            "the first heel could not take the yard: {}",
            err, //
        )
    });

    let (said, heard) = mpsc::channel::<PathBuf>();

    std::thread::scope(|scope| {
        let second = scope.spawn(|| {
            let yard = bkch_yard(&loosebox, |at| {
                let _ = said.send(at.to_path_buf());
            })
            .unwrap_or_else(|err| {
                panic!(
                    "the second heel could not take the yard: {}",
                    err, //
                )
            });
            order
                .lock()
                .expect("the order reads")
                .push("second took the yard");
            let environed = converge();
            yard.bkch_release();
            environed
        });

        let line = heard.recv_timeout(Duration::from_secs(30));
        assert!(
            line.is_ok(),
            "the second heel said nothing while the first held the yard, so it was not made to \
             wait", //
        );
        assert_eq!(
            line.expect("the line was said"),
            loosebox.join(super::bkch_heel::BKCH_HEEL_HELD),
            "the waiting line named some other file than the yard's", //
        );

        converge().unwrap_or_else(|err| {
            panic!(
                "the first heel's converge refused: {}",
                err, //
            )
        });
        order
            .lock()
            .expect("the order reads")
            .push("first converged");
        first.bkch_release();

        second
            .join()
            .expect("the second heel ran to its end")
            .unwrap_or_else(|err| {
                panic!(
                    "the second heel's converge refused: {}",
                    err, //
                )
            });
    });

    assert_eq!(
        *order.lock().expect("the order reads"),
        vec!["first converged", "second took the yard"],
        "the second heel took the yard before the first had finished converging", //
    );
}

/// The cadence the slow build below is attended at — short, so a hurdle can wait
/// out several of them — and how long its build script sleeps past it.
const ZBKTH_SLOW_CADENCE: std::time::Duration = std::time::Duration::from_millis(100);

const ZBKTH_SLOW_SLEEP_MS: u64 = 1500;

/// A SLOW BUILD SPEAKS HEARTBEATS ALONE AT THE CADENCE between its launch mark
/// and its verdict.
///
/// IN-PROCESS, AND THAT IS WHAT MAKES THE CADENCE A HURDLE'S TO CHOOSE. The
/// door's cadence is ten seconds, which no hurdle should wait out; the build
/// road takes the voice as a value, so this one hands it a voice attended at a
/// tenth of a second and speaking onto a console this hurdle holds, rather than
/// onto the stdout every hurdle thread shares.
///
/// THE PLANT IS A BUILD SCRIPT THAT SLEEPS, so the child is genuinely silent past
/// many cadences — cargo says nothing while a build script runs — and the
/// heartbeat has a silence of the child's own to answer, as well as the quiet
/// console's.
#[test]
fn bkth_a_slow_build_speaks_heartbeats_alone_at_the_cadence() {
    use super::bkch_heel::zbkch_voiced_build;
    use super::bkcrg_cargo::bkcrg_Cargo;
    use std::cell::RefCell;
    use std::rc::Rc;

    let lure = bktu_Lure::bktu_compose("heel-slow-build");
    lure.bktu_write(".gitignore", "target/\n");
    lure.bktu_write(
        "Tools/dawdle/Cargo.toml",
        "[package]\nname = \"dawdle\"\nversion = \"0.0.1\"\nedition = \"2021\"\n",
    );
    lure.bktu_write(
        "Tools/dawdle/Cargo.lock",
        "version = 4\n\n[[package]]\nname = \"dawdle\"\nversion = \"0.0.1\"\n",
    );
    lure.bktu_write("Tools/dawdle/src/main.rs", "fn main() {}\n");
    lure.bktu_write(
        "Tools/dawdle/build.rs",
        &format!(
            "fn main() {{\n    std::thread::sleep(std::time::Duration::from_millis({}));\n}}\n",
            ZBKTH_SLOW_SLEEP_MS, //
        ),
    );
    lure.bktu_commit("plant a crate whose build script sleeps past the cadence");

    let heard: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let console = {
        let heard = Rc::clone(&heard);
        Box::new(move |line: &str| heard.borrow_mut().push(line.to_string()))
    };

    let voice = bkcrg_Cargo::zbkcrg_build_with(None, None, ZBKTH_SLOW_CADENCE, console);
    let manifest = lure.bktu_root().join("Tools/dawdle/Cargo.toml");

    let (run, built) = zbkch_voiced_build(
        voice,
        lure.bktu_root(),
        &bktre_lured(&lure),
        &manifest,
        &[],
        &[],
    )
    .expect("the build road reaches cargo");

    let spoken = heard.borrow().clone();

    assert!(
        built,
        "the slow build lands: {} {:?}",
        run.spelling,
        spoken, //
    );
    assert!(
        spoken
            .first()
            .is_some_and(|line| line.starts_with("launching: ")),
        "the console opens on the launch mark: {:?}",
        spoken, //
    );
    assert!(
        spoken
            .last()
            .is_some_and(|line| line.starts_with("green: ")),
        "the console closes on the verdict: {:?}",
        spoken, //
    );

    let between = &spoken[1..spoken.len() - 1];
    assert!(
        between.iter().all(|line| line.starts_with("  · ")),
        "between the launch mark and the verdict the console carries heartbeats alone: {:?}",
        spoken, //
    );

    // AT THE CADENCE: a sleep of fifteen cadences cannot pass under fewer than a
    // handful of marks, and a voice that marked only once — keyed on something
    // other than the console's own silence — would fall short of it.
    assert!(
        between.len() >= 5,
        "a build silent for {}ms at a {}ms cadence carries a heartbeat per cadence: {:?}",
        ZBKTH_SLOW_SLEEP_MS,
        ZBKTH_SLOW_CADENCE.as_millis(),
        spoken, //
    );
}

// eof
