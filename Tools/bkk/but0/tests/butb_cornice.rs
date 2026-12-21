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

//! The precision exit-code band: which deaths keep their number, and which lose it.
//!
//! Ported from the bash bench's `band-survival` fixture, six cases, all six
//! carried, and a seventh beside them reading the band's upper edge from outside.
//!
//! THE PORT MOVED THESE CASES OUT OF A CONTAINER, and that is the whole change.
//! Five of the six ran their death inside `zbuto_invoke`'s isolation subshell and
//! read the status back in the bench's own process — an observation taken from
//! inside the process tree that dies. Here each death is raised BARE at a
//! coordinator's top level: nothing contains it, nothing on the left of `||`
//! swallows the shell's own exit, and the number is read in this process, which
//! the dispatch cannot reach.
//!
//! WHAT THE CAPTURE CASE STILL SAYS THAT THE OTHERS DO NOT. Once every hurdle
//! rides the seat's whole chain — tabtarget, trampoline, launcher stub, dispatch,
//! coordinator — it is fair to ask what a survival case is still for. The others
//! vary the DEATH and hold the chain fixed: each asks which number a given
//! membrane produces. The capture case varies the CHAIN and holds the death fixed: it
//! raises the rejection inside a command substitution beneath a `|| buc_die_now`
//! (the estate's own fixture raises it inside an isolation subshell, and this
//! hurdle keeps the capture deliberately), and asks whether the number
//! reaches the caller from there. A capture is the one place in this path where a
//! status is genuinely at risk of being read, discarded and replaced, so the
//! capture case is a reading of the path rather than one more reading of the
//! membrane.

#![deny(warnings)]

use but::buth_hurdle::buth_Bench;

/// The band member this kit's self-test raises, the value the substrate's
/// generated constants declare as `BUBG_SELFTEST_DENTIL`, spelled here as a literal on
/// purpose (BUr_vsm).
///
/// NAMED HERE AND NOT COMPUTED. The constant is a substrate fact, and a hurdle
/// deriving it from the band's base and offsets would go green against a band
/// that had moved underneath it — which is the one thing these hurdles exist to
/// notice.
const BUTB_SELFTEST: i32 = 123;

/// A nonzero status standing outside the band.
const BUTB_OFF_CORNICE: i32 = 42;

/// The first status past the band's top, which the timeout and container
/// runtimes reserve, spelled here as a literal on purpose (BUr_vsm): a hurdle
/// reading it off the band's base and width would move with a band that had
/// moved.
const BUTB_CEILING: i32 = 124;

/// What an imprecise death takes.
const BUTB_IMPRECISE: i32 = 1;

/// The modules a band reading needs: the yelp module the diagnostic renders
/// through, and the console library that carries both doors and sources the
/// band's range itself.
const BUTB_MODULES: &[&str] = &[
    "buy0/buym_yelp.sh",
    "buc0/buc_command.sh", //
];

/// A coordinator raising one death bare, with a context set so the diagnostic
/// names this hurdle rather than an empty operation.
fn butb_raise(name: &str, line: &str, want: i32) {
    buth_Bench::buth_seat(
        name,
        BUTB_MODULES,
        &format!(
            "buc_context \"bujr\"\n{}\n",
            line, //
        ),
    )
    .buth_drive(&[])
    .buth_took(want);
}

#[test]
fn butb_an_in_cornice_status_beneath_a_die_chain_re_exits_unchanged() {
    // THE MEMBRANE'S WHOLE PURPOSE. A door that rejected deliberately, with a
    // number its caller can act on, must not have that number replaced by the
    // generic death of whatever wrapper caught it.
    butb_raise(
        "substrate-band-in",
        &format!(
            "( exit {} ) || buc_die_now \"in-band failure beneath a die chain\"",
            BUTB_SELFTEST, //
        ),
        BUTB_SELFTEST,
    );
}

