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

//! Hurdles for the toolchain channel: the pin read from a repository's own
//! file, the channel the tackroom holds and whether its compiler answers, and
//! the git and rustup floors.

use crate::bkcl_leash;
use crate::bkco_output::{
    bkco_call,
    BKCO_COLOPHON_REBED,
    BKCO_VERB_REBED, //
};
use crate::bkcrc_channel;
use crate::bktre_resolve::bktre_lured;
use crate::bktrh_toolchain::{
    bktrh_answering,
    bktrh_answering_marked,
    bktrh_missing_toolchains,
    bktrh_toolchain_gutted,
    bktrh_toolchain_laid,
    BKTRH_PLANTED_HOST, //
};
use crate::bktu_lure::{
    bktu_Lure,
    BKTU_REQUIRED_TOOLCHAINS, //
};
use std::path::Path;

#[test]
fn bktrc_the_pin_is_read_from_the_repositorys_own_file() {
    let lure = bktu_Lure::bktu_compose("leash-pin");

    let channel = bkcrc_channel::bkcrc_pin(lure.bktu_root(), lure.bktu_root())
        .expect("the lure carries a pin");

    assert_eq!(channel, "1.90.0");
}

#[test]
fn bktrc_a_bumped_pin_reads_as_the_bumped_channel() {
    let lure = bktu_Lure::bktu_compose("leash-bump");
    lure.bktu_write("rust-toolchain.toml", "[toolchain]\nchannel = \"1.89.0\"\n");
    lure.bktu_commit("bump the pin");

    let channel = bkcrc_channel::bkcrc_pin(lure.bktu_root(), lure.bktu_root())
        .expect("the lure carries a pin");

    // The pin is READ and then STATED at the invocation. This is the reading
    // half; that the stated channel is the one that runs is proven by the
    // binary's own compiler report, which no in-process call can show.
    assert_eq!(channel, "1.89.0");
}

#[test]
fn bktrc_a_repository_with_no_pin_refuses_and_says_why() {
    let lure = bktu_Lure::bktu_compose("leash-unpinned");
    std::fs::remove_file(lure.bktu_root().join("rust-toolchain.toml")).expect("the pin stood");

    let refusal = bkcrc_channel::bkcrc_pin(lure.bktu_root(), lure.bktu_root())
        .expect_err("an unpinned repository refuses");

    assert!(
        refusal.contains("no pin governs"),
        "the refusal names what is missing: {}",
        refusal, //
    );
}

#[test]
fn bktrc_a_pin_naming_no_channel_refuses() {
    let lure = bktu_Lure::bktu_compose("leash-channelless");
    lure.bktu_write(
        "rust-toolchain.toml",
        "[toolchain]\nprofile = \"minimal\"\n",
    );

    let refusal = bkcrc_channel::bkcrc_pin(lure.bktu_root(), lure.bktu_root())
        .expect_err("a channelless pin refuses");

    assert!(
        refusal.contains("names no channel"),
        "the refusal says the file stood but said nothing: {}",
        refusal, //
    );
}

#[test]
fn bktrc_the_station_holds_the_toolchains_the_hurdles_require() {
    // A hurdle's demand, never the kennel's: at runtime the kennel binds whatever
    // pin a collar names and asks nothing more of the station. Proving that a
    // bumped pin changes the compiler is what needs a second toolchain present,
    // and a station without one cannot demonstrate the property at all — so the
    // absence is announced as an absence rather than passing quietly.
    //
    // AND EACH ONE ANSWERS, which rustup's ledger cannot say: it went on listing a
    // channel through a purge that took the compiler's own libraries, and the
    // hurdles met that channel as a compiler aborting mid-suite. So every
    // required channel is put to the leash's own proof, the one each build takes.
    //
    // THE CONVERGE IS A DOOR, never a hand act: the Rebed door,
    // tt/bkw-r.Rebed.sh, lays the pin's channel and every one this list names.
    let missing = bktrh_missing_toolchains();

    let home = bkcrc_channel::bkcrc_rustup_home(&crate::bktri_drive::bktri_suite_tackroom());
    let unanswered: Vec<String> = BKTU_REQUIRED_TOOLCHAINS
        .iter()
        .filter_map(|channel| {
            bkcrc_channel::bkcrc_channel_answers(Path::new(&home), channel, None).err()
        })
        .collect();

    assert!(
        missing.is_empty() && unanswered.is_empty(),
        concat!(
            "the ",
            crate::bkg_breviary::bkg_bus_station_base!(),
            " is missing {:?} of the required toolchains {:?}, and {} of them did not \
             answer:\n  {}\n— the converge is {}",
        ),
        missing,
        BKTU_REQUIRED_TOOLCHAINS,
        unanswered.len(),
        unanswered.join("\n  "),
        bkco_call(None, BKCO_VERB_REBED, None), //
    );
}

