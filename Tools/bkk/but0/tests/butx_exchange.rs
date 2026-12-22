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

//! The dispatch's own fact file, and the two writers that lay a fact down.
//!
//! Ported from the bash bench's `burx-exchange` fixture, seven cases, all seven
//! carried.
//!
//! THE DISPATCH IS THE INTEGRATION TEST, which is the fixture's own founding
//! observation and survives the port intact: nothing here composes a fact file by
//! hand, because the thing worth asserting on is the one a real dispatch wrote on
//! its way to running a coordinator.
//!
//! WHAT MOVED IS WHOSE DISPATCH IT IS. The bash cases inspected the BENCH's own
//! dispatch — the very run that was executing them — so their reach was a
//! directory shared with every other case in the suite, and the multi-writer
//! cases had to pick unique file names to keep out of each other's way. Each
//! hurdle here drives a dispatch of its own into a seat of its own, and asserts
//! on that dispatch's directories, which no other hurdle can see.
//!
//! THE COORDINATOR REPORTS AND THE HURDLE JUDGES. A coordinator that compared
//! two files and printed a verdict would be a harness inside the process tree
//! under test; instead it reports the two paths and this process opens both. The
//! two refusal cases go the other way and raise their death bare, so the status a
//! duplicate write takes is read from outside rather than captured within.

#![deny(warnings)]
// The estate's minted names are lowercase with a prefix, which rust's own
// convention for a type disagrees with. The lib says so once for itself; a test
// file is a crate of its own and says so for itself.
#![allow(non_camel_case_types)]

use but::buth_hurdle::buth_Bench;

/// The modules a fact reading needs.
const BUTX_MODULES: &[&str] = &[
    "buy0/buym_yelp.sh",
    "buc0/buc_command.sh",
    "buf0/buf_fact.sh", //
];

/// The tokens the coordinator reports its directories under.
const BUTX_TEMP: &str = "butx_temp=";
const BUTX_OUTPUT: &str = "butx_output=";

/// The fact file every dispatch lays down, spelled as `buf_fact.sh` spells it.
const BUTX_BURX: &str = "burx.env";

/// The dispatch file beside it, spelled as `buf_fact.sh` spells it.
const BUTX_BURD: &str = "burd.env";

/// Where the coordinator keeps the exchange file as it stood while it ran,
/// before the dispatch appended the completion.
const BUTX_INITIAL: &str = "butx_initial.env";

/// A coordinator prelude reporting the two directories a fact is dual-written to.
const BUTX_REPORT: &str = "printf 'butx_temp=%s\\n'   \"${BURD_TEMP_DIR}\"\n\
                           printf 'butx_output=%s\\n' \"${BURD_OUTPUT_DIR}\"\n";

/// What the coordinator said its temp and output directories were.
struct butx_Where {
    temp: String,
    output: String,
}

/// Drive a coordinator that reports its directories and then does the given work.
///
/// THE BENCH IS HANDED BACK AND NOT MERELY USED, and that is load-bearing rather
/// than stylistic: a seat is removed when it is dropped, so a helper that
/// composed one, drove it, and returned only what the shell SAID would delete
/// every file the hurdle is about before the hurdle could open one. It cost this
/// fixture a whole red drive to find, and it could only ever have been found
/// here — every hurdle before this one read the door's words and nothing else,
/// so none of them cared whether the seat outlived the drive.
fn butx_drive(name: &str, work: &str) -> (buth_Bench, but::buth_hurdle::buth_Said, butx_Where) {
    let bench = buth_Bench::buth_seat(
        name,
        BUTX_MODULES,
        &format!(
            "{report}{work}",
            report = BUTX_REPORT,
            work = work, //
        ),
    );
    let said = bench.buth_drive(&[]);

    let where_ = butx_Where {
        temp: butx_after(&said.buth_text, BUTX_TEMP),
        output: butx_after(&said.buth_text, BUTX_OUTPUT),
    };

    (bench, said, where_)
}

