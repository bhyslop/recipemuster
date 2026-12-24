// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// RBVCEE — epopteia: the landing reading. A chore beside the ceremony, never a
// ceremony act. It reads where each link the kit prints comes to rest in a real
// browser, headless Google Chrome driven over its debugging pipe, and proves its
// own eyes on every page by two controls: a link drawn from what the page shows,
// which must land, and a fragment standing nowhere, which must miss. Either
// control reading wrong halts it with a non-zero exit; the presence of an id is
// never taken as a landing.
//
// It has eyes for two kinds of page, and judges the kind at every load. A README
// shows a heading's own generated link, and its positive control is the last of
// them. A glossary page has no heading: it is anchored bold terms, some linking
// to others. Its mark is two facts held together: its address ends on the
// glossary's file name, and it shows an anchored bold term that a link of its
// own names. The terms alone would admit a README served without its headings,
// which carries terms of the same shape; the address alone would admit a page
// not found or a sign-in page, which is served there too. The prefix the page
// serves its ids beneath is what such a term's id carries ahead of the fragment
// that names it, one prefix for the whole page. Its positive control is its last
// term, the one furthest down, so that reaching it must move the page. A load
// that is neither kind, or not the kind its page was first judged, halts the
// reading with an exit of its own, naming the title it came to rest under.
//
// The links are the kit's own: every link call beneath Tools/rbk, its page and
// fragment evaluated by the kit's own bash over a scratch copy of the constants
// module carrying the name the reading is for, so each address is the one the
// kit prints. They are read in the real world alone, at the printed address,
// the tag, and on public main, in a fresh profile signed in to nothing, each
// load fresh as a click from a terminal makes it, and every load after the
// run's first paced behind a pause.
//
// A target is found by getElementById, by its exact value, never by a selector:
// an id holding a period reads as a class under a selector.
//
// It is withheld from delivery with the rest of this crate: a shipped home would
// put a browser in the kit. The study the method comes from is the corpus memo
// on the anchor landing probe.

use std::io::{
    Read,
    Write, //
};
use std::path::{
    Path,
    PathBuf, //
};
use std::process::{
    Child,
    ChildStdin,
    Command,
    ExitCode,
    Stdio, //
};
use std::sync::mpsc;
use std::time::{
    Duration,
    Instant, //
};

use crate::rbvcel_log;
use crate::rbvcep_repo;
use crate::rbvcer_run;
use crate::rbvcew_world;
use crate::rbvcex_expede;
use crate::rbvgeb_breviary;

// ── The kit's links ─────────────────────────────────────────

/// The call that prints a link, and where the kit's calls stand.
pub(crate) const RBVCEE_LINK_CALL: &str = "buym_link_yawp";
pub(crate) const RBVCEE_KIT_ROOT: &str = "Tools/rbk";
pub(crate) const RBVCEE_KIT_EXT: &str = "sh";

/// Build output the walk never enters.
const ZRBVCEE_SKIP_DIR: &str = "target";

/// The kit modules the link vocabulary needs sourced ahead of the constants
/// module, and the vocabulary itself.
const ZRBVCEE_BUC_COMMAND: &str = "Tools/buk/buc0/buc_command.sh";
const ZRBVCEE_BUYM_YELP: &str = "Tools/buk/buy0/buym_yelp.sh";
const ZRBVCEE_VOCABULARY: &str = "Tools/rbk/rby0/rbyc_common.sh";

/// The scratch copy of the constants module the kit's bash reads.
const ZRBVCEE_SCRATCH_MODULE: &str = "epopteia_constants.sh";

/// The ref public main is read at after a promotion.
pub(crate) const RBVCEE_MAIN_REF: &str = "main";

/// The path segment between a repository's address and the ref a page is read at.
pub(crate) const RBVCEE_BLOB: &str = "/blob/";

/// The fragment the negative control reads: in the ruled form, and standing
/// nowhere on any page.
pub(crate) const RBVCEE_NOWHERE: &str = "rb.epopteianowhere";

/// One call that prints a link, its first two arguments as written: the page
/// address and the fragment, each still quoted for the kit's bash to evaluate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct rbvcee_Call {
    pub(crate) file: String,
    pub(crate) line: usize,
    pub(crate) page: String,
    pub(crate) fragment: String,
}

/// Whether an argument as written is one the kit's bash may be handed: a quoted
/// word of letters, digits and the marks a constant reference and an address
/// carry, so a call's text can never run as a command.
pub(crate) fn rbvcee_argument_admitted(argument: &str) -> bool {
    let Some(inner) = argument.strip_prefix('"').and_then(|a| a.strip_suffix('"')) else {
        return false;
    };
    !inner.is_empty()
        && inner
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_${}/.#-:".contains(c))
}

/// Every link call in one Bash text, as the kit's link sweep reads one: the call
/// standing as a command word, on a line that is no comment. A call whose first
/// two arguments the kit's bash may not be handed is a refusal naming its line.
pub(crate) fn rbvcee_calls(file: &str, text: &str) -> Result<Vec<rbvcee_Call>, String> {
    let mut calls = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim_start().starts_with('#') {
            continue;
        }
        for (at, _) in line.match_indices(RBVCEE_LINK_CALL) {
            let before = line[..at].chars().next_back();
            let after = line[at + RBVCEE_LINK_CALL.len()..].chars().next();
            let opens = before.map_or(true, |c| c.is_whitespace() || ";&|({".contains(c));
            let closes = after.is_some_and(|c| c.is_whitespace());
            if !(opens && closes) {
                continue;
            }
            let fields: Vec<&str> = line[at..].split_whitespace().collect();
            let page = fields.get(1).copied().unwrap_or_default();
            let fragment = fields
                .get(2)
                .map(|f| f.trim_end_matches(';'))
                .unwrap_or_default();
            if !rbvcee_argument_admitted(page) || !rbvcee_argument_admitted(fragment) {
                return Err(format!(
                    "{}:{}: a link call whose page {:?} or fragment {:?} is no quoted word the kit's bash may evaluate",
                    file,
                    index + 1,
                    page,
                    fragment, //
                ));
            }
            calls.push(rbvcee_Call {
                file: file.to_string(),
                line: index + 1,
                page: page.to_string(),
                fragment: fragment.to_string(),
            });
        }
    }
    Ok(calls)
}

/// The script the kit's bash runs: the vocabulary kindled over the scratch
/// constants module with no override, then the README's directory, then one line
/// per call joining page and fragment exactly as the link call joins them.
pub(crate) fn rbvcee_script(calls: &[rbvcee_Call]) -> String {
    let mut script = String::from(
        "set -euo pipefail\n\
         unset BURD_BURD_FILE\n\
         source \"$1/Tools/buk/buc0/buc_command.sh\"\n\
         source \"$1/Tools/buk/buy0/buym_yelp.sh\"\n\
         source \"$2\"\n\
         source \"$1/Tools/rbk/rby0/rbyc_common.sh\"\n\
         buym_plain\n\
         RBRR_PUBLIC_DOCS_URL=''\n\
         zrbyc_kindle\n\
         printf '%s\\n' \"${RBYC_DOCS_BASE}\"\n",
    );
    for call in calls {
        script.push_str(&format!(
            "# {}:{}\nprintf '%s#%s\\n' {} {}\n",
            call.file,
            call.line,
            call.page,
            call.fragment, //
        ));
    }
    script
}

