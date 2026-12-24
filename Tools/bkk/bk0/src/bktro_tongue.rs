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

//! Hurdles for the tongues: what each recognizer takes off a runner's line, and
//! what it leaves.
//!
//! Each reader is a pure function of text, so it is driven over CAPTURED
//! SPECIMENS rather than over a live runner: a hurdle that spawned cargo to check
//! a substring would prove the same thing far more slowly and would go red for
//! reasons that have nothing to do with the reader.

use super::bkcro_tongue::{
    bkcro_Outcome,
    bkcro_case, //
    BKCRO_TONGUE_HARNESS,
    BKCRO_TONGUE_NEXTEST,
    BKCRO_TONGUE_PASSFAIL,
    BKCRO_TONGUE_PYTEST,
};

/// A green nextest case line, verbatim from the capture this membrane was
/// written against.
const ZBKTRO_NEXTEST_PASS: &str =
    "        PASS [   0.003s] ( 1/24) vof vofc_registry::tests::vofc_prefix_matching";

/// The same shape reporting a failure.
const ZBKTRO_NEXTEST_FAIL: &str =
    "        FAIL [   0.012s] (13/24) vof bpee_emplace::tests::test_emplace_subset_parcel";

/// Nextest's summary, which is NOT a case and must not read as one.
const ZBKTRO_NEXTEST_SUMMARY: &str = "     Summary [   0.029s] 24 tests run: 24 passed, 0 skipped";

/// A green harness case line, verbatim from the capture.
const ZBKTRO_HARNESS_PASS: &str =
    "test butd_the_die_path_speaks_with_no_transcript_standing ... ok";

/// The same shape reporting a failure.
const ZBKTRO_HARNESS_FAIL: &str =
    "test butw_a_bumped_pin_reaches_the_compiler_that_answers ... FAILED";

/// The harness summary, which wears the SAME FIRST WORD as a case line and is
/// the whole reason that reader parts them by the separator.
const ZBKTRO_HARNESS_SUMMARY: &str =
    "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.62s";

#[test]
fn bktro_the_nextest_reader_takes_a_case_and_leaves_the_summary() {
    let passed = bkcro_case(BKCRO_TONGUE_NEXTEST, ZBKTRO_NEXTEST_PASS)
        .expect("the tongue is one the kennel recognizes")
        .expect("a PASS line reports a case");
    assert_eq!(
        passed.outcome,
        bkcro_Outcome::Passed,
        "a PASS line reports a passing case", //
    );
    assert_eq!(
        passed.name, "vof vofc_registry::tests::vofc_prefix_matching",
        "the binary id and the case name are rejoined as the case's spelling", //
    );

    let failed = bkcro_case(BKCRO_TONGUE_NEXTEST, ZBKTRO_NEXTEST_FAIL)
        .expect("the tongue is one the kennel recognizes")
        .expect("a FAIL line reports a case");
    assert_eq!(
        failed.outcome,
        bkcro_Outcome::Failed,
        "a FAIL line reports a failing case", //
    );

    // THE SUMMARY IS NOT A CASE. The verdict is the exit code, and a summary
    // counted as a case would put one phantom case in every tally.
    assert_eq!(
        bkcro_case(BKCRO_TONGUE_NEXTEST, ZBKTRO_NEXTEST_SUMMARY).expect("recognized tongue"),
        None,
        "the summary is not a case: {}",
        ZBKTRO_NEXTEST_SUMMARY, //
    );
}

#[test]
fn bktro_the_harness_reader_parts_a_case_from_the_summary_by_the_separator() {
    let passed = bkcro_case(BKCRO_TONGUE_HARNESS, ZBKTRO_HARNESS_PASS)
        .expect("recognized tongue")
        .expect("an ok line reports a case");
    assert_eq!(passed.outcome, bkcro_Outcome::Passed);
    assert_eq!(
        passed.name,
        "butd_the_die_path_speaks_with_no_transcript_standing"
    );

    let failed = bkcro_case(BKCRO_TONGUE_HARNESS, ZBKTRO_HARNESS_FAIL)
        .expect("recognized tongue")
        .expect("a FAILED line reports a case");
    assert_eq!(failed.outcome, bkcro_Outcome::Failed);

    // THE CONTROL THAT MATTERS FOR THIS RUNNER: the summary begins with the very
    // word a case line begins with, so a reader keying on `test ` alone would
    // take it. It carries no ` ... `, and that is what excludes it.
    assert_eq!(
        bkcro_case(BKCRO_TONGUE_HARNESS, ZBKTRO_HARNESS_SUMMARY).expect("recognized tongue"),
        None,
        "the summary wears the same first word and is still not a case: {}",
        ZBKTRO_HARNESS_SUMMARY, //
    );

    // An ignored case is outside the surveyed signature: the kennel has no skip,
    // so a case the runner declined to run is not a case that ran.
    assert_eq!(
        bkcro_case(BKCRO_TONGUE_HARNESS, "test some::case ... ignored").expect("recognized tongue"),
        None,
        "an ignored case is not counted as having run", //
    );
}

#[test]
fn bktro_an_undeclared_tongue_refuses_rather_than_falling_back() {
    // A door that fell back on a default would render a suite's cases under the
    // wrong reader and report a green run as having no cases at all.
    assert!(
        bkcro_case("bknre_esperanto", ZBKTRO_HARNESS_PASS).is_err(),
        "an undeclared tongue refuses", //
    );
}

