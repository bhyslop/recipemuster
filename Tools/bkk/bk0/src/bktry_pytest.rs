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

//! Hurdles for pytest's listing and the tongue that reads its run: the
//! listing parser, the verbose case line, and the selection a pattern makes.

////////////////////////////////////////////////////////////////////////////////
// The launch — hermetic
//
// The reading half of mush's python arm: what the listing membrane yields, what
// a pattern narrows to, what an empty match refuses, and what a seat carrying no
// environment says. All of it over text and a posed seat; nothing here spawns uv
// or reaches a station, the converge and the drive being the real-tier hurdles'
// half.

/// pytest's own collect-only answer, TRANSCRIBED from the captured drive at seat
/// ace9b08ec84a229f4c57372371c514705c6ad789 rather than composed to suit the
/// parser. A specimen written to please a reader proves the reader against
/// itself.
const ZBKTRY_COLLECTED: &str = "\
tests/test_alpha.py::test_one
tests/test_alpha.py::test_two
tests/test_beta.py::test_three
tests/test_beta.py::test_red

4 tests collected in 0.00s
";

#[test]
fn bktry_the_listing_parser_yields_the_captured_node_ids_and_nothing_else() {
    let named = crate::bkci_pipeline::bkci_pytest_listing(ZBKTRY_COLLECTED)
        .expect("the captured listing reads");

    // THE WHOLE SET AND IN ORDER, which is the assertion that matters: a parser
    // that dropped the tally would still be wrong if it also dropped a case, and
    // a count alone could not tell the two apart.
    assert_eq!(
        named,
        vec![
            "tests/test_alpha.py::test_one".to_string(),
            "tests/test_alpha.py::test_two".to_string(),
            "tests/test_beta.py::test_three".to_string(),
            "tests/test_beta.py::test_red".to_string(),
        ],
        "the listing membrane did not yield exactly the node ids pytest named", //
    );
}

#[test]
fn bktry_the_listing_parser_admits_all_three_tally_spellings() {
    // The count is singular at one case, and the word `no` stands where a
    // numeral would at none. Each was captured; none is supposed.
    let one = crate::bkci_pipeline::bkci_pytest_listing(
        "tests/test_beta.py::test_red\n\n1 test collected in 0.00s\n",
    )
    .expect("a singular count line reads");

    assert_eq!(one, vec!["tests/test_beta.py::test_red".to_string()]);

    let none = crate::bkci_pipeline::bkci_pytest_listing("\nno tests collected in 0.00s\n")
        .expect("an empty listing reads");

    // AN EMPTY LISTING IS A READING AND NOT A REFUSAL. What a project holding no
    // case costs is the hollow gate at the run, which is a verdict about a
    // course; a parser that refused here would turn that verdict into a parse
    // error and send its reader to the membrane instead of to the suite.
    assert!(
        none.is_empty(),
        "an empty listing yielded {:?}",
        none, //
    );
}

#[test]
fn bktry_the_listing_parser_refuses_an_unsurveyed_line() {
    let err = crate::bkci_pipeline::bkci_pytest_listing(
        "tests/test_alpha.py::test_one\nERROR: not found: tests/test_alpha.py::test_absent\n",
    )
    .expect_err("a line outside the surveyed shapes refuses");

    assert!(
        err.contains("has not surveyed"),
        "the refusal does not name the membrane's own bound: {}",
        err, //
    );
}

#[test]
fn bktry_the_tongue_reads_a_case_off_the_verbose_line() {
    let green = crate::bkcro_tongue::bkcro_case(
        crate::bkcro_tongue::BKCRO_TONGUE_PYTEST,
        "tests/test_alpha.py::test_one PASSED                                     [ 25%]",
    )
    .expect("the tongue is declared")
    .expect("a verbose case line reports a case");

    assert_eq!(green.name, "tests/test_alpha.py::test_one");
    assert!(
        green.outcome == crate::bkcro_tongue::bkcro_Outcome::Passed,
        "a PASSED case did not read as passed", //
    );

    let red = crate::bkcro_tongue::bkcro_case(
        crate::bkcro_tongue::BKCRO_TONGUE_PYTEST,
        "tests/test_beta.py::test_red FAILED                                      [100%]",
    )
    .expect("the tongue is declared")
    .expect("a verbose case line reports a case");

    assert_eq!(red.name, "tests/test_beta.py::test_red");
    assert!(
        red.outcome == crate::bkcro_tongue::bkcro_Outcome::Failed,
        "a FAILED case did not read as failed", //
    );
}

