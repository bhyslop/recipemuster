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

//! Each channel hands the command what its enrollment promises, and no more.
//!
//! A channel is how a colophon's command receives its folio, decoded once at the
//! workbench by `buz_exec_lookup`. The passthrough channel is the one that hands
//! over no folio at all and every argument as typed — the channel a door takes
//! when it forwards its arguments to a program of its own. That promise is
//! exactly where a careless decode goes wrong without a sound: an argument
//! carrying a space split in two, an empty argument dropped, the first argument
//! eaten as though it were a folio, and the command still runs.
//!
//! SO THE PLANTED ARGUMENTS ARE THE HARD ONES — a spaced one, an empty one, and
//! one plain — and each channel's drive is read back one argument per line, in
//! order, from a probe that prints what it was given.
//!
//! ALL FOUR CHANNELS RIDE ONE DRIVE. The buz_param1 drive is the positive
//! control: it sees the first argument consumed into the folio, so a probe that
//! printed nothing, or a decode that never ran, could not pass the passthrough
//! assertion by accident.
//!
//! THE EMITTERS READ THE SAME ROLL, and each says what a channel means in words
//! of its own: the listing an operator reads, and the table a session reads. A
//! word fallen back to would lie without failing, so every channel's words are
//! asserted, the folio-less channel's among them.
//!
//! WHAT THE REGISTRY REFUSES is the second hurdle: a channel value it does not
//! declare, the empty one included, and a call of any longer shape, each dying
//! where it stands. The accepted call beside them is the control.
//!
//! OBSERVED FROM OUTSIDE THE DISPATCH, as every hurdle here is.

#![deny(warnings)]

use but::buth_hurdle::buth_Bench;

/// The modules the lookup needs, and no more.
const BUTN_MODULES: &[&str] = &[
    "buy0/buym_yelp.sh",
    "buc0/buc_command.sh",
    "buz0/buz_zipper.sh", //
];

/// Where the probe stands, relative to the seat; the lookup's base directory.
const BUTN_PROBE_DIR: &str = "zorvit";

/// The probe's file, the module every enrollment below names.
const BUTN_PROBE_FILE: &str = "butn_probe.sh";

/// The probe: it prints the folio, the command it was asked for, and each
/// argument on a line of its own, bracketed so an empty one still shows.
const BUTN_PROBE: &str = "#!/bin/bash\n\
                          printf 'folio=[%s]\\n' \"${BUZ_FOLIO}\"\n\
                          printf 'command=[%s]\\n' \"${1}\"\n\
                          shift\n\
                          for z_arg in \"$@\"; do printf 'arg=[%s]\\n' \"${z_arg}\"; done\n";

/// Where the planted tabtargets stand, relative to the seat: what the emitters
/// read a door's name from.
const BUTN_DOORS_DIR: &str = "glimmet";

/// The planted doors, one per channel, by filename.
const BUTN_DOORS: &[&str] = &[
    "butn-t.Through.sh",
    "butn-p.Param.sh",
    "butn-i.Imprint.marf.sh",
    "butn-n.None.sh", //
];

/// The arguments every drive is handed: a spaced one, an empty one, a plain one.
const BUTN_ARGS: &[&str] = &[
    "first word",
    "",
    "third", //
];