/// The repository address the kit prints, its docs base with the ref the base
/// carries struck from its end.
pub(crate) fn rbvcee_repository_of(docs_base: &str, name: &str) -> Result<String, String> {
    let tail = format!(
        "{}{}",
        RBVCEE_BLOB,
        name, //
    );
    docs_base
        .strip_suffix(&tail)
        .map(|r| r.to_string())
        .ok_or_else(|| {
            format!(
                "the kit's docs base {} does not end at the name it was given, {}",
                docs_base,
                name, //
            )
        })
}

/// One printed link moved onto the repository and ref it is read at: the page
/// beneath the ref and the fragment are kept as printed.
pub(crate) fn rbvcee_relocate(
    link: &str,
    printed_repository: &str,
    name: &str,
    read_repository: &str,
    read_ref: &str,
) -> Result<String, String> {
    let printed = format!(
        "{}{}{}/",
        printed_repository,
        RBVCEE_BLOB,
        name, //
    );
    let rest = link.strip_prefix(&printed).ok_or_else(|| {
        format!(
            "the printed link {} does not open beneath {}",
            link,
            printed, //
        )
    })?;
    Ok(format!(
        "{}{}{}/{}",
        read_repository,
        RBVCEE_BLOB,
        read_ref,
        rest, //
    ))
}

/// A link parted into its page and its fragment, or a refusal where it carries
/// none.
pub(crate) fn rbvcee_parted(link: &str) -> Result<(String, String), String> {
    match link.split_once('#') {
        Some((page, fragment)) if !page.is_empty() && !fragment.is_empty() => {
            Ok((page.to_string(), fragment.to_string()))
        }
        _ => Err(format!(
            "the link {} carries no page and fragment",
            link, //
        )),
    }
}

// ── The judgment ────────────────────────────────────────────

/// Where one reading came to rest: the address loaded, its fragment, whether the
/// load event came, whether an element carries the fragment's id, that element's
/// top in the viewport, the scroll, and the viewport's height; and what the page
/// showed of itself, the fragment of its last heading's own link, empty where it
/// showed none, the prefix that link's id carries, and its title; and, in page
/// order, the ids of its anchored bold terms as served, and the fragments its
/// links into itself name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct rbvcee_Reading {
    pub(crate) url: String,
    pub(crate) fragment: String,
    pub(crate) loaded: bool,
    pub(crate) found: bool,
    pub(crate) top: Option<i64>,
    pub(crate) scroll_y: i64,
    pub(crate) inner_height: i64,
    pub(crate) heading: String,
    pub(crate) prefix: String,
    pub(crate) title: String,
    pub(crate) terms: Vec<String>,
    pub(crate) links: Vec<String>,
}

/// The exit a reading gives where a page served is of neither kind, or not of
/// the kind it was first judged: apart from the halt a wrong control gives and
/// from a missed link's, so a caller tells a page withheld from this reading
/// from both.
pub(crate) const RBVCEE_NOT_README_EXIT: u8 = 3;

/// A refusal that ends the reading with an exit of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct rbvcee_Refusal {
    pub(crate) exit: u8,
    pub(crate) said: String,
}

/// A page served is the README where it shows a heading link of its own; a page
/// that shows none is refused, naming the title it came to rest under, before
/// any control or link of it is judged. Pure.
pub(crate) fn rbvcee_readme_judged(reading: &rbvcee_Reading) -> Result<(), rbvcee_Refusal> {
    if !reading.heading.is_empty() {
        return Ok(());
    }
    Err(rbvcee_Refusal {
        exit: RBVCEE_NOT_README_EXIT,
        said: format!(
            "{} came to rest titled {:?} and shows no heading link of its own: the page served is no README, so nothing on it is read",
            reading.url,
            reading.title, //
        ),
    })
}

/// The file name a glossary page's address ends on.
pub(crate) const RBVCEE_GLOSSARY_FILE: &str = "GLOSSARY.md";

/// The kinds of page the reading has eyes for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum rbvcee_Kind {
    Readme,
    Glossary,
}

/// What a page judged of one kind gives the reading: its kind, the fragment its
/// positive control reads, and the prefix it serves its ids beneath.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct rbvcee_Sight {
    pub(crate) kind: rbvcee_Kind,
    pub(crate) control: String,
    pub(crate) prefix: String,
}

/// Whether an address, its fragment aside, opens a glossary page's file: half of
/// a glossary page's mark, and never the whole of it. Pure.
pub(crate) fn rbvcee_glossary_addressed(url: &str) -> bool {
    let page = url.split('#').next().unwrap_or_default();
    page.rsplit('/').next() == Some(RBVCEE_GLOSSARY_FILE)
}

/// The sight of a glossary page, or none where the reading does not bear its
/// mark: the address, and a term the page's own links name. Every term so named
/// must carry one same prefix, and the control is the last term beneath it.
fn zrbvcee_glossary_sight(reading: &rbvcee_Reading) -> Option<rbvcee_Sight> {
    if !rbvcee_glossary_addressed(&reading.url) {
        return None;
    }
    let mut prefixes = reading
        .links
        .iter()
        .filter(|link| !link.is_empty())
        .flat_map(|link| {
            reading
                .terms
                .iter()
                .filter_map(move |term| term.strip_suffix(link.as_str()))
        });
    let prefix = prefixes.next()?;
    if prefixes.any(|other| other != prefix) {
        return None;
    }
    let control = reading
        .terms
        .iter()
        .rev()
        .filter_map(|term| term.strip_prefix(prefix))
        .find(|fragment| !fragment.is_empty())?;
    Some(rbvcee_Sight {
        kind: rbvcee_Kind::Glossary,
        control: control.to_string(),
        prefix: prefix.to_string(),
    })
}

/// The kind of page a load shows, with what its controls and links are read by:
/// a README by its heading link, a glossary page by its mark, and any other page
/// refused, naming the title it came to rest under. Pure.
pub(crate) fn rbvcee_kind_judged(
    reading: &rbvcee_Reading,
) -> Result<rbvcee_Sight, rbvcee_Refusal> {
    let refusal = match rbvcee_readme_judged(reading) {
        Ok(()) => {
            return Ok(rbvcee_Sight {
                kind: rbvcee_Kind::Readme,
                control: reading.heading.clone(),
                prefix: reading.prefix.clone(),
            });
        }
        Err(refusal) => refusal,
    };
    if !rbvcee_glossary_addressed(&reading.url) {
        return Err(refusal);
    }
    zrbvcee_glossary_sight(reading).ok_or_else(|| rbvcee_Refusal {
        exit: RBVCEE_NOT_README_EXIT,
        said: format!(
            "{} came to rest titled {:?} and shows neither a heading link of its own nor anchored terms its own links name beneath one prefix: the page served is neither a README nor a glossary page, so nothing on it is read",
            reading.url,
            reading.title, //
        ),
    })
}