/// The rest of the line following a reported token.
///
/// THE STREAMS ARE MERGED AND THE TRANSCRIPT CARRIES PATHS OF ITS OWN, so a
/// reading is taken from the line the coordinator's own token opens and never by
/// hunting for something path-shaped.
fn butx_after(text: &str, token: &str) -> String {
    let at = text.find(token).unwrap_or_else(|| {
        panic!(
            "the coordinator never reported {}:\n{}",
            token,
            text, //
        )
    });
    let rest = &text[at + token.len()..];
    rest.lines()
        .next()
        .unwrap_or_else(|| {
            panic!(
                "{} opened an empty line",
                token, //
            )
        })
        .trim_end()
        .to_string()
}

/// Read a file the dispatch wrote, naming it when it is not there.
fn butx_read(dir: &str, name: &str) -> String {
    let path = std::path::Path::new(dir).join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!(
            "no {} stands: {}",
            path.display(),
            err, //
        )
    })
}

#[test]
fn butx_the_fact_file_is_dual_written_with_matching_content() {
    // TWO SEATS, ONE CONTENT. The temp copy dies with the dispatch and the output
    // copy outlives it to become the next dispatch's `previous`, so a writer that
    // laid down only one would leave either this run or the next one blind — and
    // a writer that laid down two that DISAGREED would be worse than either.
    let (_seat, said, at) = butx_drive("substrate-burx-dual", "");
    said.buth_thrived();

    let temp = butx_read(&at.temp, BUTX_BURX);
    let output = butx_read(&at.output, BUTX_BURX);
    assert_eq!(
        temp,
        output,
        "the dual write disagreed between {} and {}",
        at.temp,
        at.output, //
    );
}

#[test]
fn butx_the_fact_file_is_sourceable_and_carries_every_initial_field() {
    // THE EXCHANGE FILE IS THE RUN'S LIFECYCLE ALONE, read through the estate's
    // one regime reader: the start pair while the coordinator runs, the
    // completion pair appended after it, and nothing else either time. The
    // run's other facts stand in the dispatch file beside it.
    let (_seat, said, at) = butx_drive(
        "substrate-burx-fields",
        &format!(
            "cp \"${{BURD_TEMP_DIR}}/{}\" \"${{BURD_TEMP_DIR}}/{}\"\n",
            BUTX_BURX,
            BUTX_INITIAL, //
        ),
    );
    said.buth_thrived();

    let read = |name: &str| {
        brp::brprc_catena::brprc_read(&std::path::Path::new(&at.temp).join(name)).unwrap_or_else(
            |err| {
                panic!(
                    "{}",
                    err, //
                )
            },
        )
    };
    let initial = read(BUTX_INITIAL);
    assert_eq!(
        initial.brprc_keys(),
        vec!["BURX_PID", "BURX_BEGAN_AT"],
        "the exchange file at the coordinator's start", //
    );
    for field in ["BURX_PID", "BURX_BEGAN_AT"] {
        assert!(
            initial.brprc_scalar(field).is_some_and(|v| !v.is_empty()),
            "{} stands in the exchange file with no value",
            field, //
        );
    }
    let completed = read(BUTX_BURX);
    assert_eq!(
        completed.brprc_keys(),
        vec![
            "BURX_PID",
            "BURX_BEGAN_AT",
            "BURX_EXIT_STATUS",
            "BURX_ENDED_AT"
        ],
        "the exchange file once the run has ended", //
    );
    assert_eq!(completed.brprc_scalar("BURX_EXIT_STATUS"), Some("0"));

    // BURD_LABEL IS DECLARED THOUGH IT IS EMPTY, no label having been handed:
    // a reader matching a run by its label finds the empty it was promised
    // rather than an absence. Missing and empty are different facts.
    let burd = read(BUTX_BURD);
    assert_eq!(
        burd.brprc_scalar("BURD_LABEL"),
        Some(""),
        "the dispatch file declares the label", //
    );
}

#[test]
fn butx_the_fact_file_is_refused_a_second_time() {
    // RAISED BARE, so the refusal's own status is this process's to read. A fact
    // file is written once per dispatch by construction; a writer that silently
    // overwrote would let a later caller replace the record of the run in
    // progress.
    let (_seat, said, _) = butx_drive(
        "substrate-burx-preexist",
        "buf_write_fact_single \"${BUF_burx_env}\" \"duplicate-write\"\n",
    );
    // THE REFUSAL NAMES ITSELF, and this hurdle asserts that rather than a bare
    // death, on the lesson the BURE fixture taught earlier in this pace: a case
    // satisfied by any non-zero exit is satisfied by a death on the way to its
    // subject just as readily as by the refusal it means to read.
    said.buth_died()
        .buth_carries("buf_write_fact_single")
        .buth_carries("preexists");
}

