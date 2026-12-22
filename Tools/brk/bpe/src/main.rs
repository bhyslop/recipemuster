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

//! `bpx` — the parcel kit's install binary.
//!
//! Every parcel carries it at its root, platform-suffixed, beside the two
//! bootstraps that exec it, so a parcel installs and uninstalls through the
//! engine it brought and never through a binary standing in its target. It
//! takes nothing from the forge that formed the parcel but what that forge wrote
//! into the parcel: the record, the kits, and the behest.
//!
//! Two verbs, each handed the extracted parcel and the target:
//!
//! - `emplace --parcel <dir> --burc <burc.env or seat directory>` installs.
//! - `vacate --parcel <dir> --burc <burc.env>` removes the Claude Code
//!   integration, leaving the kit directories standing.
//!
//! A third forms a parcel at any forge holding the parcel kit, published
//! nowhere: handed the forge's own declaration, the target's, an empty
//! directory, and the kits it may carry with the prefix each one's Claude
//! assets wear, it collects the declared kits from the commit the forge stands
//! at and stages itself and the two bootstraps beside them. Its name is
//! `ZBPE_VERB_TRUSS`, spelled there alone.
//!
//! Run with `--exergue` as its first argument it prints the position the
//! kennel's converge struck it at, and nothing else.
//!
//! Output discipline: all emission via zbpe_out and zbpe_err — no direct
//! println!/eprintln! elsewhere. The library writes to no console; this file is
//! the one place its results are reported.

#![deny(warnings)]
#![allow(non_camel_case_types)]

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

/// The kennel's question, asked before every launch of a reader app.
const ZBPE_EXERGUE_FLAG: &str = "--exergue";

/// The position the kennel's converge states into the compile. A compile
/// standing outside the kennel's doors states none and stops here: a binary
/// answering the kennel with text that means nothing would be believed.
const ZBPE_POSITION: &str = env!(
    "BKCH_COLLAR_POSITION",
    "BKCH_COLLAR_POSITION is unset, so this build cannot state the position it was taken at; bpx is built through the kennel's doors, which state it: tt/bkw-h.Heel.sh bpen_app"
);

/// The two verbs each spelled by the bootstrap that execs it, and the verb
/// that forms a parcel, spelled by whoever forms one.
const ZBPE_VERB_EMPLACE: &str = "emplace";
const ZBPE_VERB_VACATE: &str = "vacate";
const ZBPE_VERB_TRUSS: &str = "truss";

/// The two arguments each install verb takes; the forming verb takes the
/// target's the same way.
const ZBPE_ARG_PARCEL: &str = "--parcel";
const ZBPE_ARG_BURC: &str = "--burc";

/// The forming verb's own arguments: the forge's declaration, the directory to
/// form in, one kit it may carry per `--kit` as `<kit>=<prefix>`, and what a
/// slash-command file and a hook file wear after that prefix.
const ZBPE_ARG_FORGE: &str = "--forge";
const ZBPE_ARG_INTO: &str = "--into";
const ZBPE_ARG_KIT: &str = "--kit";
const ZBPE_ARG_SLASH: &str = "--slash";
const ZBPE_ARG_HOOKS: &str = "--hooks";
const ZBPE_KIT_JOIN: char = '=';

/// A refusal of the act, and a refusal of the call's shape.
const ZBPE_EXIT_REFUSED: u8 = 1;
const ZBPE_EXIT_USAGE: u8 = 2;

/// The usage, composed rather than spelled whole, so each verb's name stands
/// in its own constant alone.
fn zbpe_usage_lines() -> Vec<String> {
    vec![
        "bpx: form a parcel, or install or uninstall an extracted one through its own engine"
            .to_string(),
        String::new(),
        format!(
            "  bpx {} --parcel <parcel-dir> --burc <target burc.env, or a seat's directory>",
            ZBPE_VERB_EMPLACE, //
        ),
        format!(
            "  bpx {}  --parcel <parcel-dir> --burc <target burc.env>",
            ZBPE_VERB_VACATE, //
        ),
        format!(
            "  bpx {} {} <forge burc.env> {} <target burc.env> {} <empty or absent dir>",
            ZBPE_VERB_TRUSS,
            ZBPE_ARG_FORGE,
            ZBPE_ARG_BURC,
            ZBPE_ARG_INTO, //
        ),
        format!(
            "        {} <kit>{}<prefix> [{} ...] {} <after-prefix> {} <after-prefix>",
            ZBPE_ARG_KIT,
            ZBPE_KIT_JOIN,
            ZBPE_ARG_KIT,
            ZBPE_ARG_SLASH,
            ZBPE_ARG_HOOKS, //
        ),
        String::new(),
        "The parcel's bootstraps exec it: bpi_install.sh and bpu_uninstall.sh at the parcel's root."
            .to_string(),
        format!(
            "{} forms from the commit the forge stands at, refusing any uncommitted file, and publishes nothing.",
            ZBPE_VERB_TRUSS, //
        ),
    ]
}

