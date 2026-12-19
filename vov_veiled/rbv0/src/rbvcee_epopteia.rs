// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// RBVCEE — epopteia: the landing reading. A chore beside the ceremony, never a
// ceremony act. It reads where each link the kit prints comes to rest in a real
// browser, headless Google Chrome driven over its debugging pipe, and proves its
// own eyes on every page by two controls: a heading's own generated link, which
// must land, and a fragment standing nowhere, which must miss. Either control
// reading wrong halts it with a non-zero exit; the presence of an id is never
// taken as a landing.
//
// The links are the kit's own: every link call beneath Tools/rbk, its page and
// fragment evaluated by the kit's own bash over a scratch copy of the constants
// module carrying the name the reading is for, so each address is the one the
// kit prints. In the practice world they are read on the private stand-in at the
// ref a practice round left there, the stand-in's address in place of the
// public one, signed in as the machine identity in its own profile; in the real
// world at the printed address, the tag, and on public main, in a fresh profile
// signed in to nothing. Before a practice read the identity accepts the
// invitation the recreate's hand step made, with its own narrow credential; no
// credential of the stand-in owner's account is made, kept or read.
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

// ── The kit's links ─────────────────────────────────────────

/// The call that prints a link, and where the kit's calls stand.
pub(crate) const RBVCEE_LINK_CALL: &str = "buym_link_yawp";
pub(crate) const RBVCEE_KIT_ROOT: &str = "Tools/rbk";
pub(crate) const RBVCEE_KIT_EXT: &str = "sh";

/// Build output the walk never enters.
const ZRBVCEE_SKIP_DIR: &str = "target";

/// The kit modules the link vocabulary needs sourced ahead of the constants
/// module, and the vocabulary itself.
const ZRBVCEE_BUC_COMMAND: &str = "Tools/buk/buc_command.sh";
const ZRBVCEE_BUYM_YELP: &str = "Tools/buk/buym_yelp.sh";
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
         source \"$1/Tools/buk/buc_command.sh\"\n\
         source \"$1/Tools/buk/buym_yelp.sh\"\n\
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

/// The owner and name of a github.com repository's https address.
pub(crate) fn rbvcee_owner_and_name(https: &str) -> Result<(String, String), String> {
    let rest = https.strip_prefix("https://github.com/").ok_or_else(|| {
        format!(
            "{} is no github.com address",
            https, //
        )
    })?;
    match rest.split('/').collect::<Vec<_>>().as_slice() {
        [owner, name] if !owner.is_empty() && !name.is_empty() => {
            Ok((owner.to_string(), name.to_string()))
        }
        _ => Err(format!(
            "{} names no owner and repository",
            https, //
        )),
    }
}

// ── The judgment ────────────────────────────────────────────

/// Where one reading came to rest: the address loaded, its fragment, whether the
/// load event came, whether an element carries the fragment's id, that element's
/// top in the viewport, the scroll, and the viewport's height.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct rbvcee_Reading {
    pub(crate) url: String,
    pub(crate) fragment: String,
    pub(crate) loaded: bool,
    pub(crate) found: bool,
    pub(crate) top: Option<i64>,
    pub(crate) scroll_y: i64,
    pub(crate) inner_height: i64,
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

/// A JSON value, read whole. The debugging pipe and GitHub's API answer in JSON
/// and this crate carries no parser, so this one reads the grammar and nothing
/// past it.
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

/// Elect the world and the ref from the arguments that follow the command:
/// exactly two, a world and the ref the reading is for. In the practice world
/// the ref is the public name a practice round tagged on the stand-in, or a
/// branch of it; in the real world it is the public name just tagged. Pure.
pub fn rbvcee_elect(
    command: &str,
    args: &[String],
) -> Result<(rbvcew_world::rbvcew_World, String), String> {
    match args {
        [word, reference] => {
            let world = rbvcew_world::rbvcew_elect(command, std::slice::from_ref(word))?;
            let shaped = !reference.is_empty()
                && !reference.starts_with('-')
                && reference
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c));
            if !shaped {
                return Err(format!(
                    "{}: the ref {:?} is out of shape: letters, digits, periods, hyphens and underscores, not opening on a hyphen",
                    command,
                    reference, //
                ));
            }
            Ok((world, reference.clone()))
        }
        _ => Err(format!(
            "{}: name a world and a ref, exactly two arguments: the public name a round tagged, or main",
            command, //
        )),
    }
}

