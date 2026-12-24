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

//! Hurdles for the whistle's provisioning: rebed laying the channels the hurdles
//! demand, and the finder that names an absent rustup or cargo before anything is
//! asked of either.

use crate::bkcl_leash::BKCL_RUSTUP_DIR;
use crate::bkco_output::BKCO_COLOPHON_REBED;
use crate::bkg_breviary::bkg_bus_station_base;
use crate::bktrh_toolchain::{
    bktrh_answering,
    bktrh_answering_its_channel,
    bktrh_answering_marked,
    bktrh_path_rustupless,
    bktrh_toolchain_gutted,
    bktrh_toolchain_laid, //
    BKTRH_PLANTED_HOST,
};
use crate::bktu_lure::bktu_Lure;
use crate::bktw_whistle::{
    zbktw_auto_install_off,
    zbktw_seat, //
    ZBKTW_COORDINATOR_HEAD,
    ZBKTW_POSED_CHANNEL,
    ZBKTW_POSED_TOOLCHAIN,
    ZBKTW_POSED_TOOLS,
};
use std::path::{
    Path,
    PathBuf, //
};

/// The second channel a door seat's posed hurdles demand beside the pin, and
/// the declaration naming both, written where rebed reads the hurdles' own: the
/// pin listed first and again, as the estate's declaration lists it, so the
/// door is proven to lay it once.
const ZBKTRV_POSED_SECOND: &str = "7.7.9";

const ZBKTRV_POSED_DECLARATION: &str =
    "pub const BKTU_REQUIRED_TOOLCHAINS: &[&str] = &[\"7.7.7\", \"7.7.9\"];\n";

/// The two bash halves a door seat drives: rebed's toolchain half, and the
/// converge every door of the whistle takes.
#[derive(Clone, Copy)]
enum zbktrv_Half {
    Rebed,
    Converge,
}

impl zbktrv_Half {
    /// The bash function the half is, called by name in the seat's child.
    fn zbktrv_call(self) -> &'static str {
        match self {
            zbktrv_Half::Rebed => "zbkcw_rebed_toolchains",
            zbktrv_Half::Converge => "zbkcw_converge",
        }
    }
}

/// The coordinator body driving one of the door's bash halves over a posed kit
/// pin — `half`, the toolchain half of rebed or the converge every door takes,
/// the rest being the binary's.
///
/// THE HALF RUNS IN A CHILD OF THE COORDINATOR, whose opening is the coordinator's
/// own with the dispatch pointer withdrawn, so nothing is kindled there from a
/// dispatch and nothing is locked. The child is a harness sourcing the kit for its
/// functions alone, so what it reads it assigns in its own script: the tackroom
/// and the temp directory the coordinator hands it by argument, and the posed
/// tools directory, never assigned over the locked config regime.
fn zbktrv_door_body(half: zbktrv_Half) -> String {
    format!(
        "z_child=\"${{BURD_TEMP_DIR}}/bktw-rebed.sh\"\n\
         cat > \"${{z_child}}\" <<'BKTW_CHILD'\n\
         #!/bin/bash\n\
         BURD_TACKROOM=\"$1\"\n\
         BURD_TEMP_DIR=\"$2\"\n\
         BURC_TOOLS_DIR={posed}\n\
         {head}\
         zbkcw_kindle\n\
         {call}\n\
         BKTW_CHILD\n\
         exec env -u BURD_BURD_FILE bash \"${{z_child}}\" \"${{BURD_TACKROOM}}\" \"${{BURD_TEMP_DIR}}\"\n",
        head = ZBKTW_COORDINATOR_HEAD.trim_start_matches("#!/bin/bash\n"),
        posed = ZBKTW_POSED_TOOLS,
        call = half.zbktrv_call(), //
    )
}

/// Lay a door seat driving `half`: the posed tackroom holding a gutted
/// toolchain for the pin's channel, a posed kit pin naming it, the hurdles'
/// posed declaration where `declared` asks for one, and a rustup of the
/// hurdle's own ahead on the path whose install lays a toolchain whose compiler
/// runs `compiler`.
fn zbktrv_door_seat(
    name: &str,
    declared: bool,
    compiler: &str,
    half: zbktrv_Half,
) -> (bktu_Lure, PathBuf, PathBuf, std::ffi::OsString, PathBuf) {
    let lure = bktu_Lure::bktu_compose(name);
    lure.bktu_write(
        &format!(
            "{}/bkk/bk0/rust-toolchain.toml",
            ZBKTW_POSED_TOOLS, //
        ),
        &format!(
            "[toolchain]\nchannel = \"{}\"\n",
            ZBKTW_POSED_CHANNEL, //
        ),
    );
    if declared {
        lure.bktu_write(
            &format!(
                "{}/bkk/bk0/src/bktu_lure.rs",
                ZBKTW_POSED_TOOLS, //
            ),
            ZBKTRV_POSED_DECLARATION,
        );
    }
    let (tabtarget, tackroom) = zbktw_seat(&lure, name, &zbktrv_door_body(half));
    bktrh_toolchain_laid(&tackroom, ZBKTW_POSED_TOOLCHAIN, None);
    let (path, record) = lure.bktrh_rustup_shimmed(name, compiler);
    (lure, tabtarget, tackroom, path, record)
}

