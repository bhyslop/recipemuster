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

//! The whistle's three refusals and rebuilds, proven by driving it.
//!
//! WHY THESE STAND HERE AND NOT IN THE KENNEL'S OWN SUITE. The whistle is the one
//! door that converges unasked, and it is bash: it builds the kennel binary, so a
//! kennel hurdle spawning it would rebuild the artifact its own run is being
//! judged from. The fold's rule — every refusal a door pace proved by hand
//! standing as a hurdle over a lure — cannot reach it for that reason, and hands
//! it to the substrate's suite, which is a different crate and stands outside that
//! circle.
//!
//! WHERE THE DISCIPLINES NOW STAND, and why these hurdles still belong here. The
//! door law and the seat walk moved out of the whistle's bash and into the
//! crate's own build script, so that a bare `cargo build` meets them as surely as
//! a door does and no kit file reaches outside the kit to take them. What the
//! whistle still owns is the fence, the stated pin, and running cargo at all —
//! and every one of those is still only observable by DRIVING it, which is what
//! these hurdles do. What moved is which file holds the refusal, never whether
//! the refusal is proven.
//!
//! THE SEAT CARRIES A STAND-IN KENNEL, AND THAT IS THE POINT RATHER THAN A
//! SHORTCUT. What is under test is the whistle's disciplines and the build
//! script's, and not one of them reads what the crate under it actually is. A seat carrying the real kennel would spend a
//! full compile per hurdle to prove the same three things, and would make a
//! whistle hurdle fail whenever the kennel failed to build, which is the other
//! door's verdict wearing this one's name. So the seat carries the smallest crate
//! that can answer the standing reading: a binary named `bkx` that states the
//! position it was struck at, in the line shape the reading matches. It wears the
//! kennel's names because the whistle resolves them by name; nothing here mints
//! one.
//!
//! TWO VARIABLES ARE OVERRIDDEN IN THE COORDINATOR, and both are the composed
//! seat meeting a door that was written for a real tree. The tools directory is
//! made RELATIVE, because the whistle joins it onto the repository root and the
//! seat declares an absolute one so its dispatch can reach the kit standing
//! outside it — the two readings are both right and only one of them can hold in
//! one variable, so the coordinator holds the dispatch's until the dispatch is
//! done with it and the whistle's afterward. The tackroom is carried IN from the
//! suite's own dispatch, because the fence binds the toolchain homes under a
//! store and a composed station declares none; inheriting the station's is what
//! keeps a hurdle from standing up a toolchain of its own.
//!
//! OBSERVED FROM OUTSIDE THE DISPATCH, as every hurdle here is.

#![deny(warnings)]

use bkk::bktrh_toolchain::bktrh_missing_toolchains;
use bkk::bktu_lure::bktu_Lure;
use but::buts_seat::buts_source;
use std::path::Path;

/// The channel the seat pins, matching the estate's own.
const BUTW_PIN: &str = "1.90.0";

/// The channel the bumped-pin hurdle moves to. A second toolchain must stand for
/// this to be provable at all, which is why the required set names two.
const BUTW_BUMPED: &str = "1.89.0";

/// The stand-in's own compiler line, which is where a channel must be found for
/// the finding to mean the compiler ANSWERED rather than that the channel was
/// merely mentioned.
///
/// THE READING IS SEPARATED FROM THE WRITING deliberately. The channel constant
/// above is written into the seat's pin file; searching the answer for that same
/// bare string would be satisfied by any line that happened to carry it, and the
/// falsification that planted an impossible channel could not tell the two halves
/// apart — it red-lined on the pin being READ, which is a different fact from the
/// compiler having RUN.
const BUTW_COMPILER_SAID: &str = "compiler rustc";

/// The lead-in of the stand-in's own seat line, which is where a position must be
/// found for the finding to mean the BINARY carries it.
///
/// THE READING MOVED WITH THE DISCIPLINE. What stood here were the whistle's
/// three step lines — no binary stands, the seat outran it, it did not rebuild —
/// and each named a decision the bash was making about staleness. That decision
/// is cargo's now, taken over the fingerprint the build script tells it to watch,
/// so a hurdle asserting on those lines would be asserting on a door's narration
/// of a choice it no longer makes. What the estate actually requires is that the
/// artifact carry the position the election names, and that reading is the
/// binary's own answer.
const BUTW_SEAT_SAID: &str = "seat ";

