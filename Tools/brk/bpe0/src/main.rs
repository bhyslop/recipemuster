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
//! `ZBPEM_VERB_TRUSS`, spelled there alone.
//!
//! Run with `--exergue` as its first argument it prints the position the
//! kennel's converge struck it at, and nothing else.
//!
//! Output discipline: all emission via zbpem_out and zbpem_err — no direct
//! println!/eprintln! elsewhere. The library writes to no console; this file is
//! the one place its results are reported.

#![deny(warnings)]
#![allow(non_camel_case_types)]

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

/// The kennel's question, asked before every launch of a reader app.
const ZBPEM_EXERGUE_FLAG: &str = "--exergue";

/// The position the kennel's converge states into the compile. A compile
/// standing outside the kennel's doors states none and stops here: a binary
/// answering the kennel with text that means nothing would be believed.
const ZBPEM_POSITION: &str = env!(
    "BKCH_COLLAR_POSITION",
    "BKCH_COLLAR_POSITION is unset, so this build cannot state the position it was taken at; bpx is built through the kennel's doors, which state it: tt/bkw-h.Heel.sh bpen_app"
);

/// The two verbs each spelled by the bootstrap that execs it, and the verb
/// that forms a parcel, spelled by whoever forms one.
const ZBPEM_VERB_EMPLACE: &str = "emplace";
const ZBPEM_VERB_VACATE: &str = "vacate";
const ZBPEM_VERB_TRUSS: &str = "truss";

/// The two arguments each install verb takes; the forming verb takes the
/// target's the same way.
const ZBPEM_ARG_PARCEL: &str = "--parcel";
const ZBPEM_ARG_BURC: &str = "--burc";

/// The forming verb's own arguments: the forge's declaration, the directory to
/// form in, one kit it may carry per `--kit` as `<kit>=<prefix>`, and what a
/// slash-command file and a hook file wear after that prefix.
const ZBPEM_ARG_FORGE: &str = "--forge";
const ZBPEM_ARG_INTO: &str = "--into";
const ZBPEM_ARG_KIT: &str = "--kit";
const ZBPEM_ARG_SLASH: &str = "--slash";
const ZBPEM_ARG_HOOKS: &str = "--hooks";
const ZBPEM_KIT_JOIN: char = '=';

/// A refusal of the act, and a refusal of the call's shape.
const ZBPEM_EXIT_REFUSED: u8 = 1;
const ZBPEM_EXIT_USAGE: u8 = 2;

/// The usage, composed rather than spelled whole, so each verb's name stands
/// in its own constant alone.
fn zbpem_usage_lines() -> Vec<String> {
    vec![
        "bpx: form a parcel, or install or uninstall an extracted one through its own engine"
            .to_string(),
        String::new(),
        format!(
            "  bpx {} --parcel <parcel-dir> --burc <target burc.env, or a seat's directory>",
            ZBPEM_VERB_EMPLACE, //
        ),
        format!(
            "  bpx {}  --parcel <parcel-dir> --burc <target burc.env>",
            ZBPEM_VERB_VACATE, //
        ),
        format!(
            "  bpx {} {} <forge burc.env> {} <target burc.env> {} <empty or absent dir>",
            ZBPEM_VERB_TRUSS,
            ZBPEM_ARG_FORGE,
            ZBPEM_ARG_BURC,
            ZBPEM_ARG_INTO, //
        ),
        format!(
            "        {} <kit>{}<prefix> [{} ...] {} <after-prefix> {} <after-prefix>",
            ZBPEM_ARG_KIT,
            ZBPEM_KIT_JOIN,
            ZBPEM_ARG_KIT,
            ZBPEM_ARG_SLASH,
            ZBPEM_ARG_HOOKS, //
        ),
        String::new(),
        "The parcel's bootstraps exec it: bpi_install.sh and bpu_uninstall.sh at the parcel's root."
            .to_string(),
        format!(
            "{} forms from the commit the forge stands at, refusing any uncommitted file, and publishes nothing.",
            ZBPEM_VERB_TRUSS, //
        ),
    ]
}

// THE INSTALL'S RESULT PHRASES, each the fixed text of one line the emplace
// prints once its install has landed, without the `emplace:` tag; a phrase a
// value interrupts stands in pieces, the connecting words staying beside their
// holes. Read by nothing: no track reads a door's output.