#[test]
fn bktry_the_tongue_steps_over_the_short_summary_that_repeats_a_failure() {
    // THE LOAD-BEARING ONE. pytest prints its short summary for every failing
    // case, so a reader that took both orders would count each failure twice and
    // report a tally its own runner disagrees with.
    let said = crate::bkcro_tongue::bkcro_case(
        crate::bkcro_tongue::BKCRO_TONGUE_PYTEST,
        "FAILED tests/test_beta.py::test_red - assert 1 == 2",
    )
    .expect("the tongue is declared");

    assert!(
        said.is_none(),
        "the short summary was read as a second report of the same case: {:?}",
        said, //
    );
}

#[test]
fn bktry_the_tongue_steps_over_the_outcomes_outside_the_signature() {
    for line in [
        "tests/test_alpha.py::test_one SKIPPED                                    [ 25%]",
        "tests/test_alpha.py::test_one XFAIL                                      [ 25%]",
        "tests/test_alpha.py::test_one XPASS                                      [ 25%]",
        "collecting ... collected 4 items",
        "=========================== short test summary info ============================",
    ] {
        let said = crate::bkcro_tongue::bkcro_case(crate::bkcro_tongue::BKCRO_TONGUE_PYTEST, line)
            .expect("the tongue is declared");

        assert!(
            said.is_none(),
            "an unsurveyed line reported a case: {:?}",
            line, //
        );
    }

    // ERROR IS INSIDE THE SIGNATURE AND COUNTS AS A FAILURE — pytest's word for a
    // case whose setup died, which is a case that did not pass. Dropping it would
    // let a suite whose fixtures collapsed report as having run nothing.
    let errored = crate::bkcro_tongue::bkcro_case(
        crate::bkcro_tongue::BKCRO_TONGUE_PYTEST,
        "tests/test_alpha.py::test_one ERROR                                      [ 25%]",
    )
    .expect("the tongue is declared")
    .expect("an ERROR line reports a case");

    assert!(
        errored.outcome == crate::bkcro_tongue::bkcro_Outcome::Failed,
        "an ERROR case did not read as failed", //
    );
}

#[test]
fn bktry_a_pattern_narrows_to_the_exact_set_and_the_selection_is_those_node_ids() {
    let held = crate::bkci_pipeline::bkci_pytest_listing(ZBKTRY_COLLECTED)
        .expect("the captured listing reads");

    let narrowing = crate::bkci_pipeline::bkci_choose(&held, &["test_beta".to_string()])
        .expect("the pattern compiles");

    assert_eq!(
        narrowing.chosen,
        vec![
            "tests/test_beta.py::test_three".to_string(),
            "tests/test_beta.py::test_red".to_string(),
        ],
        "the pattern did not narrow to the set it names", //
    );

    assert_eq!(
        narrowing.held.len(),
        4,
        "the narrowing lost the whole set", //
    );

    let selection = crate::bkci_pipeline::bkci_selection(
        crate::bkcx_python::BKCX_RUNNER_PYTEST,
        &narrowing.chosen,
    )
    .expect("the runner is one the kennel spawns");

    // THE SPELLED SELECTION IS THE NODE IDS THEMSELVES — positional, exact by
    // construction, and carrying no flag: a node id names one case outright, so
    // there is no exactness to ask for and no filter grammar to bypass.
    assert_eq!(
        selection,
        vec![
            std::ffi::OsString::from("tests/test_beta.py::test_three"),
            std::ffi::OsString::from("tests/test_beta.py::test_red"),
        ],
        "the selection was spelled as something other than the node ids", //
    );
}

#[test]
fn bktry_a_pattern_matching_nothing_chooses_nothing_so_the_door_may_refuse_before_a_spawn() {
    let held = crate::bkci_pipeline::bkci_pytest_listing(ZBKTRY_COLLECTED)
        .expect("the captured listing reads");

    let narrowing = crate::bkci_pipeline::bkci_choose(&held, &["test_absent".to_string()])
        .expect("the pattern compiles");

    // The refusal itself is the door's and is proven over a lure; what stands
    // here is the reading the door refuses ON, which is what makes the refusal
    // possible AHEAD of the spawn rather than after it.
    assert!(
        narrowing.chosen.is_empty(),
        "a pattern naming no case chose {:?}",
        narrowing.chosen, //
    );
    assert_eq!(
        narrowing.held.len(),
        4,
        "the refusal could not say of how many", //
    );
}

// eof