#[test]
fn bktrc_a_crate_is_answered_by_the_nearest_pin_above_it() {
    let lure = bktu_Lure::bktu_compose("leash-nearest");
    lure.bktu_write("kit/Cargo.toml", "[package]\nname = \"kit\"\n");
    lure.bktu_commit("a crate under the root, pinned by nobody but the root");

    let crate_dir = lure.bktu_root().join("kit");
    let channel = bkcrc_channel::bkcrc_pin(lure.bktu_root(), &crate_dir)
        .expect("the root's pin answers for a crate that states none");

    assert_eq!(channel, "1.90.0");
}

#[test]
fn bktrc_a_crates_own_pin_beats_the_one_above_it() {
    let lure = bktu_Lure::bktu_compose("leash-nearer");
    lure.bktu_write("kit/Cargo.toml", "[package]\nname = \"kit\"\n");
    lure.bktu_write(
        "kit/rust-toolchain.toml",
        "[toolchain]\nchannel = \"1.89.0\"\n",
    );
    lure.bktu_commit("a crate that states its own channel");

    let crate_dir = lure.bktu_root().join("kit");
    let channel =
        bkcrc_channel::bkcrc_pin(lure.bktu_root(), &crate_dir).expect("the crate's own pin stands");

    // NEAREST WINS, and this is the whole reason the walk is anchored at the
    // crate: a kit that bumps its own pin is answered by the bump rather than by
    // whatever the root happens to say, which is the founding's proven property
    // held one level up.
    assert_eq!(channel, "1.89.0");
}

#[test]
fn bktrc_a_crate_outside_the_repository_refuses_rather_than_walking_out() {
    let holder = bktu_Lure::bktu_compose("leash-bound-holder");
    let outsider = bktu_Lure::bktu_compose("leash-bound-outsider");

    // The outsider carries a pin of its own and stands nowhere under the holder.
    // A walk that watched only for reaching its bound would never meet it, run to
    // the filesystem root, and answer with whichever pin it passed first — a
    // build pinned by the shape of the ground around the tree.
    let refusal = bkcrc_channel::bkcrc_pin(holder.bktu_root(), outsider.bktu_root())
        .expect_err("a crate outside the repository is refused");

    assert!(
        refusal.contains("stands outside the repository"),
        "the refusal names the bound rather than reporting some outside crate's channel: {}",
        refusal, //
    );
}

#[test]
fn bktrc_a_channel_the_tackroom_lacks_refuses_rather_than_downloading() {
    let lure = bktu_Lure::bktu_compose("leash-absent-channel");
    lure.bktu_write("rust-toolchain.toml", "[toolchain]\nchannel = \"1.1.1\"\n");
    lure.bktu_commit("pin a channel no wembrot holds");

    // Driven for real: the refusal stands AHEAD of the spawn, so no cargo runs
    // and nothing is fetched. A channel this old is the point — rustup would
    // happily go and get it, over minutes, saying almost nothing.
    let refusal = bkcl_leash::bkcl_drive(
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
        "the refusal says why it stopped rather than reporting a failed build: {}",
        refusal, //
    );
    assert!(
        refusal.contains(BKCO_COLOPHON_REBED),
        "the refusal names the door that re-lays what is missing: {}",
        refusal, //
    );
}

/// The channel a posed rustup home lays, and the toolchain directory it lays it
/// under: a made-up release, so nothing a hurdle poses could be a station's.
const ZBKTRC_POSED_CHANNEL: &str = "7.7.7";

const ZBKTRC_POSED_TOOLCHAIN: &str = "7.7.7-frabjous-host";

/// THE POSITIVE CONTROL for the refusals below: a toolchain whose compiler
/// answers the pinned release and a host passes the proof, and the host it
/// hands back is the one the planted compiler declared.
///
/// Without it every refusal below could be a proof that refuses everything,
/// and each would still read green.
#[test]
fn bktrc_a_toolchain_whose_compiler_answers_proves_its_channel() {
    let lure = bktu_Lure::bktu_compose("leash-answers");
    let tackroom = lure.bktrh_tackroom("leash-answers");
    let home = bktrh_toolchain_laid(
        &tackroom,
        ZBKTRC_POSED_TOOLCHAIN,
        Some(&bktrh_answering(ZBKTRC_POSED_CHANNEL)),
    );

    let host = bkcrc_channel::bkcrc_channel_answers(&home, ZBKTRC_POSED_CHANNEL, None)
        .expect("a compiler answering the pinned release proves the channel");

    assert_eq!(
        host, BKTRH_PLANTED_HOST,
        "the host is the one the compiler declared", //
    );
}