/// Enroll the probe once per channel and drive each through the lookup, every
/// drive in an isolation subshell so the lookup's exec ends the subshell rather
/// than the coordinator, its output landing in a file named for the channel. The
/// bench is seated under the name given, each hurdle's its own, since two hurdles
/// running at once would write one seat.
fn zbutn_drive(seat: &str) -> buth_Bench {
    let bench = buth_Bench::buth_seat(
        seat,
        BUTN_MODULES,
        &format!(
            "zbuz_kindle\n\
             shift\n\
             z_root=\"${{BURD_CONFIG_DIR}}/..\"\n\
             chmod +x \"${{z_root}}/{dir}/{file}\"\n\
             buz_tome_seat butn\n\
             buz_group butn- \"The probe's doors\"\n\
             buz_enroll butn-t {file} butn_probe buz_passthrough \"probe, passthrough\"\n\
             buz_enroll butn-p {file} butn_probe buz_param1      \"probe, first argument\"\n\
             buz_enroll butn-i {file} butn_probe buz_imprint     \"probe, filename\"\n\
             buz_enroll butn-n {file} butn_probe buz_none        \"probe, no folio\"\n\
             ( buz_exec_lookup butn-t \"${{z_root}}/{dir}\" \"$@\" ) > \"${{z_root}}/through.txt\"\n\
             ( buz_exec_lookup butn-p \"${{z_root}}/{dir}\" \"$@\" ) > \"${{z_root}}/param.txt\"\n\
             ( buz_exec_lookup butn-i \"${{z_root}}/{dir}\" \"$@\" ) > \"${{z_root}}/imprint.txt\"\n\
             ( buz_exec_lookup butn-n \"${{z_root}}/{dir}\" \"$@\" ) > \"${{z_root}}/none.txt\"\n\
             printf 'folio=[%s]\\n' \"${{BURD_TOKEN_3}}\" > \"${{z_root}}/token.txt\"\n\
             ( buz_emit_roll butn \"${{z_root}}/{doors}\" ) > \"${{z_root}}/roll.txt\" 2>&1\n\
             ( buz_emit_context butn \"${{z_root}}/{doors}\" ) > \"${{z_root}}/context.txt\"\n",
            doors = BUTN_DOORS_DIR,
            dir = BUTN_PROBE_DIR,
            file = BUTN_PROBE_FILE, //
        ),
    );

    let probe_dir = bench.buth_root().join(BUTN_PROBE_DIR);
    std::fs::create_dir_all(&probe_dir).expect("the seat takes a probe directory");
    std::fs::write(probe_dir.join(BUTN_PROBE_FILE), BUTN_PROBE).expect("the seat takes the probe");
    let doors_dir = bench.buth_root().join(BUTN_DOORS_DIR);
    std::fs::create_dir_all(&doors_dir).expect("the seat takes a doors directory");
    for door in BUTN_DOORS {
        std::fs::write(doors_dir.join(door), "#!/bin/bash\n").expect("the seat takes a door");
    }

    bench.buth_drive(BUTN_ARGS).buth_thrived();
    bench
}

#[test]
fn butn_each_channel_hands_the_command_what_it_promises() {
    let bench = zbutn_drive("substrate-channel-decode");

    assert_eq!(
        bench.buth_read("through.txt"),
        "folio=[]\n\
         command=[butn_probe]\n\
         arg=[first word]\n\
         arg=[]\n\
         arg=[third]\n",
        "the passthrough channel hands over no folio and every argument as typed, in order", //
    );

    // THE POSITIVE CONTROL: the same drive over buz_param1 sees the first argument
    // consumed into the folio and the rest handed over behind it.
    assert_eq!(
        bench.buth_read("param.txt"),
        "folio=[first word]\n\
         command=[butn_probe]\n\
         arg=[]\n\
         arg=[third]\n",
        "the buz_param1 channel takes the first argument as its folio", //
    );

    // The buz_imprint channel takes its folio from the tabtarget's name and leaves
    // the arguments alone; the coordinator recorded the token it was handed.
    let token = bench.buth_read("token.txt");
    assert_eq!(
        bench.buth_read("imprint.txt"),
        format!(
            "{}command=[butn_probe]\n\
             arg=[first word]\n\
             arg=[]\n\
             arg=[third]\n",
            token, //
        ),
        "the buz_imprint channel takes the name's third token and passes every argument", //
    );

    assert_eq!(
        bench.buth_read("none.txt"),
        "folio=[]\n\
         command=[butn_probe]\n",
        "the buz_none channel drops every argument", //
    );
}