/// What the planted rustup recorded, each line split into the home it was
/// handed — resolved, since the fence composes it through the seat's root — and
/// the arguments it was asked.
fn zbktrv_asked(record: &Path) -> Vec<(PathBuf, String)> {
    std::fs::read_to_string(record)
        .unwrap_or_default()
        .lines()
        .map(|line| {
            let (home, asked) = line.split_once(" toolchain ").unwrap_or_else(|| {
                panic!(
                    "the planted rustup writes home and arguments: {}",
                    line, //
                )
            });
            (
                Path::new(home)
                    .canonicalize()
                    .unwrap_or_else(|_| PathBuf::from(home)),
                format!(
                    "toolchain {}",
                    asked, //
                ),
            )
        })
        .collect()
}

/// THE DOOR'S SEQUENCE: the fence stood on, then for the pin's channel and
/// again for the other channel the hurdles demand — the pin's named twice in
/// the declaration and laid once — the channel uninstalled and then installed
/// at the minimal profile with clippy and rustfmt, every act asked of the posed
/// tackroom's rustup home, and each channel's own proof read off a planted
/// compiler answering as itself, its success said by channel.
#[test]
fn bktrv_rebed_lays_the_pin_and_every_channel_the_hurdles_demand() {
    let (lure, tabtarget, tackroom, path, record) = zbktrv_door_seat(
        "rebed-sequence",
        true,
        &bktrh_answering_its_channel(),
        zbktrv_Half::Rebed,
    );

    let out = lure.bktrb_dispatch_stating(
        &tabtarget,
        &[],
        &[("PATH", path.as_os_str()), zbktw_auto_install_off()],
    );
    let said = String::from_utf8_lossy(&out.stdout);
    let told = String::from_utf8_lossy(&out.stderr);

    assert_eq!(
        out.status.code(),
        Some(0),
        "the door lays every channel and each proof passes: {}",
        said, //
    );

    let home = tackroom
        .join("rustup")
        .canonicalize()
        .expect("the posed tackroom's rustup home stands");
    let laid = |channel: &str| {
        vec![
            (
                home.clone(),
                format!(
                    "toolchain uninstall {}",
                    channel, //
                ),
            ),
            (
                home.clone(),
                format!(
                    "toolchain install {} --profile minimal --component clippy --component rustfmt \
                     --no-self-update",
                    channel, //
                ),
            ),
        ]
    };
    let mut wanted = laid(ZBKTW_POSED_CHANNEL);
    wanted.extend(laid(ZBKTRV_POSED_SECOND));

    assert_eq!(
        zbktrv_asked(&record),
        wanted,
        "the door lays the pin and then the other demanded channel, once each, under the \
         tackroom's rustup home: {}",
        said, //
    );

    for channel in [ZBKTW_POSED_CHANNEL, ZBKTRV_POSED_SECOND] {
        let line = format!(
            "The tackroom's {} is laid again, and its compiler answers",
            channel, //
        );
        assert!(
            said.contains(&line) || told.contains(&line),
            "the door says each channel answers: {}\n{}",
            said,
            told, //
        );
    }
}

