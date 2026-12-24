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

//! The own-log record a door keeps under the dispatch's log family: its last,
//! same and hist members, the normalized member and its digest, and the clock
//! each line is stamped by.
//!
//! THE RECORD IS WRITTEN AS THE RUN SPEAKS. Each member is opened at the start
//! and written line by line, so a run that does not finish still leaves the
//! record of what it said, and its verdict is written at the close.

use crate::bkcv_voice::{
    BKCV_GIT_CONTEXT_VAR,
    BKCV_LOG_HIST_VAR,
    BKCV_LOG_LAST_VAR,
    BKCV_LOG_SAME_VAR,
    BKCV_NOW_EPOCH_VAR,
    BKCV_NOW_STAMP_VAR,
    BKCV_TEMP_DIR_VAR,
    ZBKCV_CHECKSUM_LEAD,
    ZBKCV_EPHEMERAL,
    ZBKCV_GIT_UNAVAILABLE,
    ZBKCV_OPENED,
    ZBKCV_VOLATILE, //
};
use std::io::Write;

/// SHA-256 over a byte slice, as the lowercase hex the digest line carries.
///
/// IMPLEMENTED HERE RATHER THAN TAKEN AS A DEPENDENCY OR SPAWNED. The kennel
/// declares one direct dependency and it is the regime reader beside it; a
/// digest is not worth the permitted-crate ruling a second would need. Spawning
/// a hashing program was the other road and is worse: the kennel provisions
/// nothing it spawns, so a station without that program would turn a record into
/// a refusal, and the algorithm is a fixed standard that will not move under us.
///
/// The constants are FIPS 180-4's own — the first thirty-two bits of the
/// fractional parts of the cube roots of the first sixty-four primes, and of the
/// square roots of the first eight. They are transcribed rather than computed,
/// which is what every implementation does, and the hurdles check the result
/// against the standard's published vectors rather than against this code.
pub(crate) fn zbkcrj_sha256(bytes: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98,
        0x71374491,
        0xb5c0fbcf,
        0xe9b5dba5,
        0x3956c25b,
        0x59f111f1,
        0x923f82a4,
        0xab1c5ed5,
        0xd807aa98,
        0x12835b01,
        0x243185be,
        0x550c7dc3,
        0x72be5d74,
        0x80deb1fe,
        0x9bdc06a7,
        0xc19bf174,
        0xe49b69c1,
        0xefbe4786,
        0x0fc19dc6,
        0x240ca1cc,
        0x2de92c6f,
        0x4a7484aa,
        0x5cb0a9dc,
        0x76f988da,
        0x983e5152,
        0xa831c66d,
        0xb00327c8,
        0xbf597fc7,
        0xc6e00bf3,
        0xd5a79147,
        0x06ca6351,
        0x14292967,
        0x27b70a85,
        0x2e1b2138,
        0x4d2c6dfc,
        0x53380d13,
        0x650a7354,
        0x766a0abb,
        0x81c2c92e,
        0x92722c85,
        0xa2bfe8a1,
        0xa81a664b,
        0xc24b8b70,
        0xc76c51a3,
        0xd192e819,
        0xd6990624,
        0xf40e3585,
        0x106aa070,
        0x19a4c116,
        0x1e376c08,
        0x2748774c,
        0x34b0bcb5,
        0x391c0cb3,
        0x4ed8aa4a,
        0x5b9cca4f,
        0x682e6ff3,
        0x748f82ee,
        0x78a5636f,
        0x84c87814,
        0x8cc70208,
        0x90befffa,
        0xa4506ceb,
        0xbef9a3f7,
        0xc67178f2, //
    ];

    let mut h: [u32; 8] = [
        0x6a09e667,
        0xbb67ae85,
        0x3c6ef372,
        0xa54ff53a,
        0x510e527f,
        0x9b05688c,
        0x1f83d9ab,
        0x5be0cd19,
    ];

    let mut padded = bytes.to_vec();
    let bits = (bytes.len() as u64).wrapping_mul(8);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bits.to_be_bytes());

    for block in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (index, word) in block.chunks_exact(4).enumerate() {
            w[index] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for index in 16..64 {
            let s0 = w[index - 15].rotate_right(7)
                ^ w[index - 15].rotate_right(18)
                ^ (w[index - 15] >> 3);
            let s1 = w[index - 2].rotate_right(17)
                ^ w[index - 2].rotate_right(19)
                ^ (w[index - 2] >> 10);
            w[index] = w[index - 16]
                .wrapping_add(s0)
                .wrapping_add(w[index - 7])
                .wrapping_add(s1);
        }

        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);

        for index in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choose = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(choose)
                .wrapping_add(K[index])
                .wrapping_add(w[index]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let major = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(major);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        for (slot, value) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(value);
        }
    }

    h.iter()
        .map(|word| {
            format!(
                "{:08x}",
                word, //
            )
        })
        .collect()
}