/// A later load of a page must show the kind its first load was judged; one that
/// shows the other kind, or neither, is refused. Pure.
pub(crate) fn rbvcee_kind_held(
    first: rbvcee_Kind,
    reading: &rbvcee_Reading,
) -> Result<(), rbvcee_Refusal> {
    let now = rbvcee_kind_judged(reading)?.kind;
    if now == first {
        return Ok(());
    }
    Err(rbvcee_Refusal {
        exit: RBVCEE_NOT_README_EXIT,
        said: format!(
            "{} came to rest titled {:?} and reads as {:?}, where its page's first load read as {:?}: the page served changed between loads, so nothing on it is read",
            reading.url,
            reading.title,
            now,
            first, //
        ),
    })
}

/// The least pause before every page load save the run's first.
pub(crate) const RBVCEE_LOAD_PAUSE: Duration = Duration::from_secs(10);

/// How long to wait before a load, given how many loads the run has made: none
/// before its first, the whole pause before each after it. Pure.
pub(crate) fn rbvcee_pause_before(loads_made: usize) -> Duration {
    match loads_made {
        0 => Duration::ZERO,
        _ => RBVCEE_LOAD_PAUSE,
    }
}

/// How far above the viewport's head a target may stand and still read as come
/// to rest there.
pub(crate) const RBVCEE_TOP_SLACK: i64 = 10;

/// A link lands where its page loaded and the element carrying its id stands in
/// the viewport once the scroll has settled. A target github.com centres reads as
/// landed; one left below the viewport, as an id seated in a heading with
/// capitals is, reads as missed.
pub(crate) fn rbvcee_landed(reading: &rbvcee_Reading) -> bool {
    match (reading.loaded, reading.found, reading.top) {
        (true, true, Some(top)) => top >= -RBVCEE_TOP_SLACK && top < reading.inner_height,
        _ => false,
    }
}

/// The two controls of one page, judged before any link of it is trusted: the
/// positive must land, and land by moving the page, and the negative must miss.
/// Either reading wrong is the refusal that halts the tool.
pub(crate) fn rbvcee_controls(
    positive: &rbvcee_Reading,
    negative: &rbvcee_Reading,
) -> Result<(), String> {
    if !rbvcee_landed(positive) || positive.scroll_y <= 0 {
        return Err(format!(
            "the positive control did not land: {} came to rest at scroll {} with its target {}, so this browser's reading cannot be trusted",
            positive.url,
            positive.scroll_y,
            zrbvcee_target_said(positive), //
        ));
    }
    if rbvcee_landed(negative) {
        return Err(format!(
            "the negative control landed: {} read as landed, though its fragment {} stands nowhere, so this browser's reading cannot be trusted",
            negative.url,
            negative.fragment, //
        ));
    }
    Ok(())
}

fn zrbvcee_target_said(reading: &rbvcee_Reading) -> String {
    match (reading.loaded, reading.found, reading.top) {
        (false, _, _) => "never loaded".to_string(),
        (true, false, _) => "absent".to_string(),
        (true, true, Some(top)) => format!(
            "at {} in a viewport of {}",
            top,
            reading.inner_height, //
        ),
        (true, true, None) => "unmeasured".to_string(),
    }
}

/// One line of the report for a reading.
pub(crate) fn rbvcee_report_line(reading: &rbvcee_Reading) -> String {
    format!(
        "{}  scroll {}  target {}  {}",
        if rbvcee_landed(reading) {
            "landed"
        } else {
            "missed"
        },
        reading.scroll_y,
        zrbvcee_target_said(reading),
        reading.url, //
    )
}

// ── A JSON reader ───────────────────────────────────────────

/// A JSON value, read whole. The debugging pipe answers in JSON and this crate
/// carries no parser, so this one reads the grammar and nothing past it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum rbvcee_Json {
    Null,
    Flag(bool),
    Number(f64),
    Text(String),
    List(Vec<rbvcee_Json>),
    Map(Vec<(String, rbvcee_Json)>),
}