// ── Settings and credentials ────────────────────────────────

/// The settings file beside the station file, holding the machine identity's
/// account name and the absolute place of its own browser profile; and the
/// credential file in the station's secrets directory, holding the identity's
/// own token and nothing else.
pub(crate) const RBVCEE_SETTINGS_FILE: &str = "rbvi.env";
pub(crate) const RBVCEE_CREDENTIAL_FILE: &str = "rbvi_credential.env";

/// Each file is read as bash reads it, sourced, its two values printed one to a
/// line, as the practice seat reads the station file.
const ZRBVCEE_SETTINGS_READ: &str =
    r#"source "$1" && printf '%s\n%s\n' "${RBVI_ACCOUNT:-}" "${RBVI_PROFILE:-}""#;
const ZRBVCEE_CREDENTIAL_READ: &str = r#"source "$1" && printf '%s\n' "${RBVI_TOKEN:-}""#;

/// Where the repository's settings name the station's secrets directory.
const ZRBVCEE_REPO_SETTINGS: &str = "rbmm_moorings/rbrr.env";
const ZRBVCEE_SECRETS_KEY: &str = "RBRR_SECRETS_DIR";

/// The dispatch values the door hands in.
pub(crate) const RBVCEE_ENV_STATION_FILE: &str = "BURD_STATION_FILE";
pub(crate) const RBVCEE_ENV_TEMP_DIR: &str = "BURD_TEMP_DIR";
pub(crate) const RBVCEE_ENV_OUTPUT_DIR: &str = "BURD_OUTPUT_DIR";

/// The colophons of the landing reading's door and its guide's, by which each
/// door's file is looked up.
pub(crate) const RBVCEE_READING_COLOPHON: &str = "rbvw-l";
pub(crate) const RBVCEE_GUIDE_COLOPHON: &str = "rbvw-i";

/// The identity's settings as read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct rbvcee_Identity {
    pub(crate) account: String,
    pub(crate) profile: PathBuf,
}

/// Judge the settings' two values: both filled, the account in GitHub's shape
/// and the profile absolute and outside the repository the tool runs in. Pure.
pub(crate) fn rbvcee_identity_judged(
    account: &str,
    profile: &str,
    whence: &str,
    top: &Path,
) -> Result<rbvcee_Identity, String> {
    let shaped = !account.is_empty()
        && !account.starts_with('-')
        && !account.ends_with('-')
        && account
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-');
    if !shaped {
        return Err(format!(
            "{}: the account {:?} is no GitHub account name",
            whence,
            account, //
        ));
    }
    let profile = PathBuf::from(profile);
    if !profile.is_absolute() {
        return Err(format!(
            "{}: the profile must be an absolute path, and is {:?}",
            whence,
            profile.display(), //
        ));
    }
    if profile.starts_with(top) {
        return Err(format!(
            "{}: the profile stands inside the repository {}; it stands outside every repository",
            whence,
            top.display(), //
        ));
    }
    Ok(rbvcee_Identity {
        account: account.to_string(),
        profile,
    })
}

/// The station's secrets directory, as the repository's settings name it,
/// resolved from the repository's top.
pub(crate) fn rbvcee_secrets_dir(top: &Path) -> Result<PathBuf, String> {
    let settings = top.join(ZRBVCEE_REPO_SETTINGS);
    let regime = brp::brprc_catena::brprc_read(&settings)?;
    let named = regime
        .brprc_scalar(ZRBVCEE_SECRETS_KEY)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| {
            format!(
                "{} names no {}",
                settings.display(),
                ZRBVCEE_SECRETS_KEY, //
            )
        })?;
    Ok(top.join(named))
}