#[test]
fn butn_each_emitter_says_what_every_channel_takes() {
    let bench = zbutn_drive("substrate-channel-words");

    let roll = bench.buth_read("roll.txt");
    for (door, takes, purpose) in [
        (
            "butn-t.Through.sh",
            "takes its arguments as typed",
            "probe, passthrough",
        ),
        (
            "butn-p.Param.sh",
            "takes one argument",
            "probe, first argument",
        ),
        (
            "butn-i.Imprint.marf.sh",
            "named in the file",
            "probe, filename",
        ),
        ("butn-n.None.sh", "takes nothing", "probe, no folio"), //
    ] {
        let row = format!("{BUTN_DOORS_DIR}/{door}  [{takes}]  {purpose}");
        assert!(
            roll.contains(&row),
            "the listing reads \"{}\":\n{}",
            row,
            roll, //
        );
    }

    let context = bench.buth_read("context.txt");
    for row in [
        "| `butn-t` | Through | buz_passthrough | probe, passthrough |",
        "| `butn-p` | Param | buz_param1 | probe, first argument |",
        "| `butn-i` | Imprint | buz_imprint | probe, filename |",
        "| `butn-n` | None | \u{2014} | probe, no folio |",
        "- **buz_imprint**: ",
        "- **buz_param1**: ",
        "- **buz_passthrough**: ",
        "- **\u{2014}**: ", //
    ] {
        assert!(
            context.contains(row),
            "the table carries \"{}\":\n{}",
            row,
            context, //
        );
    }
}

/// Every call the registry is driven with, each in an isolation subshell: the
/// file its words land in, the call, and what a refusal says - nothing where the
/// call is accepted.
const BUTN_CALLS: &[(&str, &str, Option<&str>)] = &[
    (
        "enroll-accepted",
        "buz_enroll butn-x butn_cli.sh butn_probe buz_none \"probe\"",
        None,
    ),
    (
        "enroll-empty",
        "buz_enroll butn-x butn_cli.sh butn_probe \"\" \"probe\"",
        Some("invalid channel for butn-x: ''"),
    ),
    (
        "enroll-imprint",
        "buz_enroll butn-x butn_cli.sh butn_probe imprint \"probe\"",
        Some("invalid channel for butn-x: 'imprint'"),
    ),
    (
        "enroll-param1",
        "buz_enroll butn-x butn_cli.sh butn_probe param1 \"probe\"",
        Some("invalid channel for butn-x: 'param1'"),
    ),
    (
        "enroll-six",
        "buz_enroll BUTN_X butn-x butn_cli.sh butn_probe buz_none \"probe\"",
        Some("buz_enroll: requires 5 arguments"),
    ),
    (
        "group-accepted",
        "buz_group butn- \"The probe's doors\"",
        None,
    ),
    (
        "group-three",
        "buz_group BUTN_G butn- \"The probe's doors\"",
        Some("buz_group: requires 2 arguments"),
    ),
    (
        "tome-accepted",
        "buz_tome_seat butn",
        None, //
    ),
    (
        "tome-three",
        "buz_tome_seat butn BUTN_ BUTN_",
        Some("buz_tome_seat: requires 1 argument"),
    ),
];

#[test]
fn butn_the_registry_refuses_every_undeclared_shape() {
    let calls: String = BUTN_CALLS
        .iter()
        .map(|(name, call, _)| {
            format!(
                "z_status=0\n\
                 ( {call} ) > \"${{z_root}}/{name}.txt\" 2>&1 || z_status=$?\n\
                 printf '%s\\n' \"${{z_status}}\" > \"${{z_root}}/{name}-status.txt\"\n"
            )
        })
        .collect();
    let bench = buth_Bench::buth_seat(
        "substrate-registry-refusals",
        BUTN_MODULES,
        &format!("zbuz_kindle\nz_root=\"${{BURD_CONFIG_DIR}}/..\"\n{calls}"),
    );
    bench.buth_drive(&[]).buth_thrived();

    for (name, call, refusal) in BUTN_CALLS {
        let said = bench.buth_read(&format!("{name}.txt"));
        let status = bench.buth_read(&format!("{name}-status.txt"));
        assert_eq!(
            status.trim() != "0",
            refusal.is_some(),
            "{} exits {}:\n{}",
            call,
            status.trim(),
            said, //
        );
        assert!(
            said.contains(refusal.unwrap_or("")),
            "{} says why it is refused:\n{}",
            call,
            said, //
        );
    }
}

// eof