/// The remedy an uncommitted repository is named with. Asserted rather than the
/// exit code alone, because what makes the door law a remedy and not a report is
/// that it names what the reader is to do next.
///
/// IT IS THE IMPERATIVE AND NOT THE ACT'S OWN WORD. That word is governed, and a
/// test spelling it a second time would be a second home for it — so what stands
/// here is the rest of the same sentence, which no reading governs and which the
/// refusal cannot carry without having named the act.
const BUTW_REMEDY: &str = "and drive again";

/// Lay the smallest crate the whistle can build and read a position back out of.
///
/// The binary states its seat in the line shape the standing reading matches — a
/// bracketed context, the word, then the position as the line's last field — so
/// the whistle can ask a standing binary where it was struck and compare.
fn zbutw_stand_in_kennel(lure: &bktu_Lure, channel: &str) {
    lure.bktu_write(
        "Tools/bkk/bk0/Cargo.toml",
        "[package]\n\
         name = \"bkk\"\n\
         version = \"0.0.1\"\n\
         edition = \"2021\"\n\
         build = \"build.rs\"\n\
         \n\
         [[bin]]\n\
         name = \"bkx\"\n\
         path = \"src/main.rs\"\n\
         \n\
         [dependencies]\n",
    );

    lure.bktu_write(
        "Tools/bkk/bk0/Cargo.lock",
        "# This file is automatically @generated by Cargo.\n\
         # It is not intended for manual editing.\n\
         version = 4\n\
         \n\
         [[package]]\n\
         name = \"bkk\"\n\
         version = \"0.0.1\"\n",
    );

    lure.bktu_write(
        "Tools/bkk/bk0/rust-toolchain.toml",
        &format!(
            "[toolchain]\nchannel = \"{}\"\n",
            channel, //
        ),
    );

    // The seat's own election. One root, and the sources stand under it, so a
    // commit touching them moves the position and a commit elsewhere does not —
    // which is the property the staleness hurdle drives.
    lure.bktu_write("Tools/bkk/bk0/bkce_roots.txt", "Tools/bkk/bk0/src\n");

    // THE STAND-IN'S BUILD SCRIPT HOLDS WHAT THE REAL ONE HOLDS: the door law,
    // then the seat walked over the election. Written out here rather than
    // reached, because a lure's crate stands in a composed tree of its own and
    // has no path back into the kit — what is mirrored is the SHAPE, which is
    // what these hurdles drive, and a build that cannot state a position dies
    // here exactly as the real one does.
    lure.bktu_write(
        "Tools/bkk/bk0/build.rs",
        &[
            "fn zbkb_git(args: &[&str]) -> String {\n\
         \x20   let out = std::process::Command::new(\"git\")\n\
         \x20       .args(args)\n\
         \x20       .output()\n\
         \x20       .expect(\"git answers\");\n\
         \x20   assert!(out.status.success(), \"git refused {:?}\", args);\n\
         \x20   String::from_utf8_lossy(&out.stdout).trim().to_string()\n\
         }\n\
         fn main() {\n\
         \x20   println!(\"cargo:rerun-if-changed=bkce_roots.txt\");\n\
         \x20   for named in [\"HEAD\", \"logs/HEAD\"] {\n\
         \x20       let at = zbkb_git(&[\"rev-parse\", \"--git-path\", named]);\n\
         \x20       println!(\"cargo:rerun-if-changed={}\", at);\n\
         \x20   }\n\
         \x20   let repository = zbkb_git(&[\"rev-parse\", \"--show-toplevel\"]);\n\
         \x20   let standing = zbkb_git(&[\"-C\", &repository, \"status\", \"--porcelain\"]);\n\
         \x20   assert!(\n\
         \x20       standing.is_empty(),\n\
         \x20       \"the repository carries uncommitted work, and every build of this crate \
         refuses one so that each artifact maps to a position - ",
            bkk::bkcf_guard::BKCF_REMEDY,
            " it and drive again:\\n{}\",\n\
         \x20       standing\n\
         \x20   );\n\
         \x20   let elected: Vec<String> = std::fs::read_to_string(\"bkce_roots.txt\")\n\
         \x20       .expect(\"the election stands beside this script\")\n\
         \x20       .lines()\n\
         \x20       .map(|line| line.split('#').next().unwrap_or(\"\").trim().to_string())\n\
         \x20       .filter(|line| !line.is_empty())\n\
         \x20       .collect();\n\
         \x20   assert!(!elected.is_empty(), \"an empty election measures nothing\");\n\
         \x20   let mut walk = vec![\n\
         \x20       \"-C\".to_string(), repository, \"log\".to_string(), \"-n\".to_string(),\n\
         \x20       \"1\".to_string(), \"--first-parent\".to_string(),\n\
         \x20       \"--format=%H\".to_string(), \"HEAD\".to_string(), \"--\".to_string(),\n\
         \x20   ];\n\
         \x20   walk.extend(elected);\n\
         \x20   let borrowed: Vec<&str> = walk.iter().map(String::as_str).collect();\n\
         \x20   let seat = zbkb_git(&borrowed);\n\
         \x20   assert!(!seat.is_empty(), \"no commit on this line touches an elected root\");\n\
         \x20   println!(\"cargo:rustc-env=BKB_STAND_IN_SEAT={}\", seat);\n\
         \x20   let rustc = std::env::var(\"RUSTC\").unwrap_or_else(|_| \"rustc\".to_string());\n\
         \x20   let out = std::process::Command::new(rustc)\n\
         \x20       .arg(\"--version\")\n\
         \x20       .output()\n\
         \x20       .expect(\"the compiler answers its own version\");\n\
         \x20   println!(\n\
         \x20       \"cargo:rustc-env=BKB_STAND_IN_COMPILER={}\",\n\
         \x20       String::from_utf8_lossy(&out.stdout).trim()\n\
         \x20   );\n\
         }\n",
        ]
        .concat(),
    );

    lure.bktu_write(
        "Tools/bkk/bk0/src/main.rs",
        "fn main() {\n\
         \x20   println!(\"[INFO] [stand-in] seat {}\", env!(\"BKB_STAND_IN_SEAT\"));\n\
         \x20   println!(\"[INFO] [stand-in] compiler {}\", env!(\"BKB_STAND_IN_COMPILER\"));\n\
         }\n",
    );

    // Cargo's own scratch, kept out of the seat's commits exactly as the tree
    // under test keeps its own out.
    lure.bktu_write("Tools/bkk/.gitignore", "target/\n");
}