/// The success line's opening, ahead of its counts.
const ZBPEM_EMPLACE_SUCCESS: &str = "success -";
/// The binary line where a taken kit carries any, ahead of the platform and the
/// names laid.
const ZBPEM_EMPLACE_BINARY: &str = "canonical binaries emplaced for";
/// The binary line where none does.
const ZBPEM_EMPLACE_NO_BINARY: &str = "no canonical binary emplaced - no taken kit carries one";
/// The owed heading over a prior edition, ahead of the prior parcel's words.
const ZBPEM_EMPLACE_OWED_MOVING: &str = "owed - what moving from";
/// That heading's close, after the new parcel's words.
const ZBPEM_EMPLACE_OWED_ASKS: &str = "asks of your own files:";
/// The line where the parcel laid was published nowhere.
const ZBPEM_EMPLACE_UNPUBLISHED: &str =
    "the parcel is unpublished - its identity file names no published number";
/// The owed heading on a first install.
const ZBPEM_EMPLACE_OWED_FIRST: &str = "owed - what this install asks of your own files:";
/// The commit line, ahead of the commit.
const ZBPEM_EMPLACE_COMMITTED: &str = "committed the lay as";
/// The commit line's close, after the commit.
const ZBPEM_EMPLACE_COMMITTED_WHERE: &str = "in the seat's own repository";
/// The line where the install committed nothing.
const ZBPEM_EMPLACE_UNCOMMITTED: &str =
    "nothing was committed - review the working tree and commit any install delta";
/// The vacate's closing line.
const ZBPEM_VACATE_UNCOMMITTED: &str =
    "nothing was committed - review the working tree and commit any uninstall delta";

/// One line on stdout. A stream that cannot be written leaves nowhere to say
/// so, and the exit is the one report left.
fn zbpem_out(line: &str) {
    if writeln!(
        std::io::stdout(),
        "{}",
        line, //
    )
    .is_err()
    {
        std::process::exit(i32::from(ZBPEM_EXIT_REFUSED));
    }
}

/// One line on stderr, on the same terms.
fn zbpem_err(line: &str) {
    if writeln!(
        std::io::stderr(),
        "{}",
        line, //
    )
    .is_err()
    {
        std::process::exit(i32::from(ZBPEM_EXIT_REFUSED));
    }
}

/// The usage, and the exit a refused shape takes.
fn zbpem_usage(why: &str) -> ExitCode {
    zbpem_err(&format!(
        "bpx: {}",
        why, //
    ));
    for line in zbpem_usage_lines() {
        zbpem_err(&line);
    }
    ExitCode::from(ZBPEM_EXIT_USAGE)
}

/// The parcel and the target a verb is handed: both named, each once, and
/// nothing else.
fn zbpem_paths(rest: &[String]) -> Result<(PathBuf, PathBuf), String> {
    let mut parcel: Option<PathBuf> = None;
    let mut burc: Option<PathBuf> = None;
    let mut at = rest.iter();
    while let Some(arg) = at.next() {
        let slot = match arg.as_str() {
            ZBPEM_ARG_PARCEL => &mut parcel,
            ZBPEM_ARG_BURC => &mut burc,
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
            ZBPEM_ARG_PARCEL, //
        )),
        (_, None) => Err(format!(
            "'{}' is required",
            ZBPEM_ARG_BURC, //
        )),
    }
}

/// A JSON value on stdout, pretty, for a caller that reads it.
fn zbpem_out_json(value: serde_json::Value) {
    match serde_json::to_string_pretty(&value) {
        Ok(text) => zbpem_out(&text),
        Err(e) => zbpem_err(&format!(
            "bpx: the summary would not compose: {}",
            e, //
        )),
    }
}

/// An optional text as JSON: the text, or null.
fn zbpem_text_or_null(text: &Option<String>) -> serde_json::Value {
    match text {
        Some(t) => serde_json::Value::String(t.clone()),
        None => serde_json::Value::Null,
    }
}