/// A door's file beneath the repository's tt directory, looked up by its
/// colophon and, where the door is imprinted, its world's word.
pub(crate) fn rbvcee_door(top: &Path, colophon: &str, world: Option<&str>) -> String {
    let lead = format!(
        "{}.",
        colophon, //
    );
    let tail = match world {
        Some(word) => format!(
            ".{}.sh",
            word, //
        ),
        None => ".sh".to_string(),
    };
    let mut names: Vec<String> = std::fs::read_dir(top.join("tt"))
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|e| e.file_name().to_str().map(|n| n.to_string()))
                .filter(|n| n.starts_with(&lead) && n.ends_with(&tail))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    match names.first() {
        Some(name) => format!(
            "tt/{}",
            name, //
        ),
        None => format!(
            "the door {} (no file of it stands beneath tt)",
            colophon, //
        ),
    }
}

/// The values a file holds, as many as its read prints, read as bash reads it,
/// or why they cannot be had.
fn zrbvcee_values(
    script: &str,
    file: &Path,
    top: &Path,
    count: usize,
) -> Result<Vec<String>, String> {
    if !file.is_file() {
        return Err(format!(
            "{} does not stand; print the guide with {}",
            file.display(),
            rbvcee_door(top, RBVCEE_GUIDE_COLOPHON, None), //
        ));
    }
    let path = rbvcep_repo::rbvcep_as_str(file);
    let got = rbvcer_run::rbvcer_capture("bash", &["-c", script, "bash", &path], top);
    let values: Vec<String> = got.stdout.lines().map(|l| l.to_string()).collect();
    match got.code {
        0 if values.len() == count && values.iter().all(|v| !v.is_empty()) => Ok(values),
        _ => Err(format!(
            "{} does not hold every value it owes; print the guide with {}",
            file.display(),
            rbvcee_door(top, RBVCEE_GUIDE_COLOPHON, None), //
        )),
    }
}

/// A dispatch value the door hands in, or fatal naming the door.
pub(crate) fn rbvcee_env(name: &str) -> String {
    match std::env::var(name) {
        Ok(v) if !v.is_empty() => v,
        _ => crate::rbvcel_fatal!(
            "{} is not set: launch through the withheld doors {} and {}, which hand it in",
            name,
            RBVCEE_READING_COLOPHON,
            RBVCEE_GUIDE_COLOPHON, //
        ),
    }
}

// ── The stand-in's access ───────────────────────────────────

/// The invitation in a list of the identity's invitations that opens the named
/// repository, by its id. Pure.
pub(crate) fn rbvcee_invitation_for(invitations: &rbvcee_Json, full_name: &str) -> Option<i64> {
    match invitations {
        rbvcee_Json::List(items) => items.iter().find_map(|item| {
            let named = item
                .rbvcee_get("repository")
                .and_then(|r| r.rbvcee_get("full_name"))
                .and_then(|n| n.rbvcee_text());
            match named {
                Some(n) if n == full_name => item.rbvcee_get("id").and_then(|i| i.rbvcee_whole()),
                _ => None,
            }
        }),
        _ => None,
    }
}

/// Bring the identity onto the stand-in where the recreate's hand step invited
/// it, by GitHub's API from a blank tab of its own, under the
/// identity's own token alone: the token is first proved to be the account the
/// settings name, then where it cannot read the stand-in the invitation waiting
/// for it is accepted, and the read is made again. No invitation waiting is a
/// refusal naming the page the hand step invites it on.
fn zrbvcee_admit(
    browser: &mut zrbvcee_Browser,
    identity: &rbvcee_Identity,
    token: &str,
    standin_https: &str,
) -> Result<(), String> {
    let (target, session) = browser.zrbvcee_tab_open()?;
    let outcome = zrbvcee_admit_in(browser, &session, identity, token, standin_https);
    browser.zrbvcee_tab_shut(&target);
    outcome
}

