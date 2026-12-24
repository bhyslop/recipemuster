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

//! Hurdles for the attended roads: a stream whose read breaks is answered as cut.

use crate::bkcrt_attend;

/// A reader that yields its lines and then FAILS rather than ending, the shape a
/// pipe broken mid-read presents.
struct zbktrt_Breaking {
    lines: std::io::Cursor<Vec<u8>>,
}

impl std::io::Read for zbktrt_Breaking {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self.lines.read(buf)? {
            0 => Err(std::io::Error::other("planted break")),
            read => Ok(read),
        }
    }
}

#[test]
fn bktrt_a_stream_whose_read_breaks_is_answered_as_cut() {
    let (post, arrivals) = std::sync::mpsc::channel::<String>();
    let breaking = zbktrt_Breaking {
        lines: std::io::Cursor::new(b"test one ... ok\ntest two ... ok\n".to_vec()),
    };

    let cut = bkcrt_attend::zbkcrt_carried(std::io::BufReader::new(breaking), post);
    let carried: Vec<String> = arrivals.iter().collect();

    assert_eq!(
        carried,
        vec!["test one ... ok", "test two ... ok"],
        "the lines ahead of the break are carried", //
    );
    let cut = cut.expect("a read that broke is answered as a cut");
    assert!(
        cut.contains("planted break"),
        "the cut names what broke the read: {}",
        cut, //
    );

    // THE CONTROL: a stream read to its end is no cut.
    let (post, _arrivals) = std::sync::mpsc::channel::<String>();
    assert_eq!(
        bkcrt_attend::zbkcrt_carried(std::io::Cursor::new(b"test one ... ok\n".to_vec()), post),
        None,
        "a stream read to its end is no cut", //
    );
}

// eof