// THE INSTALL'S RESULT PHRASES, each the fixed text of one line the emplace
// prints once its install has landed, without the `emplace:` tag; a phrase a
// value interrupts stands in pieces, the connecting words staying beside their
// holes. Read by nothing: no track reads a door's output.

/// The success line's opening, ahead of its counts.
const ZBPE_EMPLACE_SUCCESS: &str = "success -";
/// The binary line where the parcel's binary kit was taken, ahead of the platform.
const ZBPE_EMPLACE_BINARY: &str = "canonical binary emplaced for";
/// The binary line where it was not.
const ZBPE_EMPLACE_NO_BINARY: &str = "no canonical binary emplaced - its kit was not taken";
/// The owed heading over a prior edition, ahead of the prior parcel's words.
const ZBPE_EMPLACE_OWED_MOVING: &str = "owed - what moving from";
/// That heading's close, after the new parcel's words.
const ZBPE_EMPLACE_OWED_ASKS: &str = "asks of your own files:";
/// The line where the parcel laid was published nowhere.
const ZBPE_EMPLACE_UNPUBLISHED: &str =
    "the parcel is unpublished - its identity file names no published number";
/// The owed heading on a first install.
const ZBPE_EMPLACE_OWED_FIRST: &str = "owed - what this install asks of your own files:";
/// The commit line, ahead of the commit.
const ZBPE_EMPLACE_COMMITTED: &str = "committed the lay as";
/// The commit line's close, after the commit.
const ZBPE_EMPLACE_COMMITTED_WHERE: &str = "in the seat's own repository";
/// The line where the install committed nothing.
const ZBPE_EMPLACE_UNCOMMITTED: &str =
    "nothing was committed - review the working tree and commit any install delta";
/// The vacate's closing line.
const ZBPE_VACATE_UNCOMMITTED: &str =
    "nothing was committed - review the working tree and commit any uninstall delta";

/// One line on stdout. A stream that cannot be written leaves nowhere to say
/// so, and the exit is the one report left.
fn zbpe_out(line: &str) {
    if writeln!(
        std::io::stdout(),
        "{}",
        line, //
    )
    .is_err()
    {
        std::process::exit(i32::from(ZBPE_EXIT_REFUSED));
    }
}

/// One line on stderr, on the same terms.
fn zbpe_err(line: &str) {
    if writeln!(
        std::io::stderr(),
        "{}",
        line, //
    )
    .is_err()
    {
        std::process::exit(i32::from(ZBPE_EXIT_REFUSED));
    }
}

/// The usage, and the exit a refused shape takes.
fn zbpe_usage(why: &str) -> ExitCode {
    zbpe_err(&format!(
        "bpx: {}",
        why, //
    ));
    for line in zbpe_usage_lines() {
        zbpe_err(&line);
    }
    ExitCode::from(ZBPE_EXIT_USAGE)
}

/// The parcel and the target a verb is handed: both named, each once, and
/// nothing else.
fn zbpe_paths(rest: &[String]) -> Result<(PathBuf, PathBuf), String> {
    let mut parcel: Option<PathBuf> = None;
    let mut burc: Option<PathBuf> = None;
    let mut at = rest.iter();
    while let Some(arg) = at.next() {
        let slot = match arg.as_str() {
            ZBPE_ARG_PARCEL => &mut parcel,
            ZBPE_ARG_BURC => &mut burc,
            other => {
                return Err(format!(
                    "unknown argument '{}'",
                    other, //
                ));
            }
        };
        if slot.is_some() {
            return Err(format!(
                "'{}' is named twice",
                arg, //
            ));
        }
        let value = at.next().ok_or_else(|| {
            format!(
                "'{}' names no path",
                arg, //
            )
        })?;
        *slot = Some(PathBuf::from(value));
    }
    match (parcel, burc) {
        (Some(parcel), Some(burc)) => Ok((parcel, burc)),
        (None, _) => Err(format!(
            "'{}' is required",
            ZBPE_ARG_PARCEL, //
        )),
        (_, None) => Err(format!(
            "'{}' is required",
            ZBPE_ARG_BURC, //
        )),
    }
}