/// The local wall-clock stamp for one instant, in the historical member's form.
///
/// THE OFFSET IS DERIVED FROM WHAT THE DISPATCH ALREADY WROTE, and this is
/// the whole trick that keeps the kennel's stamps agreeing with a logged
/// dispatch's without a timezone crate and without spawning `date`. The dispatch
/// takes ONE reading and writes it twice — a LOCAL stamp and the epoch seconds
/// of the same instant — so the difference between them IS this station's offset,
/// measured rather than looked up, and correct across a zone the kennel could not
/// otherwise name.
///
/// Absent either reading the stamp falls back to UTC, and the fallback is
/// deliberately silent: a coordinator running outside a dispatch has no local
/// reading to agree with, so there is nothing to warn about.
fn zbkcrj_offset(stamp: Option<&str>, epoch: Option<&str>) -> i64 {
    let stamp = match stamp {
        Some(stamp) => stamp,
        None => return 0,
    };
    let epoch: i64 = match epoch.and_then(|raw| raw.trim().parse().ok()) {
        Some(epoch) => epoch,
        None => return 0,
    };

    // `YYYYMMDD-HHMMSS-<pid>-<rand>`; only the first two tokens are read.
    let mut parts = stamp.split('-');
    let day = parts.next().unwrap_or_default();
    let time = parts.next().unwrap_or_default();
    if day.len() != 8 || time.len() != 6 {
        return 0;
    }

    let read =
        |text: &str, from: usize, to: usize| -> Option<i64> { text.get(from..to)?.parse().ok() };

    let year = match read(day, 0, 4) {
        Some(value) => value,
        None => return 0,
    };
    let month = match read(day, 4, 6) {
        Some(value) => value,
        None => return 0,
    };
    let date = match read(day, 6, 8) {
        Some(value) => value,
        None => return 0,
    };
    let hour = match read(time, 0, 2) {
        Some(value) => value,
        None => return 0,
    };
    let minute = match read(time, 2, 4) {
        Some(value) => value,
        None => return 0,
    };
    let second = match read(time, 4, 6) {
        Some(value) => value,
        None => return 0,
    };

    let local = zbkcrj_epoch_from_civil(year, month, date, hour, minute, second);

    // The dispatch's own two readings are of one instant, so the difference is
    // the offset. It is rounded to the minute because a station's offset is
    // whole minutes by construction and the two readings can straddle a second.
    let raw = local - epoch;
    (raw + if raw >= 0 { 30 } else { -30 }) / 60 * 60
}

/// Days-from-civil, and its inverse. Both are the standard algorithms, carried
/// rather than derived, with the era arithmetic left as it is published.
fn zbkcrj_epoch_from_civil(
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
    second: i64,
) -> i64 {
    let shifted = if month <= 2 { year - 1 } else { year };
    let era = if shifted >= 0 { shifted } else { shifted - 399 } / 400;
    let year_of_era = shifted - era * 400;
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    days * 86_400 + hour * 3_600 + minute * 60 + second
}

fn zbkcrj_civil_from_epoch(epoch: i64) -> (i64, i64, i64, i64, i64, i64) {
    let days = epoch.div_euclid(86_400);
    let rest = epoch.rem_euclid(86_400);

    let shifted = days + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = shifted_month + if shifted_month < 10 { 3 } else { -9 };

    (
        if month <= 2 { year + 1 } else { year },
        month,
        day,
        rest / 3_600,
        (rest % 3_600) / 60,
        rest % 60,
    )
}

/// The stamp the historical member prefixes every line with.
fn zbkcrj_stamp(offset: i64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_secs() as i64)
        .unwrap_or(0);

    let (year, month, day, hour, minute, second) = zbkcrj_civil_from_epoch(now + offset);
    format!(
        "[{:04}-{:02}-{:02} {:02}:{:02}:{:02}] ",
        year,
        month,
        day,
        hour,
        minute,
        second, //
    )
}