/// Installs the kits an extracted parcel carries into the Colonia whose
/// `burc.env` it is handed, under the behest the parcel carries, laying
/// each canonical binary a taken kit carries.
fn zbpem_emplace(rest: &[String]) -> ExitCode {
    let (parcel, burc) = match zbpem_paths(rest) {
        Ok(paths) => paths,
        Err(why) => {
            return zbpem_usage(&format!(
                "{}: {}",
                ZBPEM_VERB_EMPLACE,
                why, //
            ));
        }
    };
    zbpem_err("emplace: installing kit assets...");
    zbpem_err(&format!(
        "  parcel: {}",
        parcel.display(), //
    ));
    zbpem_err(&format!(
        "  burc: {}",
        burc.display(), //
    ));

    let result = match bpe::bpee_emplace_parcel(&parcel, &burc) {
        Ok(result) => result,
        Err(e) => {
            zbpem_err(&format!(
                "emplace: error: {}",
                e, //
            ));
            return ExitCode::from(ZBPEM_EXIT_REFUSED);
        }
    };

    zbpem_out_json(serde_json::json!({
        "number": result.number,
        "kits_installed": result.kits_installed,
        "files_copied": result.files_copied,
        "commands_routed": result.commands_routed,
        "hooks_routed": result.hooks_routed,
        "canonical_platform": zbpem_text_or_null(&result.canonical_platform),
        "canonical_names": result.canonical_names,
        "prior_number": zbpem_text_or_null(&result.prior_number),
        "owed": result.owed,
        "commit": zbpem_text_or_null(&result.commit),
    }));

    zbpem_err(&format!(
        "emplace: {} {} files, {} commands, {} hooks",
        ZBPEM_EMPLACE_SUCCESS,
        result.files_copied,
        result.commands_routed,
        result.hooks_routed, //
    ));
    match &result.canonical_platform {
        Some(platform) => zbpem_err(&format!(
            "emplace: {} {}: {}",
            ZBPEM_EMPLACE_BINARY,
            platform,
            result.canonical_names.join(", "), //
        )),
        None => zbpem_err(&format!(
            "emplace: {}",
            ZBPEM_EMPLACE_NO_BINARY, //
        )),
    }
    if result.number == bpe::BPEE_UNPUBLISHED_NUMBER {
        zbpem_err(&format!(
            "emplace: {}",
            ZBPEM_EMPLACE_UNPUBLISHED, //
        ));
    }
    match &result.prior_number {
        Some(prior) => zbpem_err(&format!(
            "emplace: {} {} to {} {}",
            ZBPEM_EMPLACE_OWED_MOVING,
            bpe::bpee_number_phrase(prior),
            bpe::bpee_number_phrase(&result.number),
            ZBPEM_EMPLACE_OWED_ASKS, //
        )),
        None => zbpem_err(&format!(
            "emplace: {}",
            ZBPEM_EMPLACE_OWED_FIRST, //
        )),
    }
    for line in &result.owed {
        zbpem_err(&format!(
            "emplace:   {}",
            line, //
        ));
    }
    if let Some(regime) = &result.regime {
        zbpem_err(&format!(
            "emplace: {}",
            regime, //
        ));
    }
    match &result.commit {
        Some(commit) => zbpem_err(&format!(
            "emplace: {} {} {}",
            ZBPEM_EMPLACE_COMMITTED,
            commit,
            ZBPEM_EMPLACE_COMMITTED_WHERE, //
        )),
        None => zbpem_err(&format!(
            "emplace: {}",
            ZBPEM_EMPLACE_UNCOMMITTED, //
        )),
    }
    ExitCode::SUCCESS
}

/// Removes the Claude Code integration the kits installed from the Colonia
/// whose `burc.env` it is handed, leaving the kit directories standing.
fn zbpem_vacate(rest: &[String]) -> ExitCode {
    let (parcel, burc) = match zbpem_paths(rest) {
        Ok(paths) => paths,
        Err(why) => {
            return zbpem_usage(&format!(
                "{}: {}",
                ZBPEM_VERB_VACATE,
                why, //
            ));
        }
    };
    zbpem_err("vacate: removing kit assets...");
    zbpem_err(&format!(
        "  parcel: {}",
        parcel.display(), //
    ));
    zbpem_err(&format!(
        "  burc: {}",
        burc.display(), //
    ));

    let result = match bpe::bpee_vacate_parcel(&parcel, &burc) {
        Ok(result) => result,
        Err(e) => {
            zbpem_err(&format!(
                "vacate: error: {}",
                e, //
            ));
            return ExitCode::from(ZBPEM_EXIT_REFUSED);
        }
    };

    for path in &result.removed {
        zbpem_err(&format!(
            "  removed: {}",
            path.display(), //
        ));
    }
    zbpem_out_json(serde_json::json!({
        "kits_removed": result.kits_removed,
        "files_deleted": result.files_deleted,
        "commands_removed": result.commands_removed,
        "hooks_removed": result.hooks_removed,
    }));
    zbpem_err(&format!(
        "vacate: success - {} files, {} commands, {} hooks removed",
        result.files_deleted,
        result.commands_removed,
        result.hooks_removed, //
    ));
    zbpem_err(&format!(
        "vacate: {}",
        ZBPEM_VACATE_UNCOMMITTED, //
    ));
    ExitCode::SUCCESS
}

/// What the forming verb is handed: the forge's declaration, the target's, the
/// directory to form in, and the kits it may carry with their assets' signets.
struct zbpem_Forming {
    forge: PathBuf,
    burc: PathBuf,
    into: PathBuf,
    roster: bpe::bper_Roster,
}

