// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// Author: Brad Hyslop <bhyslop@scaleinvariant.org>
//
// RBVCEL — the hierophant's emission module (RCG Output Discipline).
//
// All output routes through here — no direct println!/eprintln! elsewhere in
// the crate. Two registers, because the hierophant serves two readers:
//
//   Narration — clean operator-facing ceremony text (section, step, line,
//   warn, success, raw). This IS the ceremony's execution-time home (ACG): the
//   maintainer reads it as the cohobation runs. No file:line noise.
//
//   Fatal — a diagnostic hard stop carrying [FATAL] [file:line], because a
//   fatal is a failure the maintainer debugs at the code.
//
// Everything is written to stderr; stdout is left clear for any future
// machine-readable channel.
//
// Every section banner names the elected world (RBSHC "The election"). The
// world is held here once, set at a command's entry before its first banner,
// so the banner call sites carry no world of their own and none can forget it.

use std::io::{
    BufRead,
    Write, //
};
use std::sync::OnceLock;

use crate::rbvcew_world;

const ZRBVCEL_FATAL_TAG: &str = "[FATAL]";

/// The world every section banner names, elected once per process.
static ZRBVCEL_WORLD: OnceLock<rbvcew_world::rbvcew_World> = OnceLock::new();

/// Emit one narration line verbatim to stderr.
fn zrbvcel_emit(msg: &str) {
    let mut stderr = std::io::stderr().lock();
    let _ = writeln!(
        stderr,
        "{}",
        msg, //
    );
}

/// Elect the world the section banners name — once, at a command's entry.
/// A second election is a fault: one process conducts in one world.
pub fn rbvcel_elect(world: rbvcew_world::rbvcew_World) {
    if ZRBVCEL_WORLD.set(world).is_err() {
        crate::rbvcel_fatal!("the banner world was elected twice in one process");
    }
}

/// A section header — a blank line, the elected world and the title, and a
/// rule beneath it. A banner before the election is a fault, never a banner
/// naming no world.
pub fn rbvcel_section(title: &str) {
    let world = ZRBVCEL_WORLD
        .get()
        .copied()
        .unwrap_or_else(|| crate::rbvcel_fatal!("a section banner before the world was elected"));
    zrbvcel_emit("");
    zrbvcel_emit(&format!(
        "=== [{}] {} ===",
        rbvcew_world::rbvcew_banner(world),
        title, //
    ));
}

/// A step marker — the active act, as it begins.
pub fn rbvcel_step(msg: &str) {
    zrbvcel_emit(&format!(
        ">> {}",
        msg, //
    ));
}

/// One plain indented narration line.
pub fn rbvcel_line(msg: &str) {
    zrbvcel_emit(&format!(
        "   {}",
        msg, //
    ));
}

/// A blank narration line.
pub fn rbvcel_blank() {
    zrbvcel_emit("");
}

/// A loud advisory the operator must see — a known gap, a caution.
pub fn rbvcel_warn(msg: &str) {
    zrbvcel_emit(&format!(
        "!! {}",
        msg, //
    ));
}

/// A success line closing a phase.
pub fn rbvcel_success(msg: &str) {
    zrbvcel_emit(&format!(
        "OK {}",
        msg, //
    ));
}

/// A verbatim block — no per-line decoration. For the prompt and other
/// content whose exact bytes are handed onward.
pub fn rbvcel_raw(block: &str) {
    let mut stderr = std::io::stderr().lock();
    let _ = writeln!(
        stderr,
        "{}",
        block, //
    );
}

/// The widest physical line a printed shell command may take, its indent
/// counted: a line wider than a chat pane wraps, and a wrapped line copied out
/// of the pane carries a line break into the shell (a staging push pasted so
/// on 261210 pushed nothing).
pub const RBVCEL_COMMAND_WIDTH: usize = 72;

/// The indent every printed shell command's first line stands at.
const ZRBVCEL_COMMAND_INDENT: &str = "        ";

/// The indent a continuation line between two words stands at.
const ZRBVCEL_COMMAND_CONTINUE: &str = "          ";