#[test]
fn butb_an_ordinary_failure_beneath_a_die_chain_stays_imprecise() {
    // THE COMPLEMENT, AND THE CONTROL FOR THE HURDLE ABOVE: a membrane that
    // passed everything through would satisfy that one and fail this.
    butb_raise(
        "substrate-band-plain",
        "false || buc_die_now \"plain failure beneath a die chain\"",
        BUTB_IMPRECISE,
    );
}

#[test]
fn butb_an_out_of_cornice_status_beneath_a_die_chain_launders_to_imprecise() {
    // A NONZERO THAT IS NOT A BAND MEMBER IS NOT A VERDICT, so it is not carried
    // out as one. Without this the membrane would promote any stray status a
    // wrapped command happened to take into something a caller would read as
    // deliberate.
    butb_raise(
        "substrate-band-out",
        &format!(
            "( exit {} ) || buc_die_now \"out-of-band failure beneath a die chain\"",
            BUTB_OFF_CORNICE, //
        ),
        BUTB_IMPRECISE,
    );
}

#[test]
fn butb_the_status_past_the_cornice_top_beneath_a_die_chain_launders_to_imprecise() {
    // THE BAND'S UPPER EDGE, read from outside it. The self-test code pins the
    // top member, so a membrane that carried one status too many would pass every
    // hurdle above; this one is the first status it must refuse to carry, and a
    // runtime's own timeout code must never read as a deliberate rejection.
    butb_raise(
        "substrate-band-ceiling",
        &format!(
            "( exit {} ) || buc_die_now \"status past the band top beneath a die chain\"",
            BUTB_CEILING, //
        ),
        BUTB_IMPRECISE,
    );
}

#[test]
fn butb_a_direct_rejection_exits_with_its_cornice_code() {
    butb_raise(
        "substrate-band-reject",
        &format!(
            "buc_reject {} \"direct deliberate rejection\"",
            BUTB_SELFTEST, //
        ),
        BUTB_SELFTEST,
    );
}

#[test]
fn butb_a_rejection_outside_the_cornice_is_itself_refused() {
    // AN OUT-OF-BAND CODE AT THE ORIGIN IS A PROGRAMMING ERROR, not a verdict to
    // deliver, so the door refuses to raise it and dies imprecisely instead. A
    // gate that passed the number through would let a typo'd code reach a caller
    // wearing the authority of a deliberate rejection.
    butb_raise(
        "substrate-band-reject-out",
        &format!(
            "buc_reject {} \"out-of-band code is a programming error\"",
            BUTB_OFF_CORNICE, //
        ),
        BUTB_IMPRECISE,
    );
}

#[test]
fn butb_a_rejection_survives_a_capture_and_the_whole_exec_path() {
    // THE CAPTURE SHAPE, kept deliberately: `bux_cornice_chain` now raises its
    // rejection inside an isolation subshell, and this hurdle keeps the
    // substitution because the capture is the shape worth proving. The
    // rejection is raised INSIDE a command substitution: bash runs that in a
    // subshell whose status the assignment then carries, so this is the one place
    // in the path where a deliberate number is genuinely at risk of being read as
    // an ordinary failure and replaced.
    //
    // THE SECOND `buc_die_now` IS THE HURDLE'S OWN TRIPWIRE. It stands on the line
    // after the chain and is reached only if the rejection did NOT propagate — so
    // a defect here does not merely change the number, it changes it to the
    // imprecise death that line raises, and the hurdle says which of the two it
    // got.
    buth_Bench::buth_seat(
        "substrate-band-survival",
        BUTB_MODULES,
        &format!(
            "buc_context \"bujr\"\n\
             z_out=$(buc_reject {code} \"deliberate self-test rejection\") \\\n\
             \x20 || buc_die_now \"band chain: origin rejected beneath capture\"\n\
             buc_die_now \"band chain: rejection failed to propagate (captured: '${{z_out}}')\"\n",
            code = BUTB_SELFTEST, //
        ),
    )
    .buth_drive(&[])
    .buth_took(BUTB_SELFTEST);
}
// eof