/// The forming verb's arguments: each path named once, at least one kit, both
/// signets once, and nothing else.
fn zbpem_forming(rest: &[String]) -> Result<zbpem_Forming, String> {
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
            ZBPEM_ARG_FORGE => {
                once(forge.is_some())?;
                forge = Some(PathBuf::from(value));
            }
            ZBPEM_ARG_BURC => {
                once(burc.is_some())?;
                burc = Some(PathBuf::from(value));
            }
            ZBPEM_ARG_INTO => {
                once(into.is_some())?;
                into = Some(PathBuf::from(value));
            }
            ZBPEM_ARG_SLASH => {
                once(commands.is_some())?;
                commands = Some(value.clone());
            }
            ZBPEM_ARG_HOOKS => {
                once(hooks.is_some())?;
                hooks = Some(value.clone());
            }
            ZBPEM_ARG_KIT => {
                let (id, prefix) = value
                    .split_once(ZBPEM_KIT_JOIN)
                    .filter(|(id, prefix)| !id.is_empty() && !prefix.is_empty())
                    .ok_or_else(|| {
                        format!(
                            "'{}' takes <kit>{}<prefix>, not '{}'",
                            ZBPEM_ARG_KIT,
                            ZBPEM_KIT_JOIN,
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
        return Err(required(ZBPEM_ARG_KIT));
    }
    Ok(zbpem_Forming {
        forge: forge.ok_or_else(|| required(ZBPEM_ARG_FORGE))?,
        burc: burc.ok_or_else(|| required(ZBPEM_ARG_BURC))?,
        into: into.ok_or_else(|| required(ZBPEM_ARG_INTO))?,
        roster: bpe::bper_Roster {
            kits,
            signets: bpe::bpee_Signets {
                command: commands.ok_or_else(|| required(ZBPEM_ARG_SLASH))?,
                hook: hooks.ok_or_else(|| required(ZBPEM_ARG_HOOKS))?,
            },
        },
    })
}

/// Forms a parcel at the forge whose declaration it is handed, for the target
/// whose declaration it is handed, into an empty directory, staging this very
/// executable as the parcel's install binary, and publishes it nowhere.
fn zbpem_truss(rest: &[String]) -> ExitCode {
    let forming = match zbpem_forming(rest) {
        Ok(forming) => forming,
        Err(why) => {
            return zbpem_usage(&format!(
                "{}: {}",
                ZBPEM_VERB_TRUSS,
                why, //
            ));
        }
    };
    zbpem_err(&format!(
        "{}: forming a parcel...",
        ZBPEM_VERB_TRUSS, //
    ));
    zbpem_err(&format!(
        "  forge: {}",
        forming.forge.display(), //
    ));
    zbpem_err(&format!(
        "  burc: {}",
        forming.burc.display(), //
    ));
    zbpem_err(&format!(
        "  into: {}",
        forming.into.display(), //
    ));

    let engine = match std::env::current_exe() {
        Ok(engine) => engine,
        Err(e) => {
            zbpem_err(&format!(
                "{}: error: this executable cannot name its own path to stage it: {}",
                ZBPEM_VERB_TRUSS,
                e, //
            ));
            return ExitCode::from(ZBPEM_EXIT_REFUSED);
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
            zbpem_err(&format!(
                "{}: error: {}",
                ZBPEM_VERB_TRUSS,
                e, //
            ));
            return ExitCode::from(ZBPEM_EXIT_REFUSED);
        }
    };

    zbpem_out_json(serde_json::json!({
        "number": bpe::BPEE_UNPUBLISHED_NUMBER,
        "target": result.target,
        "forge": result.forge,
        "commit": result.commit,
        "platform": result.platform,
        "total_files": result.collected.total_files,
        "commands_routed": result.collected.commands_routed,
        "kit_counts": result.collected.kit_counts,
    }));
    zbpem_err(&format!(
        "{}: formed {} for {} from {} - {} files",
        ZBPEM_VERB_TRUSS,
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
    brp::brprl_lanyard::brprl_run(zbpem_main)
}

/// The parcel engine's body: the verb its first argument names.
fn zbpem_main() -> ExitCode {
    let mut args: Vec<String> = Vec::new();
    for arg in std::env::args_os().skip(1) {
        match arg.into_string() {
            Ok(text) => args.push(text),
            Err(raw) => {
                return zbpem_usage(&format!(
                    "an argument is not text: {:?}",
                    raw, //
                ));
            }
        }
    }
    match args.first().map(String::as_str) {
        None => {
            for line in zbpem_usage_lines() {
                zbpem_out(&line);
            }
            ExitCode::SUCCESS
        }
        Some(ZBPEM_EXERGUE_FLAG) => {
            zbpem_out(ZBPEM_POSITION);
            ExitCode::SUCCESS
        }
        Some(ZBPEM_VERB_EMPLACE) => zbpem_emplace(&args[1..]),
        Some(ZBPEM_VERB_VACATE) => zbpem_vacate(&args[1..]),
        Some(ZBPEM_VERB_TRUSS) => zbpem_truss(&args[1..]),
        Some(other) => zbpem_usage(&format!(
            "unknown verb '{}'",
            other, //
        )),
    }
}

// eof