/// The coordinator that drives the whistle, in the kindle order its own CLI
/// states.
///
/// THE WHISTLE RUNS IN A CHILD OF THE COORDINATOR, which sources the command
/// module with the dispatch pointer withdrawn: a harness sourcing the substrate
/// for its functions alone, so nothing is kindled there and nothing is locked.
/// What the whistle reads the child assigns in its own script, never over a
/// locked regime: the seat's temp directory, which the coordinator reads from
/// its dispatch file and hands it by argument, the tools directory relative to
/// the seat, where the stand-in kennel stands, and the suite's own tackroom,
/// where the toolchains stand.
fn zbutw_coordinator() -> String {
    let tackroom = bkk::bktri_drive::bktri_suite_tackroom()
        .display()
        .to_string();
    assert!(
        !tackroom.is_empty(),
        "the suite's own dispatch declares no tackroom, so a composed seat has no \
         toolchain store to stand on; drive this suite through its own door", //
    );

    format!(
        "#!/bin/bash\n\
         set -euo pipefail\n\
         source \"${{BURD_BURD_FILE}}\"\n\
         z_child=\"${{BURD_TEMP_DIR}}/bujw-whistle.sh\"\n\
         cat > \"${{z_child}}\" <<'BUTW_CHILD'\n\
         #!/bin/bash\n\
         set -euo pipefail\n\
         BURD_TEMP_DIR=\"$1\"\n\
         BURD_TACKROOM=\"$2\"\n\
         BURC_TOOLS_DIR=Tools\n\
         {sources}\
         buc_context \"bujw\"\n\
         zbkcb_kindle\n\
         zbkcw_kindle\n\
         bkcw_kennel\n\
         BUTW_CHILD\n\
         exec env -u BURD_BURD_FILE bash \"${{z_child}}\" \"${{BURD_TEMP_DIR}}\" '{tackroom}'\n",
        tackroom = tackroom,
        sources = buts_source(&["buy0/buym_yelp.sh", "buc0/buc_command.sh"]) + &zbutw_kit_source(), //
    )
}

