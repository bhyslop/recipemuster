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

//! The voice's hurdles.
//!
//! They read the verdict: how a run that did not finish is told from one that
//! did, on the console and in the record, and how a skipped case is named
//! without being counted. Each is driven over a composed tally or a stream of
//! captured lines rather than over a live runner, since a verdict is a function
//! of what was heard and never of who said it.

use super::bkcro_tongue::{
    BKCRO_TONGUE_HARNESS,
    BKCRO_TONGUE_PASSFAIL, //
};

/// A tally of forty cases heard passing and none failing, the count the 261004
/// close saw printed over a runner that never finished.
fn zbktv_forty_passed() -> super::bkcro_tongue::bkcro_Tally {
    super::bkcro_tongue::bkcro_Tally {
        ran: 40,
        passed: 40,
        failed: Vec::new(),
        skipped: Vec::new(),
    }
}

/// Whether a verdict prints a passing count in the shape a finished run's does.
fn zbktv_counts_a_pass(verdict: &str) -> bool {
    verdict.contains(" ran, ") && verdict.contains(" passed")
}

#[test]
fn bktv_a_runner_that_died_is_named_with_its_exit_and_no_pass_is_counted() {
    use super::bkcv_voice::zbkcv_verdict;

    let tally = zbktv_forty_passed();

    let died = zbkcv_verdict(&tally, Some(101), None, Some("/seat/hist.txt"));
    assert!(
        died.starts_with("RED"),
        "a runner that died is red: {}",
        died, //
    );
    assert!(
        died.contains("exit 101"),
        "the verdict names the exit: {}",
        died, //
    );
    assert!(
        !zbktv_counts_a_pass(&died),
        "no pass is counted over a runner that did not finish: {}",
        died, //
    );
    assert!(
        died.contains("/seat/hist.txt"),
        "the verdict sends its reader to the depth: {}",
        died, //
    );

    let taken = zbkcv_verdict(&tally, None, None, None);
    assert!(
        taken.starts_with("RED"),
        "a runner a signal took is red: {}",
        taken, //
    );
    assert!(
        taken.contains("signal"),
        "the verdict says a signal took it: {}",
        taken, //
    );
    assert!(
        !zbktv_counts_a_pass(&taken),
        "no pass is counted over it: {}",
        taken, //
    );

    // THE CONTROL: the same forty over a runner that finished green are counted,
    // so the absence above is the shape's and not the counts having gone silent.
    assert_eq!(
        zbkcv_verdict(&tally, Some(0), None, None),
        "green: 40 ran, 40 passed, 0 failed",
        "a finished runner's counts are printed", //
    );
}

#[test]
fn bktv_a_stream_cut_short_says_so_and_counts_no_pass() {
    use super::bkcv_voice::zbkcv_verdict;

    // THE CHILD EXITED CLEANLY, and the verdict is still red: what it said past
    // the cut reached neither the counts nor the record, so a green here would
    // rest on a run nobody heard whole.
    let cut = zbkcv_verdict(
        &zbktv_forty_passed(),
        Some(0),
        Some("planted break"),
        Some("/seat/hist.txt"),
    );
    assert!(
        cut.starts_with("RED"),
        "a cut stream is red: {}",
        cut, //
    );
    assert!(
        cut.contains("cut") && cut.contains("planted break"),
        "the verdict says the stream was cut and why: {}",
        cut, //
    );
    assert!(
        !zbktv_counts_a_pass(&cut),
        "no pass is counted over a cut stream: {}",
        cut, //
    );
}