/// A JSON value on stdout, pretty, for a caller that reads it.
fn zbpe_out_json(value: serde_json::Value) {
    match serde_json::to_string_pretty(&value) {
        Ok(text) => zbpe_out(&text),
        Err(e) => zbpe_err(&format!(
            "bpx: the summary would not compose: {}",
            e, //
        )),
    }
}

/// An optional text as JSON: the text, or null.
fn zbpe_text_or_null(text: &Option<String>) -> serde_json::Value {
    match text {
        Some(t) => serde_json::Value::String(t.clone()),
        None => serde_json::Value::Null,
    }
}

/// Installs the kits an extracted parcel carries into the Colonia whose
/// `burc.env` it is handed, under the behest the parcel carries, laying
/// the canonical binary where a taken kit carries one.
fn zbpe_emplace(rest: &[String]) -> ExitCode {
    let (parcel, burc) = match zbpe_paths(rest) {
        Ok(paths) => paths,
        Err(why) => {
            return zbpe_usage(&format!(
                "{}: {}",
                ZBPE_VERB_EMPLACE,
                why, //
            ));
        }
    };
    zbpe_err("emplace: installing kit assets...");
    zbpe_err(&format!(
        "  parcel: {}",
        parcel.display(), //
    ));
    zbpe_err(&format!(
        "  burc: {}",
        burc.display(), //
    ));

    let result = match bpe::bpee_emplace_parcel(&parcel, &burc) {
        Ok(result) => result,
        Err(e) => {
            zbpe_err(&format!(
                "emplace: error: {}",
                e, //
            ));
            return ExitCode::from(ZBPE_EXIT_REFUSED);
        }
    };

    zbpe_out_json(serde_json::json!({
        "number": result.number,
        "kits_installed": result.kits_installed,
        "files_copied": result.files_copied,
        "commands_routed": result.commands_routed,
        "hooks_routed": result.hooks_routed,
        "canonical_platform": zbpe_text_or_null(&result.canonical_platform),
        "prior_number": zbpe_text_or_null(&result.prior_number),
        "owed": result.owed,
        "commit": zbpe_text_or_null(&result.commit),
    }));

    zbpe_err(&format!(
        "emplace: {} {} files, {} commands, {} hooks",
        ZBPE_EMPLACE_SUCCESS,
        result.files_copied,
        result.commands_routed,
        result.hooks_routed, //
    ));
    match &result.canonical_platform {
        Some(platform) => zbpe_err(&format!(
            "emplace: {} {}",
            ZBPE_EMPLACE_BINARY,
            platform, //
        )),
        None => zbpe_err(&format!(
            "emplace: {}",
            ZBPE_EMPLACE_NO_BINARY, //
        )),
    }
    if result.number == bpe::BPEE_UNPUBLISHED_NUMBER {
        zbpe_err(&format!(
            "emplace: {}",
            ZBPE_EMPLACE_UNPUBLISHED, //
        ));
    }
    match &result.prior_number {
        Some(prior) => zbpe_err(&format!(
            "emplace: {} {} to {} {}",
            ZBPE_EMPLACE_OWED_MOVING,
            bpe::bpee_number_phrase(prior),
            bpe::bpee_number_phrase(&result.number),
            ZBPE_EMPLACE_OWED_ASKS, //
        )),
        None => zbpe_err(&format!(
            "emplace: {}",
            ZBPE_EMPLACE_OWED_FIRST, //
        )),
    }
    for line in &result.owed {
        zbpe_err(&format!(
            "emplace:   {}",
            line, //
        ));
    }
    if let Some(regime) = &result.regime {
        zbpe_err(&format!(
            "emplace: {}",
            regime, //
        ));
    }
    match &result.commit {
        Some(commit) => zbpe_err(&format!(
            "emplace: {} {} {}",
            ZBPE_EMPLACE_COMMITTED,
            commit,
            ZBPE_EMPLACE_COMMITTED_WHERE, //
        )),
        None => zbpe_err(&format!(
            "emplace: {}",
            ZBPE_EMPLACE_UNCOMMITTED, //
        )),
    }
    ExitCode::SUCCESS
}