#[test]
fn bktro_each_reader_declines_the_other_runners_lines() {
    // THE CROSS CONTROL. Each reader is shown the other's case line, and must
    // take nothing from it. Without this the two readers could both be matching
    // on something loose and the per-runner assertions above would still pass.
    assert_eq!(
        bkcro_case(BKCRO_TONGUE_HARNESS, ZBKTRO_NEXTEST_PASS).expect("recognized tongue"),
        None,
        "the harness reader takes nothing from a nextest line", //
    );
    assert_eq!(
        bkcro_case(BKCRO_TONGUE_NEXTEST, ZBKTRO_HARNESS_PASS).expect("recognized tongue"),
        None,
        "the nextest reader takes nothing from a harness line", //
    );
}

#[test]
fn bktro_a_case_the_runner_repeats_is_one_case_under_nextest_and_two_names_are_two_under_the_harness(
) {
    use super::bkcro_tongue::zbkcro_recapitulates;

    // Nextest prints a failing case twice — inline, then again beneath its
    // summary — and qualifies every name with its binary id, so a repeat of a
    // name is a repeat of the case.
    assert!(
        zbkcro_recapitulates(BKCRO_TONGUE_NEXTEST),
        "nextest recapitulates its failures and its names carry the binary id", //
    );

    // THE CONTROL, AND THE ONE THAT MATTERS. The standard harness prints a BARE
    // case name, so two test binaries of one manifest may each hold a case of
    // the same name; counting distinct names there would report two real cases
    // as one. This assertion is what keeps a future tidy-up from making the
    // dedup uniform across both readers.
    assert!(
        !zbkcro_recapitulates(BKCRO_TONGUE_HARNESS),
        "the harness prints bare case names, so two binaries may honestly report the same name \
         and a name-keyed dedup would undercount them", //
    );
}

/// A pytest case line, verbatim from the capture its membrane was written
/// against, for the cross controls of the kennel's own tongue.
const ZBKTRO_PYTEST_PASS: &str =
    "tests/test_alpha.py::test_one PASSED                                     [ 25%]";

/// THE KENNEL'S OWN TONGUE READS EACH OF ITS THREE WORDS, the case name being
/// the rest of the line, trimmed.
#[test]
fn bktro_the_kennels_tongue_reads_each_verdict_word_and_the_name_behind_it() {
    for (line, outcome) in [
        (
            "pass the position is forty hex characters",
            bkcro_Outcome::Passed,
        ),
        (
            "fail the position is forty hex characters",
            bkcro_Outcome::Failed,
        ),
        (
            "skip the position is forty hex characters",
            bkcro_Outcome::Skipped,
        ),
    ] {
        let case = bkcro_case(BKCRO_TONGUE_PASSFAIL, line)
            .expect("the tongue is one the kennel recognizes")
            .unwrap_or_else(|| {
                panic!(
                    "a case line reports a case: {}",
                    line, //
                )
            });
        assert_eq!(
            case.outcome,
            outcome,
            "the verdict word decides the outcome: {}",
            line, //
        );
        assert_eq!(
            case.name,
            "the position is forty hex characters",
            "the name is the rest of the line: {}",
            line, //
        );
    }

    let trimmed = bkcro_case(BKCRO_TONGUE_PASSFAIL, "pass   a spaced name  ")
        .expect("recognized tongue")
        .expect("a case line with room around its name reports a case");
    assert_eq!(
        trimmed.name, "a spaced name",
        "the name is trimmed", //
    );
}

/// ANY OTHER LINE IS NOT A CASE: another first word, a capital, whitespace ahead
/// of the word, another separator, or a verdict word with no name behind it.
#[test]
fn bktro_the_kennels_tongue_takes_no_line_outside_its_grammar() {
    for line in [
        "passed the frumble greets",
        "PASS the frumble greets",
        "  pass the frumble greets",
        "pass\tthe frumble greets",
        "note: pass the frumble greets",
        "pass",
        "skip",
        "fail ",
        "skip    ",
        "",
    ] {
        assert_eq!(
            bkcro_case(BKCRO_TONGUE_PASSFAIL, line).expect("recognized tongue"),
            None,
            "not a case: {:?}",
            line, //
        );
    }
}

/// THE CROSS CONTROL FOR THE KENNEL'S OWN TONGUE: it takes nothing from a
/// runner's case line, and no runner's reader takes anything from its own.
#[test]
fn bktro_the_kennels_tongue_and_the_runners_tongues_decline_each_others_lines() {
    for line in [ZBKTRO_HARNESS_PASS, ZBKTRO_NEXTEST_PASS, ZBKTRO_PYTEST_PASS] {
        assert_eq!(
            bkcro_case(BKCRO_TONGUE_PASSFAIL, line).expect("recognized tongue"),
            None,
            "the kennel's tongue takes nothing from a runner's line: {}",
            line, //
        );
    }

    for tongue in [
        BKCRO_TONGUE_HARNESS,
        BKCRO_TONGUE_NEXTEST,
        BKCRO_TONGUE_PYTEST,
    ] {
        for line in [
            "pass the frumble greets",
            "fail the frumble greets",
            "skip the frumble greets",
        ] {
            assert_eq!(
                bkcro_case(tongue, line).expect("recognized tongue"),
                None,
                "the {} reader takes nothing from the kennel's own line: {}",
                tongue,
                line, //
            );
        }
    }
}

// eof