#[test]
fn bktv_the_record_holds_the_verdict_of_a_run_that_did_not_finish() {
    use super::bkcl_leash::{
        bkcl_Heard,
        bkcl_Run, //
    };
    use super::bkcrj_journal::bkcrj_Record;
    use super::bkcv_voice::bkcv_Voice;

    let lure = super::bktu_lure::bktu_Lure::bktu_compose("voice-unfinished");

    for (shape, code, cut) in [
        ("died", Some(101), None),
        ("cut", Some(0), Some("planted break".to_string())),
    ] {
        let seat = lure.bktu_temp().join(shape);
        std::fs::create_dir_all(&seat).expect(concat!(
            "the hurdle composes the ",
            crate::bkg_breviary::bkg_bus_station_log_possessive!(),
            " seat"
        ));
        let member = |leaf: &str| seat.join(leaf).to_string_lossy().into_owned();
        let hist = member("hist.txt");

        let record = bkcrj_Record::zbkcrj_at(
            &member("last.txt"),
            &member("same.txt"),
            &hist,
            None,
            false,
            "bkx quoggle",
            "git-unavailable",
            0,
        )
        .expect("the family opens");
        let mut voice =
            bkcv_Voice::zbkcv_with(BKCRO_TONGUE_HARNESS, Some(record), Some(hist.clone()));

        // THE FIRST HALF OF A STREAM: the passing cases, and nothing after them.
        for index in 0..40 {
            voice
                .bkcv_heed(bkcl_Heard::Said(format!(
                    "test bktv_alive_{:02} ... ok",
                    index, //
                )))
                .expect(concat!(
                    "the ",
                    crate::bkg_breviary::bkg_bus_station_log_base!(),
                    " takes the line"
                ));
        }

        let run = bkcl_Run {
            spelling: "cargo test".to_string(),
            code,
            cut,
        };
        let tally = voice.bkcv_close(&run).expect("the voice closes");
        assert_eq!(
            tally.ran,
            40,
            "the kennel's own count is kept for the caller: {}",
            shape, //
        );

        let written = std::fs::read_to_string(&hist).expect("the historical member stands");
        let verdict = written
            .lines()
            .find(|line| line.contains("RED"))
            .unwrap_or_else(|| {
                panic!(
                    "the historical member carries no red verdict for the {} shape:\n{}",
                    shape,
                    written, //
                )
            });
        assert!(
            !zbktv_counts_a_pass(verdict),
            "the historical member counts no pass over the {} shape: {}",
            shape,
            verdict, //
        );
        assert!(
            written
                .lines()
                .any(|line| line.starts_with("Same log checksum: ")),
            "the historical member is closed with its digest for the {} shape:\n{}",
            shape,
            written, //
        );
    }
}

/// A SKIPPED CASE IS COUNTED APART AND NEVER AS DRIVEN, and the verdict names
/// it in a clause after the counts while the exit alone decides the colour.
#[test]
fn bktv_the_verdict_names_a_skipped_case_and_keeps_it_out_of_ran_and_passed() {
    use super::bkcl_leash::{
        bkcl_Heard,
        bkcl_Run, //
    };
    use super::bkcv_voice::{
        bkcv_Voice,
        zbkcv_verdict, //
    };

    let mut voice = bkcv_Voice::zbkcv_with(BKCRO_TONGUE_PASSFAIL, None, None);
    for line in [
        "pass the frumble greets",
        "skip the frumble naps on purpose",
        "fail the frumble stumbles",
    ] {
        voice
            .bkcv_heed(bkcl_Heard::Said(line.to_string()))
            .expect("the voice takes the line");
    }

    let run = bkcl_Run {
        spelling: "bkerc".to_string(),
        code: Some(1),
        cut: None,
    };
    let tally = voice.bkcv_close(&run).expect("the voice closes");

    assert_eq!(
        (tally.ran, tally.passed, tally.failed.clone()),
        (2, 1, vec!["the frumble stumbles".to_string()]),
        "the skipped case adds nothing to ran, passed or failed: {:?}",
        tally, //
    );
    assert_eq!(
        tally.skipped,
        vec!["the frumble naps on purpose".to_string()],
        "the skipped case is counted apart, by name", //
    );

    let skipped = super::bkcro_tongue::bkcro_Tally {
        ran: 1,
        passed: 1,
        failed: Vec::new(),
        skipped: vec!["the frumble naps on purpose".to_string()],
    };

    let green = zbkcv_verdict(&skipped, Some(0), None, None);
    assert!(
        green.starts_with("green: 1 ran, 1 passed, 0 failed; "),
        "a skip moves neither the colour nor the counts: {}",
        green, //
    );
    assert!(
        green.contains("the frumble naps on purpose"),
        "the verdict names the skipped case: {}",
        green, //
    );

    // THE CONTROL: a tally with no skip carries no clause, so the clause above
    // is the skip's and not the verdict having grown a tail.
    assert_eq!(
        zbkcv_verdict(&zbktv_forty_passed(), Some(0), None, None),
        "green: 40 ran, 40 passed, 0 failed",
        "a run that skipped nothing says nothing of skips", //
    );
}

// eof