fn zrbvcee_admit_in(
    browser: &mut zrbvcee_Browser,
    session: &str,
    identity: &rbvcee_Identity,
    token: &str,
    standin_https: &str,
) -> Result<(), String> {
    let (status, body) = browser.zrbvcee_api_in(session, "GET", "/user", token)?;
    let login = rbvcee_json(&body).ok().and_then(|j| {
        j.rbvcee_get("login")
            .and_then(|l| l.rbvcee_text())
            .map(|l| l.to_string())
    });
    if status != 200 || login.as_deref() != Some(identity.account.as_str()) {
        return Err(format!(
            "the identity's token answers {} as {:?}, not as {}: replace it in the credential file",
            status,
            login,
            identity.account, //
        ));
    }

    let (owner, name) = rbvcee_owner_and_name(standin_https)?;
    let full_name = format!(
        "{}/{}",
        owner,
        name, //
    );
    let repo_path = format!(
        "/repos/{}",
        full_name, //
    );
    let (status, _) = browser.zrbvcee_api_in(session, "GET", &repo_path, token)?;
    if status == 200 {
        rbvcel_log::rbvcel_line(&format!(
            "The identity {} reads {} already.",
            identity.account,
            full_name, //
        ));
        return Ok(());
    }

    let (status, body) =
        browser.zrbvcee_api_in(session, "GET", "/user/repository_invitations", token)?;
    if status != 200 {
        return Err(format!(
            "the identity's invitations could not be read: {} {}",
            status,
            body.trim(), //
        ));
    }
    let invitations = rbvcee_json(&body)?;
    let Some(id) = rbvcee_invitation_for(&invitations, &full_name) else {
        return Err(format!(
            "the identity {} cannot read {} and no invitation to it waits: invite it by hand at {}/settings/access (Add people), as the stand-in's recreate steps say, then run this again",
            identity.account,
            full_name,
            standin_https, //
        ));
    };
    let accept_path = format!(
        "/user/repository_invitations/{}",
        id, //
    );
    let (status, body) = browser.zrbvcee_api_in(session, "PATCH", &accept_path, token)?;
    if status != 204 {
        return Err(format!(
            "the identity's acceptance of invitation {} answered {}: {}",
            id,
            status,
            body.trim(), //
        ));
    }
    let (status, _) = browser.zrbvcee_api_in(session, "GET", &repo_path, token)?;
    if status != 200 {
        return Err(format!(
            "the identity {} still cannot read {} after accepting its invitation ({})",
            identity.account,
            full_name,
            status, //
        ));
    }
    rbvcel_log::rbvcel_success(&format!(
        "The identity {} accepted its invitation to {}.",
        identity.account,
        full_name, //
    ));
    Ok(())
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

/// How the profile's sign-in is kept on disk: a store of the browser's own, so a
/// headless read and the window the identity signed in by read one sign-in
/// alike, whatever key service the desktop offers.
#[cfg(target_os = "macos")]
pub(crate) const RBVCEE_STORE_SWITCH: &str = "--use-mock-keychain";
#[cfg(not(target_os = "macos"))]
pub(crate) const RBVCEE_STORE_SWITCH: &str = "--password-store=basic";

/// The viewport every reading is made in.
pub(crate) const RBVCEE_VIEW_WIDTH: i64 = 1280;
pub(crate) const RBVCEE_VIEW_HEIGHT: i64 = 900;

/// The switches every launch of the profile carries, the window the identity
/// signs in by and the headless reads alike.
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

/// A call to GitHub's API made from a blank tab, to the API's whole address: the
/// API's own pages forbid every fetch by their content policy, and it answers a
/// call from another origin. The token rides the request's header alone, no
/// cookie goes with it, and the answer is never cached.
const ZRBVCEE_API_JS: &str = r#"(async (method, url, token) => {
  const answer = await fetch(url, {
    method: method,
    cache: "no-store",
    credentials: "omit",
    headers: { "Authorization": "Bearer " + token, "Accept": "application/vnd.github+json" }
  });
  return JSON.stringify({ status: answer.status, body: await answer.text() });
})"#;

/// The address every API call's path is joined onto.
const ZRBVCEE_API_ORIGIN: &str = "https://api.github.com";

/// A headless browser on its debugging pipe.
struct zrbvcee_Browser {
    child: Child,
    commands: ChildStdin,
    answers: mpsc::Receiver<Vec<u8>>,
    next_id: u64,
    events: Vec<rbvcee_Json>,
    agent: String,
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