/// The kennel's own bash, sourced by absolute path out of the tree the suite was
/// built from.
///
/// EVERY MODULE NAMED HERE STANDS UNDER THE KIT, and the list is the closure line
/// read from the other side: what the whistle sources is what a receiving station
/// must hold, and a parcel carries this kit's files and the substrate's. A line
/// naming a third kit is what killed the bootstrap on every station it landed on,
/// ahead of every refusal it was written to give.
///
/// REACHED BY PATH AND NEVER COPIED, on the same ground the substrate is: what is
/// under test is the whistle standing in this tree, so a copy of it in the seat
/// would be a second thing free to drift from the one the estate runs. The seat
/// carries a stand-in for the CRATE the whistle builds and never for the whistle
/// itself.
fn zbutw_kit_source() -> String {
    let tools = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the crate stands in a kit under a tools directory")
        .to_path_buf();

    let mut said = String::new();
    for module in [
        "bkk/bk0/bkcp_position.sh",
        "bkk/bk0/bkcb_tackroom.sh",
        "bkk/bk0/bkcw_whistle.sh",
    ] {
        let path = tools.join(module);
        assert!(
            path.is_file(),
            "the tree carries no {}",
            path.display(), //
        );
        said.push_str(&format!(
            "source '{}'\n",
            path.display(), //
        ));
    }
    said
}

/// Every required toolchain the station lacks, refused loud rather than skipped.
///
/// A HURDLE NOT ASKED IS A DECLARED NARROWING, never a discovery made at run time,
/// so a station that cannot answer this question is told so and the hurdle fails
/// rather than passing quietly over the thing it exists to prove.
fn zbutw_toolchains_or_die() {
    let missing = bktrh_missing_toolchains();
    assert!(
        missing.is_empty(),
        "the {} lacks {:?}, and proving a bumped pin changes the compiler needs \
         a second toolchain to bump to",
        bkk::bkg_breviary::BKG_BUS_STATION_BASE,
        missing, //
    );
}

#[test]
fn butw_the_whistle_refuses_an_uncommitted_seat_and_names_the_remedy() {
    let lure = bktu_Lure::bktu_compose("substrate-whistle-dirty");
    zbutw_stand_in_kennel(&lure, BUTW_PIN);
    let tabtarget = lure.bktrb_substrate_seat(&zbutw_coordinator());

    // AFTER the seat's own commit, so the tree is dirty for this reason alone.
    lure.bktu_write("stray.rs", "// planted by the hurdle\n");

    let out = lure.bktrb_dispatch(&tabtarget, &[]);
    let mut said = String::from_utf8_lossy(&out.stdout).into_owned();
    said.push_str(&String::from_utf8_lossy(&out.stderr));

    assert_ne!(
        out.status.code(),
        Some(0),
        "the drive stood over an uncommitted seat:\n{}",
        said, //
    );

    // THE REMEDY, NOT MERELY THE REFUSAL. A door that refused without naming the
    // commit would have handed its reader a stop and no way past it, which is the
    // half of the door law that makes it a discipline rather than an obstacle.
    assert!(
        said.contains(BUTW_REMEDY),
        "the refusal names the remedy:\n{}",
        said, //
    );

    // AND NO ARTIFACT REACHED THE SEAT. The refusal is the build script's now, so
    // what it must still guarantee is the thing the door law was ever for: that
    // no binary stands carrying a position its tree does not hold. A refusal that
    // let one through would be a refusal in name only.
    assert!(
        !said.contains(BUTW_SEAT_SAID),
        "no binary stated a seat over the uncommitted tree:\n{}",
        said, //
    );
}

/// The position the election names, walked over the lure's own repository.
///
/// TAKEN BY THE HURDLE AND NOT READ OFF THE DOOR, which is what makes the
/// assertions below a comparison rather than an echo. A hurdle that asked the
/// binary what its seat was and then asked the binary again would agree with
/// itself whatever the election did.
fn zbutw_elected_position(lure: &bktu_Lure) -> String {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(lure.bktu_root())
        .args([
            "log",
            "-n",
            "1",
            "--first-parent",
            "--format=%H",
            "HEAD",
            "--",
            "Tools/bkk/bk0/src",
        ])
        .output()
        .expect("git answers over the lure's repository");

    assert!(
        out.status.success(),
        "git walked the lure's election", //
    );

    let said = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert!(
        !said.is_empty(),
        "the lure's election names something its tree carries", //
    );
    said
}