#[test]
fn butx_the_beginning_stamp_carries_nanosecond_precision() {
    let (_seat, said, at) = butx_drive("substrate-burx-stamp", "");
    said.buth_thrived();
    let burx = butx_read(&at.temp, BUTX_BURX);
    let stamp = butx_assignment(&burx, "BURX_BEGAN_AT");

    // YYYYMMDD-HHMMSS.NNNNNNNNN, checked shape-first so the failure says which
    // part is wrong rather than that a regular expression did not match.
    let (date, rest) = stamp.split_once('-').unwrap_or_else(|| {
        panic!(
            "no date separator in {:?}",
            stamp, //
        )
    });
    let (clock, nanos) = rest.split_once('.').unwrap_or_else(|| {
        panic!(
            "no fractional separator in {:?}",
            stamp, //
        )
    });

    for (part, width, what) in [
        (date, 8, "date"),
        (clock, 6, "clock"),
        (nanos, 9, "nanoseconds"),
    ] {
        assert_eq!(
            part.len(),
            width,
            "the {} of {:?} is not {} wide",
            what,
            stamp,
            width, //
        );
        assert!(
            part.chars().all(|c| c.is_ascii_digit()),
            "the {} of {:?} is not all digits",
            what,
            stamp, //
        );
    }
}

#[test]
fn butx_a_multi_fact_is_dual_written_with_its_content() {
    let (_seat, said, at) = butx_drive(
        "substrate-burx-multi-dual",
        "buf_write_fact_multi \"butx_multi_a\" \"probe\" \"alpha\"\n",
    );
    said.buth_thrived();

    let temp = butx_read(&at.temp, "butx_multi_a.probe");
    let output = butx_read(&at.output, "butx_multi_a.probe");
    assert_eq!(
        temp, output,
        "the multi writer's dual write disagreed", //
    );
    assert_eq!(
        temp.trim_end(),
        "alpha",
        "the multi writer laid down content it was not given: {:?}",
        temp, //
    );
}

#[test]
fn butx_a_multi_fact_is_refused_a_second_time() {
    // THE FIRST WRITE MUST SUCCEED FOR THE SECOND'S REFUSAL TO MEAN ANYTHING,
    // which is why both stand in one coordinator: a hurdle whose first write had
    // failed would see the second refused too, and would read that as the
    // property under test.
    let (_seat, said, _) = butx_drive(
        "substrate-burx-multi-preexist",
        "buf_write_fact_multi \"butx_multi_b\" \"probe\" \"first\"\n\
         buf_write_fact_multi \"butx_multi_b\" \"probe\" \"second\"\n",
    );
    said.buth_died()
        .buth_carries("buf_write_fact_multi")
        .buth_carries("preexists");
}

#[test]
fn butx_a_multi_fact_may_be_empty_because_presence_is_the_fact() {
    // A FACT WHOSE WHOLE CONTENT IS THAT IT EXISTS. The writer must not treat an
    // empty value as nothing to write, because the file's presence is what a
    // later reader is asking about.
    let (_seat, said, at) = butx_drive(
        "substrate-burx-multi-empty",
        "buf_write_fact_multi \"butx_multi_c\" \"${BUF_EXT_ALIAS}\" \"\"\n",
    );
    said.buth_thrived();

    let name = "butx_multi_c.buf_ext_alias";
    for dir in [&at.temp, &at.output] {
        assert!(
            std::path::Path::new(dir).join(name).is_file(),
            "no {} stands under {}",
            name,
            dir, //
        );
    }
}

/// The value a shell assignment line carries, with any surrounding quotes taken off.
fn butx_assignment(body: &str, name: &str) -> String {
    let prefix = format!(
        "{}=",
        name, //
    );
    let line = body
        .lines()
        .find(|line| line.trim_start().starts_with(&prefix))
        .unwrap_or_else(|| {
            panic!(
                "no {} line in the fact file:\n{}",
                name,
                body, //
            )
        });

    line.trim_start()[prefix.len()..]
        .trim()
        .trim_matches('"')
        .to_string()
}
// eof