    /// Load an address and wait for its load event.
    fn zrbvcee_load(&mut self, session: &str, url: &str) -> Result<bool, String> {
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

    fn zrbvcee_heading_in(
        &mut self,
        session: &str,
        page: &str,
    ) -> Result<(String, String, String), String> {
        self.zrbvcee_load(session, page)?;
        self.zrbvcee_settle(session)?;
        let said = self.zrbvcee_evaluate(session, &format!("{}()", ZRBVCEE_HEADING_JS), false)?;
        let read = rbvcee_json(said.rbvcee_text().unwrap_or("{}"))?;
        let field = |key: &str| {
            read.rbvcee_get(key)
                .and_then(|v| v.rbvcee_text())
                .unwrap_or_default()
                .to_string()
        };
        Ok((field("fragment"), field("served"), field("title")))
    }

    /// The positive control's fragment and the served prefix, on a page loaded
    /// without a fragment.
    fn zrbvcee_heading(&mut self, page: &str) -> Result<(String, String, String), String> {
        let (target, session) = self.zrbvcee_tab_open()?;
        let outcome = self.zrbvcee_heading_in(&session, page);
        self.zrbvcee_tab_shut(&target);
        outcome
    }

    fn zrbvcee_api_in(
        &mut self,
        session: &str,
        method: &str,
        path: &str,
        token: &str,
    ) -> Result<(u32, String), String> {
        let expression = format!(
            "{}({}, {}, {})",
            ZRBVCEE_API_JS,
            rbvcee_quoted(method),
            rbvcee_quoted(&format!(
                "{}{}",
                ZRBVCEE_API_ORIGIN,
                path, //
            )),
            rbvcee_quoted(token), //
        );
        let said = self.zrbvcee_evaluate(session, &expression, true)?;
        let read = rbvcee_json(said.rbvcee_text().unwrap_or("{}"))?;
        let status = read
            .rbvcee_get("status")
            .and_then(|v| v.rbvcee_whole())
            .ok_or_else(|| {
                format!(
                    "GitHub's API gave no status for {} {}",
                    method,
                    path, //
                )
            })?;
        let body = read
            .rbvcee_get("body")
            .and_then(|v| v.rbvcee_text())
            .unwrap_or_default()
            .to_string();
        Ok((status as u32, body))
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

/// One page set's reading: the controls of each page first, then every link.
/// Returns how many links missed; a control reading wrong is the refusal.
fn zrbvcee_read_set(
    browser: &mut zrbvcee_Browser,
    links: &[String],
    report: &mut String,
) -> Result<usize, String> {
    let mut pages: Vec<(String, String)> = Vec::new();
    for link in links {
        let (page, _) = rbvcee_parted(link)?;
        if !pages.iter().any(|(p, _)| *p == page) {
            pages.push((page, String::new()));
        }
    }
    for (page, served) in pages.iter_mut() {
        rbvcel_log::rbvcel_step(&format!(
            "Controls on {}",
            page, //
        ));
        let (heading, prefix, title) = browser.zrbvcee_heading(page)?;
        if heading.is_empty() {
            return Err(format!(
                "the positive control found no heading link on {}: the page did not render as a document this reading can see; it came to rest titled {:?}",
                page,
                title, //
            ));
        }
        *served = prefix;
        let positive_url = format!(
            "{}#{}",
            page,
            heading, //
        );
        let positive = browser.zrbvcee_read(&positive_url, &heading, served)?;
        let negative_url = format!(
            "{}#{}",
            page,
            RBVCEE_NOWHERE, //
        );
        let negative = browser.zrbvcee_read(&negative_url, RBVCEE_NOWHERE, served)?;
        for control in [&positive, &negative] {
            let line = format!(
                "control  {}",
                rbvcee_report_line(control), //
            );
            rbvcel_log::rbvcel_line(&line);
            report.push_str(&line);
            report.push('\n');
        }
        rbvcee_controls(&positive, &negative)?;
    }
    let mut missed = 0usize;
    for link in links {
        let (page, fragment) = rbvcee_parted(link)?;
        let served = pages
            .iter()
            .find(|(p, _)| *p == page)
            .map(|(_, s)| s.clone())
            .unwrap_or_default();
        let reading = browser.zrbvcee_read(link, &fragment, &served)?;
        if !rbvcee_landed(&reading) {
            missed += 1;
        }
        let line = format!(
            "link     {}",
            rbvcee_report_line(&reading), //
        );
        rbvcel_log::rbvcel_line(&line);
        report.push_str(&line);
        report.push('\n');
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

/// The settings file beside the station file the dispatch names.
pub(crate) fn rbvcee_settings_path() -> PathBuf {
    let station_file = PathBuf::from(rbvcee_env(RBVCEE_ENV_STATION_FILE));
    station_file
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(RBVCEE_SETTINGS_FILE)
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

/// The landing reading, in the elected world, for the ref named.
pub fn rbvcee_epopteia_conduct(world: rbvcew_world::rbvcew_World, reference: &str) -> ExitCode {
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

    let relocated = |repository: &str, read_ref: &str| -> Vec<String> {
        printed
            .iter()
            .map(|link| {
                zrbvcee_or_die(rbvcee_relocate(
                    link,
                    &printed_repository,
                    reference,
                    repository,
                    read_ref,
                ))
            })
            .collect()
    };

    let (profile, sets, admission) = match world {
        rbvcew_world::rbvcew_World::Palaestra => {
            let settings = rbvcee_settings_path();
            let settled = zrbvcee_or_die(zrbvcee_values(ZRBVCEE_SETTINGS_READ, &settings, &top, 2));
            let (account, profile) = (&settled[0], &settled[1]);
            let identity = zrbvcee_or_die(rbvcee_identity_judged(
                account,
                profile,
                &settings.display().to_string(),
                &top,
            ));
            if !identity.profile.is_dir() {
                crate::rbvcel_fatal!(
                    "the identity's profile {} does not stand; print the guide with {}",
                    identity.profile.display(),
                    rbvcee_door(&top, RBVCEE_GUIDE_COLOPHON, None), //
                );
            }
            let credential = zrbvcee_or_die(rbvcee_secrets_dir(&top)).join(RBVCEE_CREDENTIAL_FILE);
            let token = zrbvcee_or_die(zrbvcee_values(
                ZRBVCEE_CREDENTIAL_READ,
                &credential,
                &top,
                1,
            ))
            .remove(0);
            rbvcel_log::rbvcel_step(&format!(
                "Reading the {} as the identity {}",
                bundle.base_noun,
                identity.account, //
            ));
            let set = relocated(bundle.base_https, reference);
            (identity.profile.clone(), vec![set], Some((identity, token)))
        }
        rbvcew_world::rbvcew_World::Agora => {
            if printed_repository != bundle.base_https {
                crate::rbvcel_fatal!(
                    "the kit prints into {}, not the {} at {}",
                    printed_repository,
                    bundle.base_noun,
                    bundle.base_https, //
                );
            }
            let profile = zrbvcee_or_die(zrbvcee_fresh_dir(&scratch, "profile"));
            rbvcel_log::rbvcel_step(
                "Reading the public pages in a fresh profile signed in to nothing",
            );
            let mut sets = vec![printed.clone()];
            if reference != RBVCEE_MAIN_REF {
                sets.push(relocated(bundle.base_https, RBVCEE_MAIN_REF));
            }
            (profile, sets, None)
        }
    };

    let mut browser = zrbvcee_or_die(zrbvcee_Browser::zrbvcee_launch(&profile));
    if let Some((identity, token)) = &admission {
        if let Err(e) = zrbvcee_admit(&mut browser, identity, token, bundle.base_https) {
            browser.zrbvcee_quit();
            crate::rbvcel_fatal!(
                "{}",
                e, //
            );
        }
    }
    let mut report = String::new();
    let mut missed = 0usize;
    let mut total = 0usize;
    for set in &sets {
        match zrbvcee_read_set(&mut browser, set, &mut report) {
            Ok(m) => {
                missed += m;
                total += set.len();
            }
            Err(e) => {
                browser.zrbvcee_quit();
                let path = zrbvcee_write_report(&report);
                crate::rbvcel_fatal!(
                    "{} (the readings so far: {})",
                    e,
                    path.display(), //
                );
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

// ── The guide ───────────────────────────────────────────────

/// Print the guide to making the machine identity, its profile and its
/// credential: once on each computer, by the operator's own hand. It prints and
/// does nothing more.
pub fn rbvcee_guide_conduct() -> ExitCode {
    let top = rbvcep_repo::rbvcep_toplevel();
    let settings = rbvcee_settings_path();
    let credential = zrbvcee_or_die(rbvcee_secrets_dir(&top)).join(RBVCEE_CREDENTIAL_FILE);
    let standin = rbvcew_world::rbvcew_bundle(rbvcew_world::rbvcew_World::Palaestra).base_https;
    let reading_door = rbvcee_door(
        &top,
        RBVCEE_READING_COLOPHON,
        Some(rbvcew_world::rbvcew_word(
            rbvcew_world::rbvcew_World::Palaestra,
        )),
    );
    let program = rbvcee_program()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|e| e);
    let profile_word = "«profile»";
    let mut window: Vec<String> = vec![format!(
        "\"{}\"",
        program, //
    )];
    for switch in rbvcee_profile_switches(Path::new(profile_word)) {
        window.push(format!(
            "\"{}\"",
            switch, //
        ));
    }
    window.push("https://github.com/login".to_string());

    let lines: Vec<String> = vec![
        "Machine identity for the landing reading".to_string(),
        String::new(),
        "The landing reading reads the private practice stand-in signed in as a GitHub".to_string(),
        "account of its own, the machine identity, in a Chrome profile of its own: never"
            .to_string(),
        "the walks' profile and never your own sign-in. Making the account and signing its"
            .to_string(),
        "profile in is done by your hands, once on each computer. This guide changes nothing."
            .to_string(),
        String::new(),
        "1. What this computer needs".to_string(),
        format!(
            "   Google Chrome: {}",
            program, //
        ),
        "   A mailbox you control that no GitHub account uses yet, for the identity.".to_string(),
        String::new(),
        "2. Make the identity's GitHub account".to_string(),
        "   In a browser window signed in to no GitHub account, open".to_string(),
        "   https://github.com/signup and make an account whose name carries the word".to_string(),
        "   mystagogue, such as «your-name»-mystagogue. Note its name exactly.".to_string(),
        String::new(),
        "3. Write the settings file".to_string(),
        format!(
            "   Write this file: {}",
            settings.display(), //
        ),
        "   with these two lines, the profile's path absolute and outside every".to_string(),
        "   repository, in a directory that does not stand yet:".to_string(),
        "   RBVI_ACCOUNT=«the identity's account name»".to_string(),
        "   RBVI_PROFILE=«an absolute path for the profile»".to_string(),
        String::new(),
        "4. Sign the profile in".to_string(),
        "   In a terminal, run this line, putting the profile's path in place of".to_string(),
        format!(
            "   {} and keeping the double quotes:",
            profile_word, //
        ),
        format!(
            "   {}",
            window.join(" "), //
        ),
        "   A Chrome window opens on the new profile at GitHub's sign-in page. Sign in as"
            .to_string(),
        "   the identity, then quit that Chrome window: its menu, then Exit or Quit.".to_string(),
        "   Never sign this window in to Chrome itself and never turn on sync.".to_string(),
        String::new(),
        "5. Make the identity's token".to_string(),
        "   Signed in as the identity, open".to_string(),
        "   https://github.com/settings/tokens/new?scopes=repo&description=epopteia".to_string(),
        "   choose an expiration, keep the repo scope ticked, and generate the token.".to_string(),
        String::new(),
        "6. Write the credential file".to_string(),
        format!(
            "   Write this file: {}",
            credential.display(), //
        ),
        "   with this one line, then make it readable by you alone (chmod 600):".to_string(),
        "   RBVI_TOKEN=«the identity's token»".to_string(),
        "   The token is never written into a repository, and no token of your own".to_string(),
        "   account is made for this reading.".to_string(),
        String::new(),
        "7. Invite the identity onto the stand-in".to_string(),
        "   In your own browser, signed in as the stand-in's owner, open".to_string(),
        format!(
            "   {}/settings/access",
            standin, //
        ),
        "   choose Add people, name the identity's account, and send the invitation.".to_string(),
        "   Each recreate of the stand-in drops the identity, and its printed steps".to_string(),
        "   end on this same invitation.".to_string(),
        String::new(),
        "8. Read the stand-in once".to_string(),
        "   From the tree you run the practice doors from, a practice seat where one".to_string(),
        "   stands, run".to_string(),
        format!(
            "   {} main",
            reading_door, //
        ),
        "   It accepts the waiting invitation as the identity, then reads; both".to_string(),
        "   controls must read true.".to_string(),
    ];
    for line in lines {
        rbvcel_log::rbvcel_line(&line);
    }
    ExitCode::SUCCESS
}