#[test]
fn butw_the_artifact_carries_the_position_its_election_names() {
    zbutw_toolchains_or_die();

    let lure = bktu_Lure::bktu_compose("substrate-whistle-stale");
    zbutw_stand_in_kennel(&lure, BUTW_PIN);
    let tabtarget = lure.bktrb_substrate_seat(&zbutw_coordinator());

    // FIRST DRIVE: nothing stands, so it builds, and what it builds states the
    // position the election names.
    let first = lure.bktrb_dispatch(&tabtarget, &[]);
    let first_said = zbutw_said(&first);
    assert_eq!(
        first.status.code(),
        Some(0),
        "the first drive stands the kennel up:\n{}",
        first_said, //
    );

    let struck = zbutw_elected_position(&lure);
    assert!(
        first_said.contains(&format!(
            "{}{}",
            BUTW_SEAT_SAID,
            struck, //
        )),
        "the artifact states the position the election names ({}):\n{}",
        struck,
        first_said, //
    );

    // A COMMIT OUTSIDE THE ELECTION MOVES NOTHING. The position is walked over
    // the elected roots and never bare HEAD, so this is the control that says the
    // restamp below is about the ELECTION rather than about any commit at all —
    // and it is a real control, because the build script watches git's own head
    // and therefore RE-RUNS here. What must not move is the answer.
    lure.bktu_write("unelected.txt", "outside every elected root\n");
    lure.bktu_commit("a commit the election does not name");

    let second = lure.bktrb_dispatch(&tabtarget, &[]);
    let second_said = zbutw_said(&second);
    assert_eq!(
        second.status.code(),
        Some(0),
        "{}",
        second_said, //
    );
    assert_eq!(
        zbutw_elected_position(&lure),
        struck,
        "a commit outside the election left the position where it stood", //
    );
    assert!(
        second_said.contains(&format!(
            "{}{}",
            BUTW_SEAT_SAID,
            struck, //
        )),
        "the artifact still states the position it was struck at:\n{}",
        second_said, //
    );

    // A COMMIT INSIDE IT DOES, and the artifact restamps to follow it.
    lure.bktu_write("Tools/bkk/bk0/src/moved.rs", "// an elected root moved\n");
    lure.bktu_commit("touch an elected root");

    let third = lure.bktrb_dispatch(&tabtarget, &[]);
    let third_said = zbutw_said(&third);
    assert_eq!(
        third.status.code(),
        Some(0),
        "{}",
        third_said, //
    );

    let moved = zbutw_elected_position(&lure);
    assert_ne!(
        moved, struck,
        "the commit touching an elected root moved the position", //
    );
    assert!(
        third_said.contains(&format!(
            "{}{}",
            BUTW_SEAT_SAID,
            moved, //
        )),
        "the artifact restamped to the position the election now names ({}):\n{}",
        moved,
        third_said, //
    );
}