impl rbvcee_Json {
    /// A map's member by key.
    pub(crate) fn rbvcee_get(&self, key: &str) -> Option<&rbvcee_Json> {
        match self {
            rbvcee_Json::Map(members) => members.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// A text value's text.
    pub(crate) fn rbvcee_text(&self) -> Option<&str> {
        match self {
            rbvcee_Json::Text(t) => Some(t),
            _ => None,
        }
    }

    /// A number value, as a whole number where it is one.
    pub(crate) fn rbvcee_whole(&self) -> Option<i64> {
        match self {
            rbvcee_Json::Number(n) if n.fract() == 0.0 => Some(*n as i64),
            _ => None,
        }
    }
}

/// Read one JSON value filling the whole text, whitespace aside.
pub(crate) fn rbvcee_json(text: &str) -> Result<rbvcee_Json, String> {
    let bytes = text.as_bytes();
    let mut at = 0usize;
    let value = zrbvcee_value(bytes, &mut at)?;
    zrbvcee_space(bytes, &mut at);
    if at != bytes.len() {
        return Err(format!(
            "JSON text runs on past its value at byte {}",
            at, //
        ));
    }
    Ok(value)
}

fn zrbvcee_space(bytes: &[u8], at: &mut usize) {
    while *at < bytes.len() && matches!(bytes[*at], b' ' | b'\t' | b'\n' | b'\r') {
        *at += 1;
    }
}

fn zrbvcee_word(
    bytes: &[u8],
    at: &mut usize,
    word: &str,
    value: rbvcee_Json,
) -> Result<rbvcee_Json, String> {
    if bytes[*at..].starts_with(word.as_bytes()) {
        *at += word.len();
        Ok(value)
    } else {
        Err(format!(
            "JSON: an unknown word at byte {}",
            at, //
        ))
    }
}

fn zrbvcee_value(bytes: &[u8], at: &mut usize) -> Result<rbvcee_Json, String> {
    zrbvcee_space(bytes, at);
    let Some(&lead) = bytes.get(*at) else {
        return Err("JSON: the text ends where a value is owed".to_string());
    };
    match lead {
        b'n' => zrbvcee_word(bytes, at, "null", rbvcee_Json::Null),
        b't' => zrbvcee_word(bytes, at, "true", rbvcee_Json::Flag(true)),
        b'f' => zrbvcee_word(bytes, at, "false", rbvcee_Json::Flag(false)),
        b'"' => zrbvcee_string(bytes, at).map(rbvcee_Json::Text),
        b'[' => {
            *at += 1;
            let mut items = Vec::new();
            zrbvcee_space(bytes, at);
            if bytes.get(*at) == Some(&b']') {
                *at += 1;
                return Ok(rbvcee_Json::List(items));
            }
            loop {
                items.push(zrbvcee_value(bytes, at)?);
                zrbvcee_space(bytes, at);
                match bytes.get(*at) {
                    Some(b',') => *at += 1,
                    Some(b']') => {
                        *at += 1;
                        return Ok(rbvcee_Json::List(items));
                    }
                    _ => {
                        return Err(format!(
                            "JSON: a list unclosed at byte {}",
                            at, //
                        ));
                    }
                }
            }
        }
        b'{' => {
            *at += 1;
            let mut members = Vec::new();
            zrbvcee_space(bytes, at);
            if bytes.get(*at) == Some(&b'}') {
                *at += 1;
                return Ok(rbvcee_Json::Map(members));
            }
            loop {
                zrbvcee_space(bytes, at);
                if bytes.get(*at) != Some(&b'"') {
                    return Err(format!(
                        "JSON: a key owed at byte {}",
                        at, //
                    ));
                }
                let key = zrbvcee_string(bytes, at)?;
                zrbvcee_space(bytes, at);
                if bytes.get(*at) != Some(&b':') {
                    return Err(format!(
                        "JSON: a colon owed at byte {}",
                        at, //
                    ));
                }
                *at += 1;
                let value = zrbvcee_value(bytes, at)?;
                members.push((key, value));
                zrbvcee_space(bytes, at);
                match bytes.get(*at) {
                    Some(b',') => *at += 1,
                    Some(b'}') => {
                        *at += 1;
                        return Ok(rbvcee_Json::Map(members));
                    }
                    _ => {
                        return Err(format!(
                            "JSON: a map unclosed at byte {}",
                            at, //
                        ));
                    }
                }
            }
        }
        b'-' | b'0'..=b'9' => {
            let start = *at;
            while *at < bytes.len()
                && matches!(bytes[*at], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
            {
                *at += 1;
            }
            let digits = std::str::from_utf8(&bytes[start..*at]).unwrap_or_default();
            digits.parse::<f64>().map(rbvcee_Json::Number).map_err(|_| {
                format!(
                    "JSON: no number at byte {}",
                    start, //
                )
            })
        }
        _ => Err(format!(
            "JSON: no value opens at byte {}",
            at, //
        )),
    }
}

fn zrbvcee_hex4(bytes: &[u8], at: usize) -> Result<u32, String> {
    let digits = bytes
        .get(at..at + 4)
        .and_then(|d| std::str::from_utf8(d).ok())
        .ok_or_else(|| "JSON: a short unicode escape".to_string())?;
    u32::from_str_radix(digits, 16).map_err(|_| "JSON: a unicode escape that is no hex".to_string())
}

fn zrbvcee_string(bytes: &[u8], at: &mut usize) -> Result<String, String> {
    *at += 1;
    let mut out: Vec<u8> = Vec::new();
    loop {
        let Some(&b) = bytes.get(*at) else {
            return Err("JSON: a string unclosed".to_string());
        };
        *at += 1;
        match b {
            b'"' => break,
            b'\\' => {
                let Some(&e) = bytes.get(*at) else {
                    return Err("JSON: an escape unclosed".to_string());
                };
                *at += 1;
                let c = match e {
                    b'"' => '"',
                    b'\\' => '\\',
                    b'/' => '/',
                    b'b' => '\u{8}',
                    b'f' => '\u{c}',
                    b'n' => '\n',
                    b'r' => '\r',
                    b't' => '\t',
                    b'u' => {
                        let high = zrbvcee_hex4(bytes, *at)?;
                        *at += 4;
                        let code = if (0xD800..0xDC00).contains(&high)
                            && bytes.get(*at) == Some(&b'\\')
                            && bytes.get(*at + 1) == Some(&b'u')
                        {
                            let low = zrbvcee_hex4(bytes, *at + 2)?;
                            *at += 6;
                            0x10000 + ((high - 0xD800) << 10) + (low.wrapping_sub(0xDC00) & 0x3FF)
                        } else {
                            high
                        };
                        char::from_u32(code).unwrap_or('\u{FFFD}')
                    }
                    _ => return Err("JSON: an unknown escape".to_string()),
                };
                let mut buf = [0u8; 4];
                out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
            }
            _ => out.push(b),
        }
    }
    String::from_utf8(out).map_err(|_| "JSON: a string that is no UTF-8".to_string())
}

/// A text quoted as a JSON string.
pub(crate) fn rbvcee_quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!(
                "\\u{:04x}",
                c as u32, //
            )),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

// ── The election ────────────────────────────────────────────

/// Elect the ref from the arguments that follow the command: exactly two, the
/// world, which must be the agora, and the ref the reading is for, the public
/// name just tagged or main. A missing or extra argument, an unknown word, the
/// palaestra and a ref out of shape each refuse. Pure.
pub fn rbvcee_elect(command: &str, args: &[String]) -> Result<String, String> {
    let conductor = rbvgeb_breviary::RBVGEB_HIEROPHANT_BASE;
    let agora = rbvgeb_breviary::RBVGEB_AGORA_BASE;
    let [word, reference] = args else {
        return Err(format!(
            "{} {}: name a world and a ref, exactly two arguments: the {} and the public name just tagged, or main",
            conductor,
            command,
            agora, //
        ));
    };
    match rbvcew_world::rbvcew_from_word(word) {
        Some(rbvcew_world::rbvcew_World::Agora) => {}
        Some(rbvcew_world::rbvcew_World::Palaestra) => {
            return Err(format!(
                "{} {}: the {} holds no page this reading reads — this door conducts in the {} alone",
                conductor,
                command,
                word,
                agora, //
            ));
        }
        None => {
            return Err(format!(
                "{} {}: unknown world '{}' — this door conducts in the {} alone",
                conductor,
                command,
                word,
                agora, //
            ));
        }
    }
    let shaped = !reference.is_empty()
        && !reference.starts_with('-')
        && reference
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c));
    if !shaped {
        return Err(format!(
            "{} {}: the ref {:?} is out of shape: letters, digits, periods, hyphens and underscores, not opening on a hyphen",
            conductor,
            command,
            reference, //
        ));
    }
    Ok(reference.clone())
}

// ── The dispatch's values ───────────────────────────────────

/// The dispatch values the door hands in.
pub(crate) const RBVCEE_ENV_TEMP_DIR: &str = "BURD_TEMP_DIR";
pub(crate) const RBVCEE_ENV_OUTPUT_DIR: &str = "BURD_OUTPUT_DIR";

/// The colophon of the landing reading's door.
pub(crate) const RBVCEE_READING_COLOPHON: &str = "rbvw-l";

/// A dispatch value the door hands in, or fatal naming the door.
pub(crate) fn rbvcee_env(name: &str) -> String {
    match std::env::var(name) {
        Ok(v) if !v.is_empty() => v,
        _ => crate::rbvcel_fatal!(
            "{} is not set: launch through the withheld door {}, which hands it in",
            name,
            RBVCEE_READING_COLOPHON, //
        ),
    }
}

// ── The browser ─────────────────────────────────────────────