/// REBED LAYS ONLY WHAT DOES NOT ANSWER, which is what makes it safe to drive at
/// any time. The pin's channel stands whole and answers; the other demanded
/// channel stands gutted, its compiler present and its driver library gone, and
/// that compiler leaves a mark when spawned. The door asks rustup nothing of the
/// pin's channel, uninstalls and installs the gutted one alone, and never spawns
/// the gutted compiler on the way to deciding so.
#[test]
fn bktrv_rebed_relays_only_the_channel_that_does_not_answer() {
    let (lure, tabtarget, tackroom, path, record) = zbktrv_door_seat(
        "rebed-only-unanswering",
        true,
        &bktrh_answering_its_channel(),
        zbktrv_Half::Rebed,
    );
    bktrh_toolchain_laid(
        &tackroom,
        ZBKTW_POSED_TOOLCHAIN,
        Some(&bktrh_answering(ZBKTW_POSED_CHANNEL)),
    );
    let mark = tackroom.join("spawned");
    bktrh_toolchain_gutted(
        &tackroom,
        &format!(
            "{}-{}",
            ZBKTRV_POSED_SECOND,
            BKTRH_PLANTED_HOST, //
        ),
        &bktrh_answering_marked(ZBKTRV_POSED_SECOND, &mark),
    );

    let out = lure.bktrb_dispatch_stating(
        &tabtarget,
        &[],
        &[("PATH", path.as_os_str()), zbktw_auto_install_off()],
    );
    let said = String::from_utf8_lossy(&out.stdout);
    let told = String::from_utf8_lossy(&out.stderr);

    assert_eq!(
        out.status.code(),
        Some(0),
        "the door lays what does not answer and ends green: {}\n{}",
        said,
        told, //
    );

    let asked: Vec<String> = zbktrv_asked(&record)
        .into_iter()
        .map(|(_, asked)| asked)
        .collect();
    assert_eq!(
        asked,
        vec![
            format!(
                "toolchain uninstall {}",
                ZBKTRV_POSED_SECOND, //
            ),
            format!(
                "toolchain install {} --profile minimal --component clippy --component rustfmt \
                 --no-self-update",
                ZBKTRV_POSED_SECOND, //
            ),
        ],
        "rustup was asked of the gutted channel alone: {}\n{}",
        said,
        told, //
    );
    assert!(
        !mark.exists(),
        "the gutted compiler was never spawned: {}\n{}",
        said,
        told, //
    );
}

/// THE ARMED NEGATIVE: the same drive, its planted install answering another
/// release, and the door's own proof refuses naming the door — after the pin's
/// install, and before the second channel is touched.
#[test]
fn bktrv_rebed_refuses_where_the_laid_compiler_answers_another_release() {
    let (lure, tabtarget, _tackroom, path, record) = zbktrv_door_seat(
        "rebed-other-release",
        true,
        &bktrh_answering("7.7.8"),
        zbktrv_Half::Rebed,
    );

    let out = lure.bktrb_dispatch_stating(
        &tabtarget,
        &[],
        &[("PATH", path.as_os_str()), zbktw_auto_install_off()],
    );
    let said = String::from_utf8_lossy(&out.stdout);

    assert_ne!(
        out.status.code(),
        Some(0),
        "a laid compiler answering another release is refused: {}",
        said, //
    );
    assert!(
        said.contains("7.7.8") && said.contains(BKCO_COLOPHON_REBED),
        "the refusal names what answered and the door: {}",
        said, //
    );
    assert_eq!(
        zbktrv_asked(&record).len(),
        2,
        "the refusal came after the pin's install: {}",
        said, //
    );
}

/// A KIT WHOSE HURDLES' DECLARATION CANNOT BE READ IS REFUSED BEFORE ANYTHING
/// IS TAKEN DOWN. A door that re-laid the pin alone on that ground would call a
/// tackroom whole that the hurdles then found short, so it asks rustup nothing
/// and names the declaration it could not read.
#[test]
fn bktrv_rebed_refuses_an_unread_demand_before_it_uninstalls_anything() {
    let (lure, tabtarget, _tackroom, path, record) = zbktrv_door_seat(
        "rebed-undeclared",
        false,
        &bktrh_answering_its_channel(),
        zbktrv_Half::Rebed,
    );

    let out = lure.bktrb_dispatch_stating(
        &tabtarget,
        &[],
        &[("PATH", path.as_os_str()), zbktw_auto_install_off()],
    );
    let said = String::from_utf8_lossy(&out.stdout);

    assert_ne!(
        out.status.code(),
        Some(0),
        "an unread demand is refused: {}",
        said, //
    );
    assert!(
        said.contains("BKTU_REQUIRED_TOOLCHAINS"),
        "the refusal names the declaration it could not read: {}",
        said, //
    );
    assert!(
        zbktrv_asked(&record).is_empty(),
        "rustup was asked nothing: {}",
        said, //
    );
}

/// What a finder seat's coordinator says once the finder has answered and the
/// cargo it found has run.
const ZBKTRV_FOUND: &str = "the finder answered and the coordinator went on";

/// What every refusal of the finder carries: the tail of the handbook's path
/// as the refusal composes it beneath the tools directory, and the heading of
/// the section that says what to lay.
const ZBKTRV_HANDBOOK_TAIL: &str = "bkk/HANDBOOK.md";

const ZBKTRV_HANDBOOK_SECTION: &str = concat!(
    "What the kennel asks of the ",
    bkg_bus_station_base!(), //
);