/// One shell command as the operator types it, its words joined into physical
/// lines of at most RBVCEL_COMMAND_WIDTH characters, indent counted. Pure.
///
/// Between two words a line breaks on ` \` and the next opens indented; a
/// word too long for a line of its own breaks inside itself on a bare `\`, the
/// rest opening at the first column, since the shell removes a backslash and
/// its newline wherever they stand outside single quotes. Pasted whole, the
/// block runs as the one command the words spell. A word is never split on
/// its own spaces: a word carrying one, such as a placeholder, stays whole
/// where it fits.
pub fn rbvcel_command_block(words: &[&str]) -> String {
    let width = RBVCEL_COMMAND_WIDTH;
    let mut lines: Vec<String> = Vec::new();
    let mut cur = ZRBVCEL_COMMAND_INDENT.to_string();
    let mut fresh = true;
    for (i, word) in words.iter().enumerate() {
        let reserve = if i + 1 == words.len() { 0 } else { 2 };
        let sep = if fresh { 0 } else { 1 };
        let len = word.chars().count();
        if cur.chars().count() + sep + len + reserve <= width {
            if !fresh {
                cur.push(' ');
            }
            cur.push_str(word);
            fresh = false;
            continue;
        }
        if !fresh {
            lines.push(format!(
                "{} \\",
                cur, //
            ));
            cur = ZRBVCEL_COMMAND_CONTINUE.to_string();
        }
        let mut rest: Vec<char> = word.chars().collect();
        while cur.chars().count() + rest.len() + reserve > width {
            let room = width - cur.chars().count() - 1;
            let chunk: String = rest.drain(..room).collect();
            lines.push(format!(
                "{}{}\\",
                cur,
                chunk, //
            ));
            cur = String::new();
        }
        cur.extend(rest);
        fresh = false;
    }
    lines.push(cur);
    lines.join("\n")
}

/// One yes-or-no question ({rbskb_prompt}, RBS0 "Human Bash Ceremony Control
/// Voicings"): shows `msg` and reads one line from `answer`, true only on `y`
/// or `yes`, case and surrounding space ignored. A decline, an empty line,
/// closed input and a failed read are all no. The answer comes from the reader
/// handed in, so a hurdle can give it.
pub fn rbvcel_ask(msg: &str, answer: &mut dyn BufRead) -> bool {
    zrbvcel_emit(&format!(
        "?? {} [y/N] ",
        msg, //
    ));
    let mut line = String::new();
    let read = answer.read_line(&mut line);
    matches!(read, Ok(n) if n > 0) && matches!(line.trim().to_lowercase().as_str(), "y" | "yes")
}

/// Interactive confirmation: rbvcel_ask on the hierophant's own stdin, fatal
/// on anything but an affirmative. Only the ostend, the docimasy's two pushes
/// into the narthex and its gauntlet stage prompt; every other worker's own
/// confirmation gate is left to fire on its own inherited stdio
/// (rbvcer_run::rbvcer_stream leaves it unmolested here).
pub fn rbvcel_confirm(msg: &str) {
    let affirmative = rbvcel_ask(msg, &mut std::io::stdin().lock());
    if !affirmative {
        crate::rbvcel_fatal!(
            "declined: {}",
            msg, //
        );
    }
}

/// The diagnostic fatal sink — prints the tagged, located message and exits 1.
/// Never returns.
#[doc(hidden)]
pub fn zrbvcel_emit_fatal(file: &str, line: u32, msg: &str) -> ! {
    {
        let mut stderr = std::io::stderr().lock();
        let _ = writeln!(
            stderr,
            "{} [{}:{}] {}",
            ZRBVCEL_FATAL_TAG,
            file,
            line,
            msg, //
        );
        let _ = stderr.flush();
    }
    std::process::exit(1);
}

/// Hard stop. Emits a located [FATAL] and exits 1 — the Rust form of the bash
/// workers' buc_die_now, used for every RBSHE `{rbskb_fatal}`.
#[macro_export]
macro_rules! rbvcel_fatal {
    ($($arg:tt)*) => {
        $crate::rbvcel_log::zrbvcel_emit_fatal(file!(), line!(), &format!($($arg)*))
    };
}