/// The browser program for this platform: Chrome's own name on the Linux search
/// path, and the program inside its bundle on macOS.
#[cfg(target_os = "linux")]
pub(crate) fn rbvcee_program() -> Result<PathBuf, String> {
    use std::os::unix::fs::PermissionsExt;
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .map(|dir| dir.join("google-chrome"))
        .find(|candidate| {
            std::fs::metadata(candidate)
                .map(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
                .unwrap_or(false)
        })
        .ok_or_else(|| {
            "no browser stands: google-chrome is on no folder of the search path; install Google Chrome".to_string()
        })
}

#[cfg(target_os = "macos")]
pub(crate) fn rbvcee_program() -> Result<PathBuf, String> {
    let program = PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome");
    match program.is_file() {
        true => Ok(program),
        false => Err(format!(
            "no browser stands: nothing is at {}; install Google Chrome in the system's applications folder",
            program.display(), //
        )),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn rbvcee_program() -> Result<PathBuf, String> {
    Err("no browser stands: the landing reading knows Linux and macOS alone".to_string())
}

/// How the profile keeps what it stores on disk: a store of the browser's own,
/// so no key service the desktop offers is asked for anything.
#[cfg(target_os = "macos")]
pub(crate) const RBVCEE_STORE_SWITCH: &str = "--use-mock-keychain";
#[cfg(not(target_os = "macos"))]
pub(crate) const RBVCEE_STORE_SWITCH: &str = "--password-store=basic";

/// The viewport every reading is made in.
pub(crate) const RBVCEE_VIEW_WIDTH: i64 = 1280;
pub(crate) const RBVCEE_VIEW_HEIGHT: i64 = 900;

/// The switches every launch carries beside the fresh profile it reads in.
pub(crate) fn rbvcee_profile_switches(profile: &Path) -> Vec<String> {
    vec![
        format!(
            "--user-data-dir={}",
            profile.display(), //
        ),
        RBVCEE_STORE_SWITCH.to_string(),
        "--no-first-run".to_string(),
        "--no-default-browser-check".to_string(),
    ]
}

/// Moves the shell's standard input to descriptor 3, where the browser reads its
/// commands, and its standard output to descriptor 4, where it answers, then
/// runs the browser in the shell's place.
const ZRBVCEE_PIPE_WRAP: &str = "exec 3<&0 4>&1 0</dev/null 1>/dev/null; exec \"$0\" \"$@\"";

/// How long a load, a command and a settling may take.
const ZRBVCEE_LOAD_WAIT: Duration = Duration::from_secs(45);
const ZRBVCEE_COMMAND_WAIT: Duration = Duration::from_secs(30);
const ZRBVCEE_SETTLE_LEAST: Duration = Duration::from_millis(2500);
const ZRBVCEE_SETTLE_STILL: Duration = Duration::from_millis(2500);
const ZRBVCEE_SETTLE_MOST: Duration = Duration::from_secs(20);
const ZRBVCEE_SETTLE_POLL: Duration = Duration::from_millis(250);

/// The reading made in the page once it settles: the element carrying the
/// fragment's id, by its exact value, bare or under the prefix the page serves
/// its ids beneath, which the positive control read off the page.
const ZRBVCEE_READ_JS: &str = r#"((fragment, served) => {
  const target = document.getElementById(fragment) || document.getElementById(served + fragment);
  const rect = target ? target.getBoundingClientRect() : null;
  return JSON.stringify({
    scrollY: Math.round(window.scrollY),
    innerHeight: Math.round(window.innerHeight),
    found: target !== null,
    top: rect ? Math.round(rect.top) : null
  });
})"#;

/// The positive control's fragment, and the prefix the page serves its ids
/// beneath: the last heading's own generated link on the page, an anchor whose
/// link is a fragment its own id ends on, so reaching it moves the page
/// furthest; what its id carries ahead of the fragment is the served prefix,
/// empty where the page serves ids bare.
const ZRBVCEE_HEADING_JS: &str = r##"(() => {
  let found = { fragment: "", served: "", title: document.title };
  for (const link of document.links) {
    const href = link.getAttribute("href") || "";
    const fragment = href.startsWith("#") ? href.slice(1) : "";
    if (fragment && link.id && link.id.endsWith(fragment)) {
      found = { fragment: fragment, served: link.id.slice(0, link.id.length - fragment.length), title: document.title };
    }
  }
  return JSON.stringify(found);
})"##;

/// What a glossary page is judged by: the ids of the empty anchors standing
/// directly ahead of bold text, whitespace aside, and the fragments of the links
/// the page makes into itself, each in page order.
const ZRBVCEE_TERMS_JS: &str = r##"(() => {
  const here = location.href.split("#")[0];
  const terms = [];
  for (const anchor of document.getElementsByTagName("a")) {
    let next = anchor.nextSibling;
    while (next && next.nodeType === Node.TEXT_NODE && !next.data.trim()) next = next.nextSibling;
    if (anchor.id && !anchor.textContent.trim() && next && next.nodeName === "STRONG") terms.push(anchor.id);
  }
  const links = [];
  for (const link of document.links) {
    if (link.hash && link.href.split("#")[0] === here) links.push(link.hash.slice(1));
  }
  return JSON.stringify({ terms: terms, links: links });
})"##;

/// A headless browser on its debugging pipe.
struct zrbvcee_Browser {
    child: Child,
    commands: ChildStdin,
    answers: mpsc::Receiver<Vec<u8>>,
    next_id: u64,
    events: Vec<rbvcee_Json>,
    agent: String,
    loads: usize,
}