/// The three log members, open and being written.
///
/// ALL THREE OR NONE, which the family's law states and this shape enforces:
/// the constructor answers `None` when the mode is not in force, and there is no
/// road to a half-open family. Two authors in one family produce three files
/// that disagree about one run, and no reader can tell which half is missing.
pub struct bkcrj_Record {
    last: std::fs::File,
    same: std::fs::File,
    hist: std::fs::File,
    /// Where the normalized member stands, so its bytes can be digested at the
    /// close by the writer that knows when the last of them was written.
    same_path: std::path::PathBuf,
    /// The ephemeral directory whose every occurrence the normalized member
    /// replaces. Absent where the dispatch declared none.
    ephemeral: Option<String>,
    /// This station's offset from UTC, measured once at the open.
    offset: i64,
}

impl bkcrj_Record {
    /// Open the family the dispatch composed, or answer `None` where the
    /// own-log mode is not in force.
    ///
    /// THE MODE IS DECLARED BY THE PAIR STANDING, not by a flag of its own: the
    /// dispatch writes the last and same members into its file under this mode
    /// and under no other, so their presence IS the mode. The historical member
    /// stands there in every logged mode and opens no record by itself, which is
    /// what keeps a kennel run bare inside an ordinary logged dispatch from
    /// writing into that dispatch's own record. A half pair, or a pair standing
    /// without the historical member, is a refusal rather than a best effort —
    /// it means the dispatch composed names this reader does not understand,
    /// and writing two of three would produce exactly the disagreeing family the
    /// law forbids.
    pub fn bkcrj_open(
        dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
        invocation: &str,
    ) -> Result<Option<bkcrj_Record>, String> {
        let last = dispatch.bkcrd_said(BKCV_LOG_LAST_VAR);
        let same = dispatch.bkcrd_said(BKCV_LOG_SAME_VAR);
        let hist = dispatch.bkcrd_said(BKCV_LOG_HIST_VAR);

        let (last, same, hist) = match (last, same, hist) {
            // NO PAIR IS NO RECORD, inside a dispatch or outside one. The mode
            // is a tabtarget's declaration and no caller's: a child launched
            // bare — a release's derby, a hurdle's spawn — keeps no record, and
            // its caller reads its passing result and its voice.
            (None, None, _) => return Ok(None),
            (Some(last), Some(same), Some(hist)) => (last, same, hist),
            (last, same, hist) => {
                let mut absent = Vec::new();
                for (field, value) in [
                    (BKCV_LOG_LAST_VAR, &last),
                    (BKCV_LOG_SAME_VAR, &same),
                    (BKCV_LOG_HIST_VAR, &hist),
                ] {
                    if value.is_none() {
                        absent.push(field);
                    }
                }
                return Err(format!(
                    "the three members are half-composed in {}: {} stand(s) absent while the others \
                     are written. The `buuc_ownlog` mode writes all three, so this is a dispatch the \
                     kennel does not understand rather than a family it may write part of — all \
                     three members are written or none is",
                    dispatch.bkcrd_whence(),
                    absent.join(", "), //
                ));
            }
        };

        // THE FIRST OPEN OF A PROCESS TRUNCATES AND EVERY LATER ONE APPENDS,
        // which is what makes a MULTI-COURSE door's record whole. The three
        // names are the dispatch's, composed once for the whole invocation, so
        // a door opening a record per course was re-truncating the one file
        // family at every course and leaving the run's record holding whichever
        // course happened to be last. A derby across ten courses banked one of
        // them, and the nine it threw away were the nine a reader would be
        // looking for.
        //
        // A SINGLE-COURSE DOOR IS UNCHANGED BY THIS, which is why the latch is
        // per PROCESS rather than per door: its one open is the first open, so
        // it truncates exactly as before. What the latch parts is not two kinds
        // of door but the first open from the rest, and no door has to declare
        // which it is.
        let reopening = ZBKCV_OPENED.swap(true, std::sync::atomic::Ordering::SeqCst);

        bkcrj_Record::zbkcrj_at(
            last,
            same,
            hist,
            dispatch.bkcrd_said(BKCV_TEMP_DIR_VAR).map(str::to_string),
            reopening,
            invocation,
            dispatch
                .bkcrd_said(BKCV_GIT_CONTEXT_VAR)
                .unwrap_or(ZBKCV_GIT_UNAVAILABLE),
            zbkcrj_offset(
                dispatch.bkcrd_said(BKCV_NOW_STAMP_VAR),
                dispatch.bkcrd_said(BKCV_NOW_EPOCH_VAR),
            ),
        )
        .map(Some)
    }