#[test]
fn butw_a_bumped_pin_reaches_the_compiler_that_answers() {
    zbutw_toolchains_or_die();

    let lure = bktu_Lure::bktu_compose("substrate-whistle-bump");
    zbutw_stand_in_kennel(&lure, BUTW_PIN);
    let tabtarget = lure.bktrb_substrate_seat(&zbutw_coordinator());

    let first = lure.bktrb_dispatch(&tabtarget, &[]);
    let first_said = zbutw_said(&first);
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}",
        first_said, //
    );
    assert!(
        first_said.contains(&format!(
            "{} {}",
            BUTW_COMPILER_SAID,
            BUTW_PIN, //
        )),
        "the binary reports the compiler the pin asked for:\n{}",
        first_said, //
    );

    // THE PIN MOVES, AND THE ELECTION MOVES WITH IT ONLY BECAUSE THE COMMIT DOES.
    // The pin file stands outside the seat's elected roots on purpose here: what
    // forces the rebuild is the elected source beside it, so this hurdle proves
    // the CHANNEL reached the compiler and never that a pin edit alone rebuilds.
    lure.bktu_write(
        "Tools/bkk/bk0/rust-toolchain.toml",
        &format!(
            "[toolchain]\nchannel = \"{}\"\n",
            BUTW_BUMPED, //
        ),
    );
    lure.bktu_write("Tools/bkk/bk0/src/bumped.rs", "// force the rebuild\n");
    lure.bktu_commit("bump the pin and move an elected root");

    let second = lure.bktrb_dispatch(&tabtarget, &[]);
    let second_said = zbutw_said(&second);
    assert_eq!(
        second.status.code(),
        Some(0),
        "{}",
        second_said, //
    );

    // THE ANSWER, NOT THE REQUEST. A stated pin is only a request; what makes the
    // bump provable is the compiler that actually ran reporting its own version,
    // which no reading of the pin file could show.
    assert!(
        second_said.contains(&format!(
            "{} {}",
            BUTW_COMPILER_SAID,
            BUTW_BUMPED, //
        )),
        "the bumped channel is the compiler that answered:\n{}",
        second_said, //
    );

    // AND THE FIRST CHANNEL IS GONE, which is what parts a bump from an addition.
    // An assertion that only sought the new channel would pass over a binary
    // reporting both, and over one the whistle never rebuilt at all if the old
    // line happened to survive in the same capture.
    assert!(
        !second_said.contains(&format!(
            "{} {}",
            BUTW_COMPILER_SAID,
            BUTW_PIN, //
        )),
        "the compiler the seat pinned before the bump no longer answers:\n{}",
        second_said, //
    );
}

/// The part of the whistle's one step line that a build is announced with, held
/// as the phrase and not the whole sentence so that a rewording of its tail
/// moves nothing here.
const BUTW_BUILD_STEP: &str = "Building the kennel binary where its source has moved";

/// The phrase a planted compile error carries: a made-up token matching no
/// governed word and no family the estate seats.
const BUTW_PLANTED_ERROR: &str = "QUOBW plainly refuses to compile";

/// A COLD BUILD SAYS ITS STEP AND NO PROGRESS. A fresh lure holds no binary, so
/// the first drive compiles the stand-in; the whistle must announce that build
/// with its one step line and must not let cargo's status lines through. The
/// seat line is the control: it proves a binary was built from a lure that held
/// none, so the build was cold.
#[test]
fn butw_quiet_a_cold_build_says_its_step_and_no_progress() {
    zbutw_toolchains_or_die();

    let lure = bktu_Lure::bktu_compose("substrate-whistle-quiet-cold");
    zbutw_stand_in_kennel(&lure, BUTW_PIN);
    let tabtarget = lure.bktrb_substrate_seat(&zbutw_coordinator());

    let out = lure.bktrb_dispatch(&tabtarget, &[]);
    let said = zbutw_said(&out);
    assert_eq!(
        out.status.code(),
        Some(0),
        "the cold drive stands the kennel up:\n{}",
        said, //
    );

    let struck = zbutw_elected_position(&lure);
    assert!(
        said.contains(&format!(
            "{}{}",
            BUTW_SEAT_SAID,
            struck, //
        )),
        "the control: the artifact states the position the election names ({}):\n{}",
        struck,
        said, //
    );

    assert!(
        said.contains(BUTW_BUILD_STEP),
        "the whistle says its step ahead of the build:\n{}",
        said, //
    );

    for line in said.lines() {
        let trimmed = line.trim_start();
        assert!(
            !trimmed.starts_with("Compiling ") && !trimmed.starts_with("Finished "),
            "cargo's progress line reached the output: {}\n{}",
            line,
            said, //
        );
    }
}

/// A FAILING BUILD STILL PRINTS ITS ERRORS. The quiet flag silences progress and
/// never a build's errors, so a planted compile error must reach the output
/// beside the whistle's own refusal, and no binary may state a seat.
#[test]
fn butw_quiet_a_failing_build_still_prints_its_errors() {
    zbutw_toolchains_or_die();

    let lure = bktu_Lure::bktu_compose("substrate-whistle-quiet-failing");
    zbutw_stand_in_kennel(&lure, BUTW_PIN);
    lure.bktu_write(
        "Tools/bkk/bk0/src/main.rs",
        &format!(
            "fn main() {{ compile_error!(\"{}\"); }}\n",
            BUTW_PLANTED_ERROR, //
        ),
    );
    let tabtarget = lure.bktrb_substrate_seat(&zbutw_coordinator());

    let out = lure.bktrb_dispatch(&tabtarget, &[]);
    let said = zbutw_said(&out);
    assert_ne!(
        out.status.code(),
        Some(0),
        "the drive stood over a build that cannot compile:\n{}",
        said, //
    );
    assert!(
        said.contains(&format!("error: {}", BUTW_PLANTED_ERROR)),
        "the compiler's error reached the output:\n{}",
        said, //
    );
    assert!(
        said.contains("The kennel did not build"),
        "the whistle names its own refusal:\n{}",
        said, //
    );
    assert!(
        !said.contains(BUTW_SEAT_SAID),
        "no binary stated a seat over a build that failed:\n{}",
        said, //
    );
}