impl zrbvcee_Browser {
    fn zrbvcee_launch(profile: &Path) -> Result<zrbvcee_Browser, String> {
        let program = rbvcee_program()?;
        let mut args: Vec<String> = vec![
            "-c".to_string(),
            ZRBVCEE_PIPE_WRAP.to_string(),
            program.display().to_string(),
            "--headless=new".to_string(),
            "--remote-debugging-pipe".to_string(),
            "--disable-gpu".to_string(),
            format!(
                "--window-size={},{}",
                RBVCEE_VIEW_WIDTH,
                RBVCEE_VIEW_HEIGHT, //
            ),
        ];
        args.extend(rbvcee_profile_switches(profile));
        args.push("about:blank".to_string());
        let mut child = Command::new("bash")
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                format!(
                    "cannot launch the browser: {}",
                    e, //
                )
            })?;
        let commands = child
            .stdin
            .take()
            .ok_or_else(|| "the browser's command pipe did not open".to_string())?;
        let mut replies = child
            .stdout
            .take()
            .ok_or_else(|| "the browser's answer pipe did not open".to_string())?;
        let (sender, answers) = mpsc::channel();
        std::thread::spawn(move || {
            let mut held: Vec<u8> = Vec::new();
            let mut chunk = [0u8; 65536];
            loop {
                let n = match replies.read(&mut chunk) {
                    Ok(0) | Err(_) => return,
                    Ok(n) => n,
                };
                held.extend_from_slice(&chunk[..n]);
                while let Some(end) = held.iter().position(|b| *b == 0) {
                    let message: Vec<u8> = held.drain(..=end).collect();
                    if sender.send(message[..message.len() - 1].to_vec()).is_err() {
                        return;
                    }
                }
            }
        });
        let mut browser = zrbvcee_Browser {
            child,
            commands,
            answers,
            next_id: 0,
            events: Vec::new(),
            agent: String::new(),
            loads: 0,
        };
        let version = browser.zrbvcee_send("Browser.getVersion", "{}", None)?;
        browser.agent = version
            .rbvcee_get("userAgent")
            .and_then(|a| a.rbvcee_text())
            .unwrap_or_default()
            .replace("HeadlessChrome", "Chrome");
        Ok(browser)
    }

    fn zrbvcee_take(&mut self, until: Instant) -> Result<Option<rbvcee_Json>, String> {
        let left = until.saturating_duration_since(Instant::now());
        match self.answers.recv_timeout(left) {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes).into_owned();
                rbvcee_json(&text).map(Some)
            }
            Err(mpsc::RecvTimeoutError::Timeout) => Ok(None),
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                Err("the browser closed its answer pipe".to_string())
            }
        }
    }

    fn zrbvcee_send(
        &mut self,
        method: &str,
        params: &str,
        session: Option<&str>,
    ) -> Result<rbvcee_Json, String> {
        self.next_id += 1;
        let id = self.next_id;
        let session_part = match session {
            Some(s) => format!(
                ",\"sessionId\":{}",
                rbvcee_quoted(s), //
            ),
            None => String::new(),
        };
        let message = format!(
            "{{\"id\":{},\"method\":{},\"params\":{}{}}}",
            id,
            rbvcee_quoted(method),
            params,
            session_part, //
        );
        self.commands
            .write_all(message.as_bytes())
            .and_then(|_| self.commands.write_all(&[0]))
            .map_err(|e| {
                format!(
                    "cannot send {} to the browser: {}",
                    method,
                    e, //
                )
            })?;
        let until = Instant::now() + ZRBVCEE_COMMAND_WAIT;
        loop {
            let Some(message) = self.zrbvcee_take(until)? else {
                return Err(format!(
                    "the browser did not answer {} in time",
                    method, //
                ));
            };
            match message.rbvcee_get("id").and_then(|i| i.rbvcee_whole()) {
                Some(got) if got == id as i64 => {
                    if let Some(error) = message.rbvcee_get("error") {
                        return Err(format!(
                            "{}: the browser refused: {:?}",
                            method,
                            error, //
                        ));
                    }
                    return Ok(message
                        .rbvcee_get("result")
                        .cloned()
                        .unwrap_or(rbvcee_Json::Null));
                }
                Some(_) => {}
                None => self.events.push(message),
            }
        }
    }

    fn zrbvcee_await_event(
        &mut self,
        method: &str,
        session: &str,
        wait: Duration,
    ) -> Result<bool, String> {
        let until = Instant::now() + wait;
        loop {
            let held = self.events.iter().position(|e| {
                e.rbvcee_get("method").and_then(|m| m.rbvcee_text()) == Some(method)
                    && e.rbvcee_get("sessionId").and_then(|s| s.rbvcee_text()) == Some(session)
            });
            if let Some(at) = held {
                self.events.remove(at);
                return Ok(true);
            }
            match self.zrbvcee_take(until)? {
                Some(message) => {
                    if message.rbvcee_get("id").is_none() {
                        self.events.push(message);
                    }
                }
                None => return Ok(false),
            }
        }
    }

    fn zrbvcee_evaluate(
        &mut self,
        session: &str,
        expression: &str,
        awaited: bool,
    ) -> Result<rbvcee_Json, String> {
        let params = format!(
            "{{\"expression\":{},\"returnByValue\":true,\"awaitPromise\":{}}}",
            rbvcee_quoted(expression),
            awaited, //
        );
        let result = self.zrbvcee_send("Runtime.evaluate", &params, Some(session))?;
        if let Some(thrown) = result.rbvcee_get("exceptionDetails") {
            let said = thrown
                .rbvcee_get("exception")
                .and_then(|e| e.rbvcee_get("description"))
                .and_then(|d| d.rbvcee_text())
                .or_else(|| thrown.rbvcee_get("text").and_then(|t| t.rbvcee_text()))
                .unwrap_or("no description");
            return Err(format!(
                "the page's script threw: {}",
                said, //
            ));
        }
        Ok(result
            .rbvcee_get("result")
            .and_then(|r| r.rbvcee_get("value"))
            .cloned()
            .unwrap_or(rbvcee_Json::Null))
    }

    /// A new tab, sized and speaking as an ordinary browser, and its session.
    fn zrbvcee_tab_open(&mut self) -> Result<(String, String), String> {
        let created =
            self.zrbvcee_send("Target.createTarget", "{\"url\":\"about:blank\"}", None)?;
        let target = created
            .rbvcee_get("targetId")
            .and_then(|t| t.rbvcee_text())
            .ok_or_else(|| "the browser made no tab".to_string())?
            .to_string();
        let attach = format!(
            "{{\"targetId\":{},\"flatten\":true}}",
            rbvcee_quoted(&target), //
        );
        let attached = self.zrbvcee_send("Target.attachToTarget", &attach, None)?;
        let session = attached
            .rbvcee_get("sessionId")
            .and_then(|s| s.rbvcee_text())
            .ok_or_else(|| "the browser gave the tab no session".to_string())?
            .to_string();
        self.zrbvcee_send("Page.enable", "{}", Some(&session))?;
        self.zrbvcee_send("Runtime.enable", "{}", Some(&session))?;
        self.zrbvcee_send("Network.enable", "{}", Some(&session))?;
        let agent = format!(
            "{{\"userAgent\":{}}}",
            rbvcee_quoted(&self.agent), //
        );
        self.zrbvcee_send("Network.setUserAgentOverride", &agent, Some(&session))?;
        let metrics = format!(
            "{{\"width\":{},\"height\":{},\"deviceScaleFactor\":1,\"mobile\":false}}",
            RBVCEE_VIEW_WIDTH,
            RBVCEE_VIEW_HEIGHT, //
        );
        self.zrbvcee_send(
            "Emulation.setDeviceMetricsOverride",
            &metrics,
            Some(&session),
        )?;
        Ok((target, session))
    }

    fn zrbvcee_tab_shut(&mut self, target: &str) {
        let params = format!(
            "{{\"targetId\":{}}}",
            rbvcee_quoted(target), //
        );
        let _ = self.zrbvcee_send("Target.closeTarget", &params, None);
        self.events.clear();
    }

    /// Load an address and wait for its load event, after the pause the run's
    /// loads so far call for.
    fn zrbvcee_load(&mut self, session: &str, url: &str) -> Result<bool, String> {
        std::thread::sleep(rbvcee_pause_before(self.loads));
        self.loads += 1;
        self.events.clear();
        let params = format!(
            "{{\"url\":{}}}",
            rbvcee_quoted(url), //
        );
        self.zrbvcee_send("Page.navigate", &params, Some(session))?;
        self.zrbvcee_await_event("Page.loadEventFired", session, ZRBVCEE_LOAD_WAIT)
    }

    /// Poll the scroll until it has stood still long enough with the least wait
    /// passed, or the most wait is spent.
    fn zrbvcee_settle(&mut self, session: &str) -> Result<(), String> {
        let start = Instant::now();
        let mut last: Option<i64> = None;
        let mut since = Instant::now();
        loop {
            let y = self
                .zrbvcee_evaluate(session, "Math.round(window.scrollY)", false)?
                .rbvcee_whole();
            if y != last {
                last = y;
                since = Instant::now();
            }
            let spent = start.elapsed();
            let still = spent >= ZRBVCEE_SETTLE_LEAST && since.elapsed() >= ZRBVCEE_SETTLE_STILL;
            if still || spent >= ZRBVCEE_SETTLE_MOST {
                return Ok(());
            }
            std::thread::sleep(ZRBVCEE_SETTLE_POLL);
        }
    }

    fn zrbvcee_read_in(
        &mut self,
        session: &str,
        url: &str,
        fragment: &str,
        served: &str,
    ) -> Result<rbvcee_Reading, String> {
        let loaded = self.zrbvcee_load(session, url)?;
        self.zrbvcee_settle(session)?;
        let expression = format!(
            "{}({}, {})",
            ZRBVCEE_READ_JS,
            rbvcee_quoted(fragment),
            rbvcee_quoted(served), //
        );
        let said = self.zrbvcee_evaluate(session, &expression, false)?;
        let read = rbvcee_json(said.rbvcee_text().unwrap_or("{}"))?;
        let said = self.zrbvcee_evaluate(session, &format!("{}()", ZRBVCEE_HEADING_JS), false)?;
        let shown = rbvcee_json(said.rbvcee_text().unwrap_or("{}"))?;
        let field = |key: &str| {
            shown
                .rbvcee_get(key)
                .and_then(|v| v.rbvcee_text())
                .unwrap_or_default()
                .to_string()
        };
        let said = self.zrbvcee_evaluate(session, &format!("{}()", ZRBVCEE_TERMS_JS), false)?;
        let marked = rbvcee_json(said.rbvcee_text().unwrap_or("{}"))?;
        let list = |key: &str| match marked.rbvcee_get(key) {
            Some(rbvcee_Json::List(items)) => items
                .iter()
                .filter_map(|item| item.rbvcee_text())
                .map(|text| text.to_string())
                .collect(),
            _ => Vec::new(),
        };
        Ok(rbvcee_Reading {
            url: url.to_string(),
            fragment: fragment.to_string(),
            loaded,
            found: read.rbvcee_get("found") == Some(&rbvcee_Json::Flag(true)),
            top: read.rbvcee_get("top").and_then(|t| t.rbvcee_whole()),
            scroll_y: read
                .rbvcee_get("scrollY")
                .and_then(|y| y.rbvcee_whole())
                .unwrap_or(0),
            inner_height: read
                .rbvcee_get("innerHeight")
                .and_then(|h| h.rbvcee_whole())
                .unwrap_or(0),
            heading: field("fragment"),
            prefix: field("served"),
            title: field("title"),
            terms: list("terms"),
            links: list("links"),
        })
    }

    /// Read where one address comes to rest, in a fresh tab of its own.
    fn zrbvcee_read(
        &mut self,
        url: &str,
        fragment: &str,
        served: &str,
    ) -> Result<rbvcee_Reading, String> {
        let (target, session) = self.zrbvcee_tab_open()?;
        let outcome = self.zrbvcee_read_in(&session, url, fragment, served);
        self.zrbvcee_tab_shut(&target);
        outcome
    }

    fn zrbvcee_quit(mut self) {
        let _ = self.zrbvcee_send("Browser.close", "{}", None);
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if let Ok(Some(_)) = self.child.try_wait() {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

// ── The conduct ─────────────────────────────────────────────

/// The exit a reading whose controls held gives where a kit link missed: apart
/// from the halt a control gives, so a caller tells a missed link from a browser
/// it cannot trust.
pub(crate) const RBVCEE_MISSED_EXIT: u8 = 2;

/// The report's name in the dispatch's output directory.
const ZRBVCEE_REPORT: &str = "epopteia.txt";

/// Walk the kit for its link calls, in path order.
fn zrbvcee_kit_calls(top: &Path) -> Result<Vec<rbvcee_Call>, String> {
    let mut paths = Vec::new();
    let mut pending = vec![top.join(RBVCEE_KIT_ROOT)];
    while let Some(dir) = pending.pop() {
        let entries = std::fs::read_dir(&dir).map_err(|e| {
            format!(
                "cannot read {}: {}",
                dir.display(),
                e, //
            )
        })?;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if path.file_name().and_then(|n| n.to_str()) != Some(ZRBVCEE_SKIP_DIR) {
                    pending.push(path);
                }
            } else if path.extension().and_then(|e| e.to_str()) == Some(RBVCEE_KIT_EXT) {
                paths.push(path);
            }
        }
    }
    paths.sort();
    let mut calls = Vec::new();
    for path in paths {
        let text = std::fs::read_to_string(&path).map_err(|e| {
            format!(
                "cannot read {}: {}",
                path.display(),
                e, //
            )
        })?;
        let rel = path
            .strip_prefix(top)
            .unwrap_or(&path)
            .display()
            .to_string();
        calls.extend(rbvcee_calls(&rel, &text)?);
    }
    if calls.is_empty() {
        return Err(format!(
            "no {} call stands beneath {}",
            RBVCEE_LINK_CALL,
            RBVCEE_KIT_ROOT, //
        ));
    }
    Ok(calls)
}