    /// Open the family at the three paths given, truncating unless reopening.
    ///
    /// THE OPEN ABOVE READS THE DISPATCH AND THIS DOES NOT, which is what lets
    /// a hurdle stand a record from values alone: the position line and the
    /// station's offset are handed in beside the paths.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn zbkcrj_at(
        last: &str,
        same: &str,
        hist: &str,
        ephemeral: Option<String>,
        reopening: bool,
        invocation: &str,
        context: &str,
        offset: i64,
    ) -> Result<bkcrj_Record, String> {
        let open = |path: &str| -> Result<std::fs::File, String> {
            std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(!reopening)
                .append(reopening)
                .open(path)
                .map_err(|err| {
                    format!(
                        "could not open one of the three members, {}: {}",
                        path,
                        err, //
                    )
                })
        };

        let mut record = bkcrj_Record {
            last: open(last)?,
            same: open(same)?,
            hist: open(hist)?,
            same_path: std::path::PathBuf::from(same),
            ephemeral,
            offset,
        };

        // BUr_fbc — a record opens by naming its own invocation, and the
        // historical member also names its position. These two lines are the
        // audit's whole link from a record to a position in the repository.
        //
        // THEY ARE WRITTEN UNSTAMPED, which is what a logged dispatch does and
        // therefore what this mode owes. The stamping dictum governs the
        // COORDINATOR'S STREAM; these two lines stand ahead of it, and the law
        // reads "the FIRST line" and "the SECOND line" of the member — a
        // prefixed line is neither, and a reader comparing two records reads the
        // position line by its position.
        record.zbkcrj_bare(&format!(
            "command: {}",
            invocation, //
        ))?;
        record.zbkcrj_hist_only(&format!(
            "Git context: {}",
            context, //
        ))?;

        Ok(record)
    }

    /// The historical member's path, for the failure lines that send a reader to
    /// the depth — the dispatch's own wherever a log exists, the kennel's record
    /// or the logged dispatch it runs bare inside.
    pub fn bkcrj_hist_path(dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch) -> Option<String> {
        dispatch.bkcrd_said(BKCV_LOG_HIST_VAR).map(str::to_string)
    }

    /// Write one line into all three members, each under its own dictum.
    ///
    /// This is the ordinary road, and everything the kennel records takes it:
    /// the child's whole stream and the door's own marks alike, interleaved in
    /// the order they happened.
    pub fn bkcrj_write(&mut self, line: &str) -> Result<(), String> {
        self.zbkcrj_raw(line)
    }

    fn zbkcrj_raw(&mut self, line: &str) -> Result<(), String> {
        // The last member is the raw stream, uncurated.
        writeln!(
            self.last,
            "{}",
            line, //
        )
        .map_err(zbkcrj_blame)?;

        // BUr_amx — the normalized member carries only what a rerun would
        // reproduce. Each rule removes exactly one run-to-run variable, and the
        // member is diffable in proportion to how completely they are applied.
        for frame in zbkcrj_normalized(line, self.ephemeral.as_deref()) {
            writeln!(
                self.same,
                "{}",
                frame, //
            )
            .map_err(zbkcrj_blame)?;
        }

        // BUr_yht — the historical member stamps every line, and the bytes after
        // the prefix are the coordinator's own, leading and trailing whitespace
        // preserved.
        writeln!(
            self.hist,
            "{}{}",
            zbkcrj_stamp(self.offset),
            line, //
        )
        .map_err(zbkcrj_blame)?;

        Ok(())
    }

    fn zbkcrj_hist_only(&mut self, line: &str) -> Result<(), String> {
        writeln!(
            self.hist,
            "{}",
            line, //
        )
        .map_err(zbkcrj_blame)
    }

    /// The opening lines: into every member the mode creates, and into none of
    /// them stamped or normalized. They are the record's frame rather than part
    /// of the stream it holds.
    fn zbkcrj_bare(&mut self, line: &str) -> Result<(), String> {
        writeln!(
            self.last,
            "{}",
            line, //
        )
        .map_err(zbkcrj_blame)?;
        writeln!(
            self.same,
            "{}",
            line, //
        )
        .map_err(zbkcrj_blame)?;
        writeln!(
            self.hist,
            "{}",
            line, //
        )
        .map_err(zbkcrj_blame)?;
        Ok(())
    }

    /// The coordinator's own invocation, as a record opens by naming.
    ///
    /// THE KENNEL'S ARGV AND NOT THE CARGO LINE IT COMPOSED. What a logged
    /// dispatch writes here is the coordinator command it ran, so a reader
    /// comparing a kennel-written record against a bash-written one is comparing
    /// like with like. The composed cargo invocation is a fact about what the
    /// kennel decided, and it stands in the stream below where the door says it.
    pub fn bkcrj_invocation() -> String {
        std::env::args().collect::<Vec<String>>().join(" ")
    }

    /// Close the family: flush every member, then stamp the historical one with
    /// the normalized member's digest.
    ///
    /// THE DIGEST IS THE WRITER'S, taken after the last byte of the normalized
    /// member is written, because only the writer knows when that is. Under this
    /// mode the stamping and the digest alike sit with the coordinator, which is
    /// one rule reaching its other author rather than a second rule for the mode.
    ///
    /// THE DIGEST LINE IS NOT ITSELF STAMPED, matching the substrate's own
    /// curator: it is appended after the coordinator has exited, outside the
    /// stream the stamping applies to.
    pub fn bkcrj_close(mut self) -> Result<(), String> {
        self.last.flush().map_err(zbkcrj_blame)?;
        self.same.flush().map_err(zbkcrj_blame)?;
        self.hist.flush().map_err(zbkcrj_blame)?;

        let bytes = std::fs::read(&self.same_path).map_err(|err| {
            format!(
                "could not read {} for its digest: {}",
                self.same_path.display(),
                err, //
            )
        })?;

        writeln!(
            self.hist,
            "{}{}",
            ZBKCV_CHECKSUM_LEAD,
            zbkcrj_sha256(&bytes), //
        )
        .map_err(zbkcrj_blame)?;
        self.hist.flush().map_err(zbkcrj_blame)?;
        Ok(())
    }
}