/// A TOOLCHAIN RUSTUP STILL LISTS WHOSE COMPILER IS GONE refuses naming the door
/// — the storage purge's own shape, which the ledger's answer passed and a build
/// script then met.
#[test]
fn bktrc_a_gutted_toolchain_refuses_naming_the_door() {
    let lure = bktu_Lure::bktu_compose("leash-gutted");
    let tackroom = lure.bktrh_tackroom("leash-gutted");
    let home = bktrh_toolchain_laid(&tackroom, ZBKTRC_POSED_TOOLCHAIN, None);

    let refusal = bkcrc_channel::bkcrc_channel_answers(&home, ZBKTRC_POSED_CHANNEL, None)
        .expect_err("a toolchain whose compiler cannot answer is refused");

    assert!(
        refusal.contains(bkcrc_channel::BKCRC_CONVERGE_SENTENCE),
        "the refusal carries the converge sentence: {}",
        refusal, //
    );
    assert!(
        refusal.contains(BKCO_COLOPHON_REBED),
        "the refusal names the door that re-lays the toolchain: {}",
        refusal, //
    );
}

/// A TOOLCHAIN WHOSE DRIVER LIBRARY IS GONE IS REFUSED WITH NOTHING SPAWNED: the
/// leash reads the library's absence ahead of the compiler, as the whistle does,
/// so a compiler that would abort at load — and raise the station's crash dialog
/// — is never run. Its compiler would answer the pin, and leaves a mark when
/// spawned; the refusal names the door and the mark is never left.
#[test]
fn bktrc_a_toolchain_whose_driver_library_is_gone_refuses_spawning_nothing() {
    let lure = bktu_Lure::bktu_compose("leash-unlibraried");
    let tackroom = lure.bktrh_tackroom("leash-unlibraried");
    let mark = tackroom.join("spawned");
    let home = bktrh_toolchain_gutted(
        &tackroom,
        ZBKTRC_POSED_TOOLCHAIN,
        &bktrh_answering_marked(ZBKTRC_POSED_CHANNEL, &mark),
    );

    let refusal = bkcrc_channel::bkcrc_channel_answers(&home, ZBKTRC_POSED_CHANNEL, None)
        .expect_err("a toolchain without its driver library is refused");

    assert!(
        refusal.contains(bkcrc_channel::BKCRC_CONVERGE_SENTENCE)
            && refusal.contains(BKCO_COLOPHON_REBED),
        "the refusal carries the converge sentence and names the door: {}",
        refusal, //
    );
    assert!(
        !mark.exists(),
        "no compiler was spawned on the way to the refusal", //
    );
}

/// A compiler answering ANOTHER release than the pin refuses naming the door: the
/// proof is the release the compiler names, never the directory it stands in.
#[test]
fn bktrc_a_compiler_answering_another_release_refuses_naming_the_door() {
    let lure = bktu_Lure::bktu_compose("leash-other-release");
    let tackroom = lure.bktrh_tackroom("leash-other-release");
    let home = bktrh_toolchain_laid(
        &tackroom,
        ZBKTRC_POSED_TOOLCHAIN,
        Some(&bktrh_answering("7.7.8")),
    );

    let refusal = bkcrc_channel::bkcrc_channel_answers(&home, ZBKTRC_POSED_CHANNEL, None)
        .expect_err("a compiler answering another release is refused");

    assert!(
        refusal.contains("7.7.8") && refusal.contains(BKCO_COLOPHON_REBED),
        "the refusal names what answered and the door: {}",
        refusal, //
    );
}

/// AN ABSENT CHANNEL REFUSES BEFORE ANYTHING IS SPAWNED. The home lays another
/// channel, whose compiler leaves a mark when it runs, so a proof that reached
/// for any compiler at all — or for a rustup that would fetch the absent one —
/// would leave the mark or be refused for another reason; the refusal is the
/// absence's and the mark is never left.
#[test]
fn bktrc_an_absent_channel_refuses_before_anything_is_spawned() {
    let lure = bktu_Lure::bktu_compose("leash-absent-posed");
    let tackroom = lure.bktrh_tackroom("leash-absent-posed");
    let mark = tackroom.join("spawned");
    let home = bktrh_toolchain_laid(
        &tackroom,
        ZBKTRC_POSED_TOOLCHAIN,
        Some(&format!(
            "#!/bin/sh\n: > '{}'\nprintf 'release: 7.7.7\\nhost: {}\\n'\n",
            mark.display(),
            BKTRH_PLANTED_HOST, //
        )),
    );

    let refusal = bkcrc_channel::bkcrc_channel_answers(&home, "7.7.6", None)
        .expect_err("a channel the home does not lay is refused");

    assert!(
        refusal.contains(BKCO_COLOPHON_REBED),
        "the refusal names the door that lays the channel: {}",
        refusal, //
    );
    assert!(
        !mark.exists(),
        "nothing was spawned on the way to refusing an absent channel", //
    );
}