/// Both of a dispatch's streams as one text.
///
/// The control planted exported at the top of the whistle's drive: a made-up
/// name matching no governed word and no family the estate seats.
const BUTW_CONTROL: &str = "QUOBW_PLANTED";

/// THE WHISTLE HANDS THE KENNEL NO TOOLCHAIN HOME. The fence proves the tackroom
/// and exports nothing, the whistle states both homes on its own cargo build, and
/// the kennel it execs derives them for itself; so a stand-in kennel recording
/// its own environment records neither home. The drive's own homes — which the
/// suite's course inherited from the cargo that launched it — are withdrawn
/// ahead of the whistle, so an absence below is the fence's and nothing earlier's;
/// the planted name the record holds is the control that it read an environment
/// at all.
#[test]
fn butw_the_whistle_execs_the_kennel_holding_no_toolchain_home() {
    zbutw_toolchains_or_die();

    let lure = bktu_Lure::bktu_compose("substrate-whistle-homeless");
    zbutw_stand_in_kennel(&lure, BUTW_PIN);
    let record = lure.bktu_temp().join("stand-in-environment.txt");
    lure.bktu_write(
        "Tools/bkk/bk0/src/main.rs",
        &format!(
            "fn main() {{\n\
             \x20   let mut said = String::new();\n\
             \x20   for (name, _) in std::env::vars_os() {{\n\
             \x20       said.push_str(&name.to_string_lossy());\n\
             \x20       said.push('\\n');\n\
             \x20   }}\n\
             \x20   std::fs::write(\"{}\", said).expect(\"the stand-in writes its environment\");\n\
             \x20   println!(\"[INFO] [stand-in] seat {{}}\", env!(\"BKB_STAND_IN_SEAT\"));\n\
             \x20   println!(\"[INFO] [stand-in] compiler {{}}\", env!(\"BKB_STAND_IN_COMPILER\"));\n\
             }}\n",
            record.display(), //
        ),
    );
    let coordinator = zbutw_coordinator().replace(
        "exec env -u BURD_BURD_FILE ",
        "exec env -u BURD_BURD_FILE -u CARGO_HOME -u RUSTUP_HOME ",
    );
    let tabtarget = lure.bktrb_substrate_seat(&coordinator);

    let out = lure.bktrb_dispatch_stating(
        &tabtarget,
        &[],
        &[(BUTW_CONTROL, std::ffi::OsStr::new("1"))],
    );
    let said = zbutw_said(&out);
    assert_eq!(
        out.status.code(),
        Some(0),
        "the whistle stands the stand-in up and execs it:\n{}",
        said, //
    );

    let names: Vec<String> = std::fs::read_to_string(&record)
        .unwrap_or_else(|err| {
            panic!(
                "the stand-in recorded nothing at {}: {}\n{}",
                record.display(),
                err,
                said, //
            )
        })
        .lines()
        .map(str::to_string)
        .collect();
    assert!(
        names.iter().any(|name| name == BUTW_CONTROL),
        "the control: the reading holds the planted name: {:?}",
        names, //
    );
    for home in ["CARGO_HOME", "RUSTUP_HOME"] {
        assert!(
            !names.iter().any(|name| name == home),
            "the kennel was handed {} by the whistle: {:?}",
            home,
            names, //
        );
    }
}

/// The dispatch merges the coordinator's streams into its record, which is the
/// substrate's own law, so a hurdle seeking a line the door printed seeks it
/// across both rather than on the stream it was written to.
fn zbutw_said(out: &std::process::Output) -> String {
    let mut said = String::from_utf8_lossy(&out.stdout).into_owned();
    said.push_str(&String::from_utf8_lossy(&out.stderr));
    said
}

// eof