/// What no refusal of the finder may carry on either stream: a shell's own
/// words for a program it could not find.
const ZBKTRV_RAW_ERRORS: &[&str] = &["command not found", "No such file or directory"];

/// The coordinator body driving the finder as a door does: refuse where it
/// finds nothing, then take the cargo it found and run it.
fn zbktrv_finder_body() -> String {
    format!(
        "bkcb_rustup_or_die\n\
         z_cargo=$(bkcb_cargo_capture) || buc_die_now \"the finder answered and its capture did not\"\n\
         \"${{z_cargo}}\" --version\n\
         echo \"{}\"\n",
        ZBKTRV_FOUND, //
    )
}

/// A program body that leaves `mark` when spawned and answers nothing.
fn zbktrv_marked(mark: &Path) -> String {
    format!(
        "#!/bin/sh\n: > '{}'\nexit 0\n",
        mark.display(), //
    )
}

/// A path composed of `ahead`, in order, then this station's own path with
/// every directory holding a rustup dropped.
fn zbktrv_path(ahead: &[&Path]) -> std::ffi::OsString {
    let mut elements: Vec<PathBuf> = ahead.iter().map(|dir| dir.to_path_buf()).collect();
    elements.extend(bktrh_path_rustupless());
    std::env::join_paths(elements).expect("a composed path element carries no separator")
}

/// The finder's refusal, as every arm reads it: non-zero, naming the handbook's
/// path and section on one of its streams, and carrying no raw shell error on
/// either.
fn zbktrv_refused_by_name(out: &std::process::Output) {
    let said = String::from_utf8_lossy(&out.stdout);
    let told = String::from_utf8_lossy(&out.stderr);
    assert_ne!(
        out.status.code(),
        Some(0),
        "the finder refused: {}\n{}",
        said,
        told, //
    );
    assert!(
        (said.contains(ZBKTRV_HANDBOOK_TAIL) && said.contains(ZBKTRV_HANDBOOK_SECTION))
            || (told.contains(ZBKTRV_HANDBOOK_TAIL) && told.contains(ZBKTRV_HANDBOOK_SECTION)),
        "the refusal names the handbook and its section: {}\n{}",
        said,
        told, //
    );
    for raw in ZBKTRV_RAW_ERRORS {
        assert!(
            !said.contains(raw) && !told.contains(raw),
            "the refusal carries a raw shell error '{}': {}\n{}",
            raw,
            said,
            told, //
        );
    }
}

/// THE FINDER REFUSES A PATH OFFERING NO RUSTUP, behind its positive control.
/// The control: a rustup of the hurdle's own with a cargo beside it, ahead of
/// the station's path with every rustup dropped, passes the find, and the cargo
/// beside it is the one run, leaving its mark. The arm: the same seat, the same
/// path without the planted rustup and with a cargo of the hurdle's own standing
/// on it, refuses naming the handbook and spawns that cargo never.
#[test]
fn bktrv_the_finder_refuses_a_path_offering_no_rustup_behind_its_control() {
    let lure = bktu_Lure::bktu_compose("finder-no-rustup");
    let (tabtarget, tackroom) = zbktw_seat(&lure, "finder-no-rustup", &zbktrv_finder_body());

    let found_mark = tackroom.join("found-cargo-spawned");
    let beside = lure.bktri_programs(
        "finder-beside",
        &[
            ("rustup", "#!/bin/sh\nexit 3\n"),
            ("cargo", &zbktrv_marked(&found_mark)),
        ],
    );
    let out = lure.bktrb_dispatch_stating(
        &tabtarget,
        &[],
        &[
            ("PATH", zbktrv_path(&[&beside]).as_os_str()),
            zbktw_auto_install_off(),
        ],
    );
    let said = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "the control: a rustup with its cargo beside it passes the find: {}\n{}",
        said,
        String::from_utf8_lossy(&out.stderr), //
    );
    assert!(
        said.contains(ZBKTRV_FOUND) && found_mark.exists(),
        "the control: the cargo beside the found rustup ran: {}",
        said, //
    );

    let stray_mark = tackroom.join("stray-cargo-spawned");
    let stray = lure.bktri_programs("finder-stray", &[("cargo", &zbktrv_marked(&stray_mark))]);
    let out = lure.bktrb_dispatch_stating(
        &tabtarget,
        &[],
        &[
            ("PATH", zbktrv_path(&[&stray]).as_os_str()),
            zbktw_auto_install_off(),
        ],
    );
    zbktrv_refused_by_name(&out);
    assert!(
        !stray_mark.exists() && !String::from_utf8_lossy(&out.stdout).contains(ZBKTRV_FOUND),
        "nothing ran past the refusal: {}",
        String::from_utf8_lossy(&out.stdout), //
    );
}