/// TWO TOOLCHAIN DIRECTORIES ANSWERING ONE CHANNEL ARE AN AMBIGUITY, refused
/// rather than resolved: a pick would be the kennel guessing which store a
/// build stands on.
#[test]
fn bktrc_two_toolchains_answering_one_channel_refuse_rather_than_pick() {
    let lure = bktu_Lure::bktu_compose("leash-ambiguous");
    let tackroom = lure.bktrh_tackroom("leash-ambiguous");
    let answer = bktrh_answering(ZBKTRC_POSED_CHANNEL);
    bktrh_toolchain_laid(&tackroom, ZBKTRC_POSED_TOOLCHAIN, Some(&answer));
    let home = bktrh_toolchain_laid(&tackroom, "7.7.7-galumph-host", Some(&answer));

    let refusal = bkcrc_channel::bkcrc_channel_answers(&home, ZBKTRC_POSED_CHANNEL, None)
        .expect_err("two toolchains answering one channel are refused");

    assert!(
        refusal.contains(ZBKTRC_POSED_TOOLCHAIN) && refusal.contains("7.7.7-galumph-host"),
        "the refusal names both toolchains: {}",
        refusal, //
    );
}

/// A PIN THE ANSWER CANNOT EQUAL is refused rather than guessed at: a named
/// channel and a two-part version resolve to a release only rustup's ledger
/// knows, which is the ledger the proof stopped trusting.
#[test]
fn bktrc_a_channel_no_release_can_equal_refuses() {
    let lure = bktu_Lure::bktu_compose("leash-unequal");
    let tackroom = lure.bktrh_tackroom("leash-unequal");
    let home = bktrh_toolchain_laid(
        &tackroom,
        ZBKTRC_POSED_TOOLCHAIN,
        Some(&bktrh_answering(ZBKTRC_POSED_CHANNEL)),
    );

    for channel in ["stable", "7.7", "7.7.7.7", "7.x.7"] {
        let refusal = bkcrc_channel::bkcrc_channel_answers(&home, channel, None)
            .expect_err("a channel no release can equal is refused");
        assert!(
            refusal.contains(BKCO_COLOPHON_REBED),
            "the refusal of {} names the door: {}",
            channel,
            refusal, //
        );
    }
}

/// THE FLOOR IS A COMPARISON AND NOT A STRING MATCH, read from both sides: a
/// version above it clears, one below refuses, and the floor itself clears.
///
/// The below-the-floor arm is why this is hurdled at all. Every station this
/// kennel runs on holds a git far above the floor, so nothing driven through a
/// door here can ever reach that arm — and the one it cannot reach is the one
/// whose job is to refuse.
#[test]
fn bktrc_a_version_is_read_against_the_floor_from_both_sides() {
    for held in [bkcl_leash::BKCL_GIT_FLOOR, "1.9.0", "2.43.0", "10.0.0"] {
        assert!(
            bkcrc_channel::bkcrc_at_or_above(held, bkcl_leash::BKCL_GIT_FLOOR),
            "{} stands at or above {}",
            held,
            bkcl_leash::BKCL_GIT_FLOOR, //
        );
    }

    for held in ["1.8.4", "1.7.99", "0.9.9"] {
        assert!(
            !bkcrc_channel::bkcrc_at_or_above(held, bkcl_leash::BKCL_GIT_FLOOR),
            "{} stands below {}",
            held,
            bkcl_leash::BKCL_GIT_FLOOR, //
        );
    }
}

/// A STATION'S OWN DECORATION IS TOLERATED, because the floor is a fact about
/// the version and never about who packaged it. Git reports itself with the
/// packager's marks attached on more than one platform this estate runs on, and
/// a comparison that refused those would be refusing the packaging.
#[test]
fn bktrc_a_decorated_version_compares_on_the_numbers_it_carries() {
    for decorated in ["2.43.0.windows.1", "2.39.5", "2.43.0-rc1"] {
        assert!(
            bkcrc_channel::bkcrc_at_or_above(decorated, bkcl_leash::BKCL_GIT_FLOOR),
            "{} carries a version above the floor whatever else it carries",
            decorated, //
        );
    }

    // THE CONTROL: tolerance is not indifference. A decorated version BELOW the
    // floor still refuses, so the assertions above are about the numbers rather
    // than about a comparison that has stopped reading.
    assert!(
        !bkcrc_channel::bkcrc_at_or_above("1.7.0.windows.1", bkcl_leash::BKCL_GIT_FLOOR),
        "decoration does not lift a version over the floor", //
    );
}