/// The links the kit prints for `name`, each once, in call order, and the
/// repository address they open: the kit's own bash, kindled over a scratch copy
/// of the constants module carrying the name.
pub(crate) fn rbvcee_printed(
    top: &Path,
    scratch: &Path,
    name: &str,
) -> Result<(String, Vec<String>), String> {
    let calls = zrbvcee_kit_calls(top)?;
    for needed in [ZRBVCEE_BUC_COMMAND, ZRBVCEE_BUYM_YELP, ZRBVCEE_VOCABULARY] {
        if !top.join(needed).is_file() {
            return Err(format!(
                "the kit module {} does not stand",
                needed, //
            ));
        }
    }
    let module = std::fs::read_to_string(top.join(rbvcex_expede::RBVCEX_CONSTANTS_MODULE))
        .map_err(|e| {
            format!(
                "cannot read the constants module: {}",
                e, //
            )
        })?;
    let written = rbvcex_expede::zrbvcex_name_written(&module, name)?;
    let module_path = scratch.join(ZRBVCEE_SCRATCH_MODULE);
    std::fs::write(&module_path, written).map_err(|e| {
        format!(
            "cannot write {}: {}",
            module_path.display(),
            e, //
        )
    })?;
    let script = rbvcee_script(&calls);
    let top_text = rbvcep_repo::rbvcep_as_str(top);
    let module_text = rbvcep_repo::rbvcep_as_str(&module_path);
    let got = rbvcer_run::rbvcer_capture(
        "bash",
        &["-c", &script, "bash", &top_text, &module_text],
        top,
    );
    if got.code != 0 {
        return Err(format!(
            "the kit's bash could not print its links (exit {}): {}",
            got.code,
            got.stderr.trim(), //
        ));
    }
    let mut lines = got.stdout.lines();
    let docs_base = lines
        .next()
        .ok_or_else(|| "the kit's bash printed no docs base".to_string())?
        .to_string();
    let repository = rbvcee_repository_of(&docs_base, name)?;
    let mut links: Vec<String> = Vec::new();
    for line in lines {
        if !links.iter().any(|l| l == line) {
            links.push(line.to_string());
        }
    }
    if links.is_empty() {
        return Err("the kit's bash printed no link".to_string());
    }
    Ok((repository, links))
}

/// A fresh directory for this run's own use beneath `parent`.
fn zrbvcee_fresh_dir(parent: &Path, stem: &str) -> Result<PathBuf, String> {
    let dir = parent.join(format!(
        "{}-{}",
        stem,
        std::process::id(), //
    ));
    if dir.exists() {
        return Err(format!(
            "{} stands already",
            dir.display(), //
        ));
    }
    std::fs::create_dir_all(&dir).map_err(|e| {
        format!(
            "cannot create {}: {}",
            dir.display(),
            e, //
        )
    })?;
    Ok(dir)
}

/// Why a page set's reading stopped short: a refusal with an exit of its own, or
/// any other refusal, which is fatal.
enum zrbvcee_Halt {
    Refused(rbvcee_Refusal),
    Fatal(String),
}