/// Removes the Claude Code integration the kits installed from the Colonia
/// whose `burc.env` it is handed, leaving the kit directories standing.
fn zbpe_vacate(rest: &[String]) -> ExitCode {
    let (parcel, burc) = match zbpe_paths(rest) {
        Ok(paths) => paths,
        Err(why) => {
            return zbpe_usage(&format!(
                "{}: {}",
                ZBPE_VERB_VACATE,
                why, //
            ));
        }
    };
    zbpe_err("vacate: removing kit assets...");
    zbpe_err(&format!(
        "  parcel: {}",
        parcel.display(), //
    ));
    zbpe_err(&format!(
        "  burc: {}",
        burc.display(), //
    ));

    let result = match bpe::bpee_vacate_parcel(&parcel, &burc) {
        Ok(result) => result,
        Err(e) => {
            zbpe_err(&format!(
                "vacate: error: {}",
                e, //
            ));
            return ExitCode::from(ZBPE_EXIT_REFUSED);
        }
    };

    for path in &result.removed {
        zbpe_err(&format!(
            "  removed: {}",
            path.display(), //
        ));
    }
    zbpe_out_json(serde_json::json!({
        "kits_removed": result.kits_removed,
        "files_deleted": result.files_deleted,
        "commands_removed": result.commands_removed,
        "hooks_removed": result.hooks_removed,
    }));
    zbpe_err(&format!(
        "vacate: success - {} files, {} commands, {} hooks removed",
        result.files_deleted,
        result.commands_removed,
        result.hooks_removed, //
    ));
    zbpe_err(&format!(
        "vacate: {}",
        ZBPE_VACATE_UNCOMMITTED, //
    ));
    ExitCode::SUCCESS
}

/// What the forming verb is handed: the forge's declaration, the target's, the
/// directory to form in, and the kits it may carry with their assets' signets.
struct zbpe_Forming {
    forge: PathBuf,
    burc: PathBuf,
    into: PathBuf,
    roster: bpe::bper_Roster,
}

/// The forming verb's arguments: each path named once, at least one kit, both
/// signets once, and nothing else.
fn zbpe_forming(rest: &[String]) -> Result<zbpe_Forming, String> {
    let mut forge: Option<PathBuf> = None;
    let mut burc: Option<PathBuf> = None;
    let mut into: Option<PathBuf> = None;
    let mut commands: Option<String> = None;
    let mut hooks: Option<String> = None;
    let mut kits: Vec<bpe::bper_Kit> = Vec::new();
    let mut at = rest.iter();
    while let Some(arg) = at.next() {
        let value = at.next().ok_or_else(|| {
            format!(
                "'{}' names no value",
                arg, //
            )
        })?;
        let once = |taken: bool| match taken {
            true => Err(format!(
                "'{}' is named twice",
                arg, //
            )),
            false => Ok(()),
        };
        match arg.as_str() {
            ZBPE_ARG_FORGE => {
                once(forge.is_some())?;
                forge = Some(PathBuf::from(value));
            }
            ZBPE_ARG_BURC => {
                once(burc.is_some())?;
                burc = Some(PathBuf::from(value));
            }
            ZBPE_ARG_INTO => {
                once(into.is_some())?;
                into = Some(PathBuf::from(value));
            }
            ZBPE_ARG_SLASH => {
                once(commands.is_some())?;
                commands = Some(value.clone());
            }
            ZBPE_ARG_HOOKS => {
                once(hooks.is_some())?;
                hooks = Some(value.clone());
            }
            ZBPE_ARG_KIT => {
                let (id, prefix) = value
                    .split_once(ZBPE_KIT_JOIN)
                    .filter(|(id, prefix)| !id.is_empty() && !prefix.is_empty())
                    .ok_or_else(|| {
                        format!(
                            "'{}' takes <kit>{}<prefix>, not '{}'",
                            ZBPE_ARG_KIT,
                            ZBPE_KIT_JOIN,
                            value, //
                        )
                    })?;
                if kits.iter().any(|kit| kit.id == id) {
                    return Err(format!(
                        "the kit '{}' is named twice",
                        id, //
                    ));
                }
                kits.push(bpe::bper_Kit {
                    id: id.to_string(),
                    cipher: prefix.to_string(),
                });
            }
            other => {
                return Err(format!(
                    "unknown argument '{}'",
                    other, //
                ));
            }
        }
    }
    let required = |name: &str| {
        format!(
            "'{}' is required",
            name, //
        )
    };
    if kits.is_empty() {
        return Err(required(ZBPE_ARG_KIT));
    }
    Ok(zbpe_Forming {
        forge: forge.ok_or_else(|| required(ZBPE_ARG_FORGE))?,
        burc: burc.ok_or_else(|| required(ZBPE_ARG_BURC))?,
        into: into.ok_or_else(|| required(ZBPE_ARG_INTO))?,
        roster: bpe::bper_Roster {
            kits,
            signets: bpe::bpee_Signets {
                command: commands.ok_or_else(|| required(ZBPE_ARG_SLASH))?,
                hook: hooks.ok_or_else(|| required(ZBPE_ARG_HOOKS))?,
            },
        },
    })
}