/// THE STATION THIS SUITE IS RUNNING ON HOLDS THE PROGRAMS THE KENNEL SPAWNS
/// AND DID NOT BUILD AND DOES NOT PIN, which is the same posture as the
/// required-toolchain hurdle above and is reported the same way: what fails here
/// is the station, and the refusal names what to install.
///
/// GIT IS THE WHOLE ROSTER NOW, and the narrowing is what the kibble regime did
/// rather than a gap. Nextest once stood beside it here, asked what version it
/// was and judged against a constant in the leash; it is now declared by a
/// kibble and reached at its own residence, so the question "does this station
/// hold it" has no answer to give — a station holds no kibble, a TACKROOM does,
/// and the reading is a path test the drive hurdles take
/// (`tests/bktd_drive.rs`). What remains here are the station tools proper,
/// which carry a floor rather than a pin because the station's own packaging
/// supplies them.
#[test]
fn bktrc_the_station_holds_the_programs_the_kennel_spawns() {
    bkcl_leash::bkcl_git_held().expect(concat!(
        "the ",
        crate::bkg_breviary::bkg_bus_station_base!(),
        " holds a git at or above the floor"
    ));
}

/// RUSTUP JOINS THE ROSTER, checked through the fence itself: `bkcrf_fenced`
/// is what every composition already stands on, so a station whose rustup
/// stands below the floor is met at the fence rather than partway into a
/// build.
#[test]
fn bktrc_the_station_holds_a_rustup_the_kennel_trusts() {
    bkcrc_channel::bkcrc_rustup_held(&crate::bktri_drive::bktri_suite_tackroom()).expect(concat!(
        "the ",
        crate::bkg_breviary::bkg_bus_station_base!(),
        " holds a rustup at or above the floor"
    ));
}

/// THE FLOOR IS A COMPARISON AND NOT A STRING MATCH, read from both sides
/// over POSED REPORT STRINGS: posing a rustup on the PATH is not a thing the
/// lure affords, so the comparison is driven directly rather than through a
/// spawn.
#[test]
fn bktrc_a_rustup_report_is_judged_against_the_floor_from_both_sides() {
    for said in [
        "rustup 1.29.1 (d95a37b6a 2026-08-13)",
        "rustup 1.30.0 (abcdef0123 2026-09-01)",
        "rustup 2.0.0 (0000000000 2027-01-01)",
    ] {
        bkcrc_channel::bkcrc_rustup_judged(said, bkcl_leash::BKCL_RUSTUP_FLOOR).unwrap_or_else(
            |err| {
                panic!(
                    "{} stands at or above the floor: {}",
                    said,
                    err, //
                )
            },
        );
    }

    for said in [
        "rustup 1.29.0 (d95a37b6a 2026-08-13)",
        "rustup 1.9.0 (aaaaaaaaaa 2020-01-01)",
        "rustup 0.9.9 (aaaaaaaaaa 2019-01-01)",
    ] {
        let refusal =
            bkcrc_channel::bkcrc_rustup_judged(said, bkcl_leash::BKCL_RUSTUP_FLOOR).unwrap_err();
        assert!(
            refusal.contains("rustup") && refusal.contains(bkcl_leash::BKCL_RUSTUP_FLOOR),
            "the refusal names rustup and the floor: {}",
            refusal, //
        );
    }
}

/// A SHAPE THE READER DOES NOT RECOGNIZE REFUSES, NEVER PASSES — the same
/// posture `bkcrc_host` takes reading rustc's `host: ` line.
#[test]
fn bktrc_an_unrecognized_rustup_report_refuses_naming_rustup() {
    for said in ["", "not rustup at all", "rustc 1.90.0 (abc123 2026-01-01)"] {
        let refusal = bkcrc_channel::bkcrc_rustup_judged(said, bkcl_leash::BKCL_RUSTUP_FLOOR)
            .expect_err(
                "a shape rustup does not give is not one this reading parses a version out of",
            );
        assert!(
            refusal.contains("rustup"),
            "the refusal names rustup rather than guessing: {}",
            refusal, //
        );
    }
}

// eof