impl From<String> for zrbvcee_Halt {
    fn from(said: String) -> zrbvcee_Halt {
        zrbvcee_Halt::Fatal(said)
    }
}

/// Write one reading's line to the log and the report.
fn zrbvcee_note(report: &mut String, kind: &str, reading: &rbvcee_Reading) {
    let line = format!(
        "{}  {}",
        kind,
        rbvcee_report_line(reading), //
    );
    rbvcel_log::rbvcel_line(&line);
    report.push_str(&line);
    report.push('\n');
}

/// One page set's reading: the controls of each page first, then every link.
/// Every load is judged a README or a glossary page before anything on it is
/// read, and each later load of a page must show the kind its first did. Returns
/// how many links missed; a page of neither kind, a page whose kind changed, or a
/// control reading wrong is the refusal.
fn zrbvcee_read_set(
    browser: &mut zrbvcee_Browser,
    links: &[String],
    report: &mut String,
) -> Result<usize, zrbvcee_Halt> {
    let mut pages: Vec<String> = Vec::new();
    for link in links {
        let (page, _) = rbvcee_parted(link)?;
        if !pages.contains(&page) {
            pages.push(page);
        }
    }
    let mut proven: Vec<(String, rbvcee_Sight)> = Vec::new();
    for page in pages {
        rbvcel_log::rbvcel_step(&format!(
            "Controls on {}",
            page, //
        ));
        let shown = browser.zrbvcee_read(&page, "", "")?;
        let sight = rbvcee_kind_judged(&shown).map_err(zrbvcee_Halt::Refused)?;
        let positive_url = format!(
            "{}#{}",
            page,
            sight.control, //
        );
        let positive = browser.zrbvcee_read(&positive_url, &sight.control, &sight.prefix)?;
        rbvcee_kind_held(sight.kind, &positive).map_err(zrbvcee_Halt::Refused)?;
        let negative_url = format!(
            "{}#{}",
            page,
            RBVCEE_NOWHERE, //
        );
        let negative = browser.zrbvcee_read(&negative_url, RBVCEE_NOWHERE, &sight.prefix)?;
        rbvcee_kind_held(sight.kind, &negative).map_err(zrbvcee_Halt::Refused)?;
        for control in [&positive, &negative] {
            zrbvcee_note(report, "control", control);
        }
        rbvcee_controls(&positive, &negative)?;
        proven.push((page, sight));
    }
    let mut missed = 0usize;
    for link in links {
        let (page, fragment) = rbvcee_parted(link)?;
        let sight = proven
            .iter()
            .find(|(p, _)| *p == page)
            .map(|(_, s)| s)
            .ok_or_else(|| {
                format!(
                    "no controls were read on {}",
                    page, //
                )
            })?;
        let reading = browser.zrbvcee_read(link, &fragment, &sight.prefix)?;
        rbvcee_kind_held(sight.kind, &reading).map_err(zrbvcee_Halt::Refused)?;
        if !rbvcee_landed(&reading) {
            missed += 1;
        }
        zrbvcee_note(report, "link   ", &reading);
    }
    Ok(missed)
}

/// Write the report where the dispatch keeps its output.
fn zrbvcee_write_report(report: &str) -> PathBuf {
    let dir = PathBuf::from(rbvcee_env(RBVCEE_ENV_OUTPUT_DIR));
    let path = dir.join(ZRBVCEE_REPORT);
    std::fs::write(&path, report).unwrap_or_else(|e| {
        crate::rbvcel_fatal!(
            "cannot write {}: {}",
            path.display(),
            e, //
        )
    });
    path
}

/// Fatal on a refusal, naming it whole.
fn zrbvcee_or_die<T>(outcome: Result<T, String>) -> T {
    outcome.unwrap_or_else(|e| {
        crate::rbvcel_fatal!(
            "{}",
            e, //
        )
    })
}

/// The landing reading, in the real world, for the ref named.
pub fn rbvcee_epopteia_conduct(reference: &str) -> ExitCode {
    let world = rbvcew_world::rbvcew_World::Agora;
    rbvcel_log::rbvcel_elect(world);
    let bundle = rbvcew_world::rbvcew_bundle(world);
    rbvcel_log::rbvcel_section("Epopteia: where each link the kit prints comes to rest");

    let top = rbvcep_repo::rbvcep_toplevel();
    let temp = PathBuf::from(rbvcee_env(RBVCEE_ENV_TEMP_DIR));
    let scratch = zrbvcee_or_die(zrbvcee_fresh_dir(&temp, "epopteia"));

    let (printed_repository, printed) = zrbvcee_or_die(rbvcee_printed(&top, &scratch, reference));
    rbvcel_log::rbvcel_line(&format!(
        "The kit prints {} link(s) into {}.",
        printed.len(),
        printed_repository, //
    ));
    if printed_repository != bundle.base_https {
        crate::rbvcel_fatal!(
            "the kit prints into {}, not the {} at {}",
            printed_repository,
            bundle.base_noun,
            bundle.base_https, //
        );
    }

    let mut sets = vec![printed.clone()];
    if reference != RBVCEE_MAIN_REF {
        sets.push(
            printed
                .iter()
                .map(|link| {
                    zrbvcee_or_die(rbvcee_relocate(
                        link,
                        &printed_repository,
                        reference,
                        bundle.base_https,
                        RBVCEE_MAIN_REF,
                    ))
                })
                .collect(),
        );
    }
    let profile = zrbvcee_or_die(zrbvcee_fresh_dir(&scratch, "profile"));
    rbvcel_log::rbvcel_step(&format!(
        "Reading the public pages in a fresh profile signed in to nothing, {} seconds or more between loads",
        RBVCEE_LOAD_PAUSE.as_secs(), //
    ));

    let mut browser = zrbvcee_or_die(zrbvcee_Browser::zrbvcee_launch(&profile));
    let mut report = String::new();
    let mut missed = 0usize;
    let mut total = 0usize;
    for set in &sets {
        match zrbvcee_read_set(&mut browser, set, &mut report) {
            Ok(m) => {
                missed += m;
                total += set.len();
            }
            Err(halt) => {
                browser.zrbvcee_quit();
                let path = zrbvcee_write_report(&report);
                match halt {
                    zrbvcee_Halt::Refused(refusal) => {
                        rbvcel_log::rbvcel_warn(&format!(
                            "{} (the readings so far: {})",
                            refusal.said,
                            path.display(), //
                        ));
                        return ExitCode::from(refusal.exit);
                    }
                    zrbvcee_Halt::Fatal(said) => crate::rbvcel_fatal!(
                        "{} (the readings so far: {})",
                        said,
                        path.display(), //
                    ),
                }
            }
        }
    }
    browser.zrbvcee_quit();
    let path = zrbvcee_write_report(&report);
    rbvcel_log::rbvcel_line(&format!(
        "The report: {}",
        path.display(), //
    ));
    if missed == 0 {
        rbvcel_log::rbvcel_success(&format!(
            "Both controls held on every page, and all {} link(s) landed.",
            total, //
        ));
        ExitCode::SUCCESS
    } else {
        rbvcel_log::rbvcel_warn(&format!(
            "Both controls held on every page; {} of {} link(s) missed.",
            missed,
            total, //
        ));
        ExitCode::from(RBVCEE_MISSED_EXIT)
    }
}