fn zbkcrj_blame(err: std::io::Error) -> String {
    format!(
        "could not write the three members: {}",
        err, //
    )
}

/// BUr_amx applied to one line, answering the frames it becomes.
///
/// Empty lines are dropped, so a line that normalizes to nothing yields nothing;
/// a line carrying carriage returns yields one frame per redraw state, so a
/// progress redraw lands as its successive states rather than as one unreadable
/// line.
pub(crate) fn zbkcrj_normalized(line: &str, ephemeral: Option<&str>) -> Vec<String> {
    if line.is_empty() {
        return Vec::new();
    }

    let stripped = zbkcrj_uncolored(line);

    // A line carrying the marker is dropped WHOLE, ahead of the frame split: the
    // marker declares the line volatile, and splitting first would keep the
    // frames of a line that had declared itself unreproducible.
    if stripped.contains(ZBKCV_VOLATILE) {
        return Vec::new();
    }

    let placed = match ephemeral {
        Some(dir) => stripped.replace(dir, ZBKCV_EPHEMERAL),
        None => stripped,
    };

    placed
        .split('\r')
        .filter(|frame| !frame.is_empty())
        .map(|frame| frame.to_string())
        .collect()
}

/// Strip terminal control sequences.
///
/// The two shapes the substrate's own curator removes: a CSI sequence — escape,
/// `[`, parameter bytes, one final letter — and a character-set selection,
/// escape, `(`, one letter. Anything else carrying an escape is left alone
/// rather than guessed at, on the membrane rule that only the surveyed signature
/// is absorbed.
pub(crate) fn zbkcrj_uncolored(line: &str) -> String {
    let mut clean = String::with_capacity(line.len());
    let mut glyphs = line.chars().peekable();

    while let Some(glyph) = glyphs.next() {
        if glyph != '\u{1b}' {
            clean.push(glyph);
            continue;
        }

        match glyphs.peek() {
            Some('[') => {
                glyphs.next();
                while let Some(&inner) = glyphs.peek() {
                    glyphs.next();
                    if inner.is_ascii_alphabetic() {
                        break;
                    }
                    if !inner.is_ascii_digit() && inner != ';' {
                        break;
                    }
                }
            }
            Some('(') => {
                glyphs.next();
                if glyphs
                    .peek()
                    .is_some_and(|inner| inner.is_ascii_alphabetic())
                {
                    glyphs.next();
                }
            }
            _ => clean.push(glyph),
        }
    }

    clean
}

// eof