/// Forms a parcel at the forge whose declaration it is handed, for the target
/// whose declaration it is handed, into an empty directory, staging this very
/// executable as the parcel's install binary, and publishes it nowhere.
fn zbpe_truss(rest: &[String]) -> ExitCode {
    let forming = match zbpe_forming(rest) {
        Ok(forming) => forming,
        Err(why) => {
            return zbpe_usage(&format!(
                "{}: {}",
                ZBPE_VERB_TRUSS,
                why, //
            ));
        }
    };
    zbpe_err(&format!(
        "{}: forming a parcel...",
        ZBPE_VERB_TRUSS, //
    ));
    zbpe_err(&format!(
        "  forge: {}",
        forming.forge.display(), //
    ));
    zbpe_err(&format!(
        "  burc: {}",
        forming.burc.display(), //
    ));
    zbpe_err(&format!(
        "  into: {}",
        forming.into.display(), //
    ));

    let engine = match std::env::current_exe() {
        Ok(engine) => engine,
        Err(e) => {
            zbpe_err(&format!(
                "{}: error: this executable cannot name its own path to stage it: {}",
                ZBPE_VERB_TRUSS,
                e, //
            ));
            return ExitCode::from(ZBPE_EXIT_REFUSED);
        }
    };
    let result = match bpe::bper_form_parcel(
        &forming.forge,
        &forming.burc,
        &forming.into,
        &forming.roster,
        &engine,
    ) {
        Ok(result) => result,
        Err(e) => {
            zbpe_err(&format!(
                "{}: error: {}",
                ZBPE_VERB_TRUSS,
                e, //
            ));
            return ExitCode::from(ZBPE_EXIT_REFUSED);
        }
    };

    zbpe_out_json(serde_json::json!({
        "number": bpe::BPEE_UNPUBLISHED_NUMBER,
        "target": result.target,
        "forge": result.forge,
        "commit": result.commit,
        "platform": result.platform,
        "total_files": result.collected.total_files,
        "commands_routed": result.collected.commands_routed,
        "kit_counts": result.collected.kit_counts,
    }));
    zbpe_err(&format!(
        "{}: formed {} for {} from {} - {} files",
        ZBPE_VERB_TRUSS,
        bpe::bpee_number_phrase(bpe::BPEE_UNPUBLISHED_NUMBER),
        result.target,
        result.commit,
        result.collected.total_files, //
    ));
    ExitCode::SUCCESS
}

/// The process's own entry: the verbs beneath the floor's catch
/// (`brp::brprl_lanyard`), so a panic ends the process broke rather than on the
/// runtime's own code. Every other end is the body's.
fn main() -> ExitCode {
    brp::brprl_lanyard::brprl_run(zbpe_main)
}

/// The parcel engine's body: the verb its first argument names.
fn zbpe_main() -> ExitCode {
    let mut args: Vec<String> = Vec::new();
    for arg in std::env::args_os().skip(1) {
        match arg.into_string() {
            Ok(text) => args.push(text),
            Err(raw) => {
                return zbpe_usage(&format!(
                    "an argument is not text: {:?}",
                    raw, //
                ));
            }
        }
    }
    match args.first().map(String::as_str) {
        None => {
            for line in zbpe_usage_lines() {
                zbpe_out(&line);
            }
            ExitCode::SUCCESS
        }
        Some(ZBPE_EXERGUE_FLAG) => {
            zbpe_out(ZBPE_POSITION);
            ExitCode::SUCCESS
        }
        Some(ZBPE_VERB_EMPLACE) => zbpe_emplace(&args[1..]),
        Some(ZBPE_VERB_VACATE) => zbpe_vacate(&args[1..]),
        Some(ZBPE_VERB_TRUSS) => zbpe_truss(&args[1..]),
        Some(other) => zbpe_usage(&format!(
            "unknown verb '{}'",
            other, //
        )),
    }
}

// eof