/// THE FINDER REFUSES A RUSTUP WITH NO CARGO BESIDE IT, and never takes a cargo
/// standing apart. A rustup of the hurdle's own stands alone in its directory,
/// and a cargo of the hurdle's own stands later on the path and leaves a mark
/// when spawned: the find refuses naming the handbook, and the mark is never
/// left.
#[test]
fn bktrv_the_finder_refuses_a_rustup_with_no_cargo_beside_it_spawning_none_later() {
    let lure = bktu_Lure::bktu_compose("finder-no-cargo");
    let (tabtarget, tackroom) = zbktw_seat(&lure, "finder-no-cargo", &zbktrv_finder_body());

    let alone = lure.bktri_programs("finder-alone", &[("rustup", "#!/bin/sh\nexit 3\n")]);
    let later_mark = tackroom.join("later-cargo-spawned");
    let later = lure.bktri_programs("finder-later", &[("cargo", &zbktrv_marked(&later_mark))]);
    let out = lure.bktrb_dispatch_stating(
        &tabtarget,
        &[],
        &[
            ("PATH", zbktrv_path(&[&alone, &later]).as_os_str()),
            zbktw_auto_install_off(),
        ],
    );

    zbktrv_refused_by_name(&out);
    assert!(
        !later_mark.exists(),
        "a cargo standing apart from the found rustup was spawned: {}",
        String::from_utf8_lossy(&out.stdout), //
    );
}

/// A DOOR'S OWN CONVERGE REFUSES BEFORE ANY CARGO IS SPAWNED where the path
/// offers no rustup. The converge every door of the whistle takes is driven
/// over a posed kit pin, with a cargo of the hurdle's own on the path leaving a
/// mark when spawned and no rustup anywhere on it: the converge refuses naming
/// the handbook, and the mark is never left.
#[test]
fn bktrv_a_doors_converge_with_no_rustup_refuses_spawning_no_cargo() {
    let (lure, tabtarget, tackroom, _path, _record) = zbktrv_door_seat(
        "converge-no-rustup",
        true,
        &bktrh_answering_its_channel(),
        zbktrv_Half::Converge,
    );
    let mark = tackroom.join("cargo-spawned");
    let stray = lure.bktri_programs("converge-stray", &[("cargo", &zbktrv_marked(&mark))]);

    let out = lure.bktrb_dispatch_stating(
        &tabtarget,
        &[],
        &[
            ("PATH", zbktrv_path(&[&stray]).as_os_str()),
            zbktw_auto_install_off(),
        ],
    );

    zbktrv_refused_by_name(&out);
    assert!(
        !mark.exists(),
        "a cargo was spawned on the way to the refusal: {}",
        String::from_utf8_lossy(&out.stdout), //
    );
}

/// REBED'S TOOLCHAIN HALF REFUSES WITH NO RUSTUP ON THE PATH, AND ASKS NOTHING.
/// The pin's channel stands gutted in the posed tackroom, so a half that reached
/// its proofs would lay it; with no rustup on the path the half refuses naming
/// the handbook, the planted rustup off the path is asked nothing, and the
/// gutted toolchain stands where it stood.
#[test]
fn bktrv_rebeds_toolchain_half_with_no_rustup_refuses_asking_nothing() {
    let (lure, tabtarget, tackroom, _path, record) = zbktrv_door_seat(
        "rebed-no-rustup",
        true,
        &bktrh_answering_its_channel(),
        zbktrv_Half::Rebed,
    );
    let gutted = tackroom
        .join(BKCL_RUSTUP_DIR)
        .join("toolchains")
        .join(ZBKTW_POSED_TOOLCHAIN);
    assert!(
        gutted.is_dir(),
        "the seat lays the pin's channel gutted at {}",
        gutted.display(), //
    );

    let out = lure.bktrb_dispatch_stating(
        &tabtarget,
        &[],
        &[
            ("PATH", zbktrv_path(&[]).as_os_str()),
            zbktw_auto_install_off(),
        ],
    );

    zbktrv_refused_by_name(&out);
    assert!(
        zbktrv_asked(&record).is_empty(),
        "rustup was asked something: {}",
        String::from_utf8_lossy(&out.stdout), //
    );
    assert!(
        gutted.is_dir() && !String::from_utf8_lossy(&out.stdout).contains("Uninstalling"),
        "the half reached a channel past its refusal: {}",
        String::from_utf8_lossy(&out.stdout), //
    );
}

// eof
