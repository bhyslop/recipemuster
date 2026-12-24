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

//! Hurdles for the own-log record: what its curation makes of a line on its way
//! to each member, and the digest that closes one.
//!
//! THE DIGEST IS CHECKED AGAINST THE STANDARD'S OWN VECTORS and never against a
//! second implementation here. A hash checked against itself is checked against
//! nothing; these are the published answers, so a transcription slip in the
//! constants has somewhere to show up.

use super::bkcrj_journal::{
    zbkcrj_normalized,
    zbkcrj_sha256,
    zbkcrj_uncolored, //
};

#[test]
fn bktrj_the_normalized_member_removes_one_run_to_run_variable_apiece() {
    // Each assertion below removes exactly one variable, and the member is
    // diffable in proportion to how completely they are applied (BUr_amx).

    // Colour.
    assert_eq!(
        zbkcrj_uncolored("\u{1b}[32mgreen\u{1b}[0m"),
        "green",
        "a terminal control sequence is stripped", //
    );

    // The ephemeral path.
    assert_eq!(
        zbkcrj_normalized("built under /tmp/temp-1234 today", Some("/tmp/temp-1234")),
        vec!["built under BURD_EPHEMERAL_DIR today".to_string()],
        "the ephemeral directory is replaced by the literal", //
    );

    // A declared-volatile line, dropped whole.
    assert!(
        zbkcrj_normalized("elapsed 3.4s VOLATILE", None).is_empty(),
        "a line carrying the marker is dropped whole", //
    );

    // Cursor motion, split into the states it redrew through.
    assert_eq!(
        zbkcrj_normalized("10%\r55%\r100%", None),
        vec!["10%".to_string(), "55%".to_string(), "100%".to_string()],
        "a redraw lands as its successive states rather than one unreadable line", //
    );

    // Emptiness.
    assert!(
        zbkcrj_normalized("", None).is_empty(),
        "empty lines are dropped", //
    );

    // THE CONTROL: an ordinary line survives all five rules unchanged. Without
    // it every assertion above is satisfied by a curator that drops everything.
    assert_eq!(
        zbkcrj_normalized("    Finished `test` profile in 0.03s", None),
        vec!["    Finished `test` profile in 0.03s".to_string()],
        "an ordinary line passes through, indentation and all", //
    );
}

#[test]
fn bktrj_the_digest_answers_the_standards_own_vectors() {
    // FIPS 180-4's published answers. Checked against the standard rather than
    // against a second implementation here, so a transcription slip in the round
    // constants has somewhere to show up.
    assert_eq!(
        zbkcrj_sha256(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "the empty input", //
    );
    assert_eq!(
        zbkcrj_sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        "the one-block vector", //
    );
    assert_eq!(
        zbkcrj_sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        "the two-block vector, which is what exercises the message schedule past the first block", //
    );
}

// eof
