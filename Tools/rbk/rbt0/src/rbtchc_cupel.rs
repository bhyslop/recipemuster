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
//
// Author: Brad Hyslop <bhyslop@scaleinvariant.org>
//
// RBTDRU — cupel: static reads of shipped rb source.
//
// A cupel is the assay vessel in which base metals are driven off and the
// noble metal remains. This fixture reads two surfaces of the shipped kits:
// the python cloud steps, held to a stdlib import floor and a subprocess
// tool floor, and the command-position `export`s of shipped rb bash, held to
// a roster naming each one rb makes on purpose. No bash command dependency
// is classified here.
//
// This module is the fixture frame: the python step floors (the POSIX floor
// and the curated GCB container-tool list a subprocess argv[0] is classified
// against, and the stdlib import floor), the export roster, the shared
// finding/result types, the corpus walk, the trace-file reporting, and the
// case/fixture wiring. Two sibling modules carry the reading:
//   - rbtchb_bash   — the command-position lexer the export case reads.
//   - rbtchy_python — the python cloud-step conformance scan (import floor,
//                     dynamic-import ban, subprocess argv[0] tool floor).
//
// Corpus scope — only the release-relevant kit roots (Tools/buk, Tools/rbk) are
// read. These are the kits that ship in the recipe-bottle consumer release;
// other kits under Tools/ are separate products. A kit adopts the reading by
// being added to ZRBTCHC_KIT_ROOTS — opt-in, never by default. ABANDONED* and
// FUTURE* directories are excluded (dead / not-yet-live).
//
// Two cases: the python cloud steps (rbtchy_python) and the export roster.

use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf, //
};

use crate::rbtcee_case;
use crate::rbtcee_engine::{
    rbtcee_Case,
    rbtcee_Disposition,
    rbtcee_Fixture,
    rbtcee_Tariff,
    rbtcee_Verdict, //
};
use crate::rbtcem_manifest::RBTCEM_FIXTURE_CUPEL;
use crate::rbtchb_bash::{
    zrbtchb_command_words,
    zrbtchb_read_word, //
};
use crate::rbtchy_python::zrbtchy_scan_python;

// ── Corpus location ─────────────────────────────────────────

/// Repo-relative directory holding all kit trees, walked per release kit root.
pub(crate) const ZRBTCHC_TOOLS_SUBDIR: &str = "Tools";

/// Release-relevant kit roots under Tools/, each walked recursively. Only these
/// kits ship in the recipe-bottle consumer release, so only these are read.
/// Names are directory basenames under Tools/; adding one opts that kit in
/// deliberately.
pub(crate) const ZRBTCHC_KIT_ROOTS: &[&str] = &[
    "buk",
    "rbk", //
];

/// Extension (no dot) selecting bash files from the corpus walk.
pub(crate) const ZRBTCHC_SH_EXT: &str = "sh";

/// Extension (no dot) selecting python cloud-step files. Python is scanned
/// only under the GCB job directories (rbgj*) — other python in the kit roots
/// (e.g. in-bottle attack scripts) is not cloud-step surface.
pub(crate) const ZRBTCHC_PY_EXT: &str = "py";

/// Directory-name prefix marking the Google Cloud Build job family. Any file
/// under a `Tools/rbk/rbgj*` directory is cloud-step surface. Selecting by this
/// prefix — rather than a hardcoded directory list — keeps the selection
/// drift-proof as new rbgj* job groups are added.
pub(crate) const ZRBTCHC_GCB_DIR_PREFIX: &str = "rbgj";

/// Directory prefixes excluded from every walk: `ABANDONED*` is dead code kept
/// for reference, and `FUTURE*` is not-yet-live code, neither held to a reading.
pub(crate) const ZRBTCHC_LINT_EXCLUDED_DIR_PREFIXES: &[&str] = &[
    "ABANDONED",
    "FUTURE", //
];

/// Filename affixes for the per-case trace files written into the case dir:
/// `cupel-<label>-findings.txt` (violations) and `cupel-<label>-inventory.txt`
/// (everything the case read, allowed or not). The inventory is the empirical
/// basis for curating a floor or a roster; it is always emitted, independent of
/// pass/fail.
pub(crate) const ZRBTCHC_TRACE_PREFIX: &str = "cupel-";
pub(crate) const ZRBTCHC_FINDINGS_SUFFIX: &str = "-findings.txt";
pub(crate) const ZRBTCHC_INVENTORY_SUFFIX: &str = "-inventory.txt";

/// Case labels — name the findings trace and the verdict message per case.
pub(crate) const ZRBTCHC_LABEL_PY: &str = "py";
pub(crate) const ZRBTCHC_LABEL_EXPORT: &str = "export";

/// The kit root under Tools/ whose bash the export roster reads: shipped rb
/// bash. BUK exports by design (its regime inlets), so it stands outside.
pub(crate) const ZRBTCHC_EXPORT_KIT_ROOT: &str = "rbk";

/// The export roster — every command-position `export` shipped rb bash makes
/// on purpose, as (repo-relative file, exported name). rb's regime values reach
/// compose by env file, never by the bottle door's environment, so the only
/// entry is a foreign tool's home a cloud step script hands to gpg.
pub(crate) const ZRBTCHC_EXPORT_ROSTER: &[(&str, &str)] = &[(
    "Tools/rbk/rbgjs0/rbgjs-gpg-verify-sums.sh",
    "GNUPGHOME", //
)];

/// The python case's POSIX subprocess floor — the utilities a python cloud
/// step's `subprocess` argv[0] may name in any controlled builder, POSIX
/// mandating them wherever a shell runs. A step's argv[0] clears against this
/// floor or the curated GCB container-tool list below.
pub(crate) const ZRBTCHC_POSIX_FLOOR: &[&str] = &[
    "chmod",
    "cp",
    "date",
    "find",
    "mkdir",
    "mv",
    "rm",
    "sleep",
    "sort",
    "stty", //
];

/// The python case's curated GCB container-tool list — the external commands
/// present in the controlled builder images (alpine/docker→busybox,
/// gcloud→Debian, gcrane:debug→busybox, the wsl-underpin fetch step→Debian)
/// that a cloud step may spawn. A python `subprocess` argv[0] literal clears
/// against the POSIX floor above or this list. Membership is
/// per-container-presence, not portability: each entry is empirically present
/// in the controlled builder that uses it — openssl/gpg/apt-get on the Debian
/// wsl-underpin fetch builder, gcrane/tar in gcrane:debug busybox — while jq is
/// absent everywhere, so a step reaching for a tool outside its controlled
/// container still fails — a supply-chain conformance check, not merely a
/// portability one.
pub(crate) const ZRBTCHC_GCB_ALLOWED: &[&str] = &[
    "apt-get",
    "awk",
    "cat",
    "curl",
    "cut",
    "docker",
    // gcloud: rbgjv02's SLSA provenance describe subprocess-runs it in the
    // cloud-sdk builder, where it is native.
    "gcloud",
    "gcrane",
    "gpg",
    "grep",
    "head",
    "ls",
    // mktemp: rbgjs-gpg-verify-sums.sh's clean throwaway GNUPGHOME, native on
    // the Debian wsl-underpin fetch builder.
    "mktemp",
    "openssl",
    "sha256sum",
    "shasum",
    "tar",
    "tr",
    "wget", //
];

/// Python stdlib import floor — the module roots a python cloud step may
/// import, enumerated empirically as the union over Tools/rbk/rbgj*/*.py.
/// Stdlib-only is the criterion: a third-party
/// import binds a step to the floating builder's unpinned pip set — the same
/// drift class the bash allowlist exists to stop. `subprocess` is sanctioned
/// only because its argv[0] literals are scanned against the GCB tool floor;
/// dynamic-import surface (importlib / __import__ / exec / eval) is banned
/// outright in the scan, never via this list.
pub(crate) const ZRBTCHC_PY_IMPORT_ALLOWED: &[&str] = &[
    "base64",
    "datetime",
    "io",
    "json",
    "os",
    "re",
    "socket",
    "subprocess",
    "sys",
    "tarfile",
    "time",
    "urllib", //
];

// ── Findings ────────────────────────────────────────────────

/// A single violation: where it is and why it failed.
#[derive(Clone, Debug)]
pub(crate) struct zrbtchc_Finding {
    pub(crate) file: String,
    pub(crate) line: usize,
    pub(crate) command: String,
    pub(crate) detail: String,
}

/// One scan's result: violations, plus the inventory of what the scan read
/// (deduplicated and sorted) — the empirical basis for curating a floor or a
/// roster.
pub(crate) struct zrbtchc_ScanResult {
    pub(crate) findings: Vec<zrbtchc_Finding>,
    pub(crate) inventory: BTreeSet<String>,
}

// ── Corpus walk ─────────────────────────────────────────────

/// Recursively collect every file with extension `ext` under `dir` into
/// `out`, skipping any subdirectory whose basename begins with one of
/// `excluded_prefixes`.
pub(crate) fn zrbtchc_walk_ext(
    dir: &Path,
    ext: &str,
    excluded_prefixes: &[&str],
    out: &mut Vec<PathBuf>,
) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let excluded = path
                .file_name()
                .and_then(|s| s.to_str())
                .map(|name| {
                    excluded_prefixes
                        .iter()
                        .any(|prefix| name.starts_with(prefix))
                })
                .unwrap_or(false);
            if excluded {
                continue;
            }
            zrbtchc_walk_ext(&path, ext, excluded_prefixes, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some(ext) {
            out.push(path);
        }
    }
}

/// True when `path` lies under a Google Cloud Build job directory (any path
/// component beginning with the rbgj prefix).
pub(crate) fn zrbtchc_is_gcb(path: &Path) -> bool {
    path.components().any(|comp| {
        comp.as_os_str()
            .to_str()
            .map(|s| s.starts_with(ZRBTCHC_GCB_DIR_PREFIX))
            .unwrap_or(false)
    })
}

// ── Reporting ───────────────────────────────────────────────

/// Render findings as a stable one-per-line report.
fn zrbtchc_render(findings: &[zrbtchc_Finding]) -> String {
    let mut report = String::new();
    for f in findings {
        report.push_str(&format!(
            "{}:{}: {} — {}\n",
            f.file,
            f.line,
            f.command,
            f.detail, //
        ));
    }
    report
}

/// Persist a scan's findings and inventory traces into the case dir and turn
/// the result into a verdict. `what` names the violation class in the fail
/// message (e.g. "python step-conformance violation(s)").
fn zrbtchc_report(
    dir: &Path,
    label: &str,
    scan: &zrbtchc_ScanResult,
    what: &str,
) -> rbtcee_Verdict {
    let findings = &scan.findings;
    let report = zrbtchc_render(findings);
    let findings_name = format!(
        "{}{}{}",
        ZRBTCHC_TRACE_PREFIX,
        label,
        ZRBTCHC_FINDINGS_SUFFIX, //
    );
    let _ = std::fs::write(dir.join(findings_name), &report);

    let mut inventory_report = String::new();
    for cmd in &scan.inventory {
        inventory_report.push_str(cmd);
        inventory_report.push('\n');
    }
    let inventory_name = format!(
        "{}{}{}",
        ZRBTCHC_TRACE_PREFIX,
        label,
        ZRBTCHC_INVENTORY_SUFFIX, //
    );
    let _ = std::fs::write(dir.join(inventory_name), &inventory_report);

    if findings.is_empty() {
        rbtcee_Verdict::Pass
    } else {
        rbtcee_Verdict::Fail(format!(
            "{} {}:\n{}",
            findings.len(),
            what,
            report, //
        ))
    }
}

/// Drive the python cloud-step scan, persist its traces, and fail the verdict
/// when any violation remains.
fn zrbtchc_run_python(dir: &Path) -> rbtcee_Verdict {
    let root = match std::env::current_dir() {
        Ok(r) => r,
        Err(e) => {
            return rbtcee_Verdict::Fail(format!(
                "cannot get cwd: {}",
                e, //
            ));
        }
    };
    let tools = root.join(ZRBTCHC_TOOLS_SUBDIR);
    let scan = match zrbtchy_scan_python(&tools) {
        Ok(s) => s,
        Err(e) => return rbtcee_Verdict::Fail(e),
    };
    zrbtchc_report(
        dir,
        ZRBTCHC_LABEL_PY,
        &scan,
        "python step-conformance violation(s)",
    )
}

/// The names one source line's command-position `export` hands on, in order:
/// each word after the first `export` up to the next separator or comment,
/// flags skipped and any `=value` dropped. Words are read with the cupel
/// lexer's own word reader, so a quoted value is one word. A line carrying no
/// `export` word yields nothing.
pub(crate) fn zrbtchc_export_names(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0usize;
    let mut row = 1usize;
    let mut in_export = false;
    let mut names: Vec<String> = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c == '#' {
            break;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if matches!(c, ';' | '|' | '&' | '<' | '>' | '(' | ')' | '`') {
            if in_export {
                break;
            }
            i += 1;
            continue;
        }
        let start = i;
        let word = zrbtchb_read_word(&chars, &mut i, &mut row);
        if i == start {
            i += 1;
            continue;
        }
        if in_export {
            if word.starts_with('-') {
                continue;
            }
            names.push(word.split('=').next().unwrap_or("").to_string());
        } else if word == "export" {
            in_export = true;
        }
    }
    names
}

/// Read every command-position `export` in shipped rb bash and fail on any the
/// roster does not name, and on any roster entry no export answers, so the
/// roster can never outlive the line it names.
fn zrbtchc_run_exports(dir: &Path) -> rbtcee_Verdict {
    let root = match std::env::current_dir() {
        Ok(r) => r,
        Err(e) => {
            return rbtcee_Verdict::Fail(format!(
                "cannot get cwd: {}",
                e, //
            ));
        }
    };
    let mut files: Vec<PathBuf> = Vec::new();
    zrbtchc_walk_ext(
        &root
            .join(ZRBTCHC_TOOLS_SUBDIR)
            .join(ZRBTCHC_EXPORT_KIT_ROOT),
        ZRBTCHC_SH_EXT,
        ZRBTCHC_LINT_EXCLUDED_DIR_PREFIXES,
        &mut files,
    );
    files.sort();

    let mut answered = vec![false; ZRBTCHC_EXPORT_ROSTER.len()];
    let mut findings: Vec<zrbtchc_Finding> = Vec::new();
    let mut inventory: BTreeSet<String> = BTreeSet::new();
    for path in &files {
        let src = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                return rbtcee_Verdict::Fail(format!(
                    "read {} failed: {}",
                    path.display(),
                    e, //
                ));
            }
        };
        let lines: Vec<&str> = src.lines().collect();
        let rel = crate::rbtcep_platform::rbtcep_repo_rel(&root, path);
        for (line, command) in zrbtchb_command_words(&src) {
            if command != "export" {
                continue;
            }
            let text = lines.get(line.wrapping_sub(1)).copied().unwrap_or("");
            let names = zrbtchc_export_names(text);
            for name in &names {
                inventory.insert(name.clone());
            }
            let entry = ZRBTCHC_EXPORT_ROSTER
                .iter()
                .position(|(file, name)| *file == rel && names.len() == 1 && names[0] == *name);
            match entry {
                Some(k) => answered[k] = true,
                None => findings.push(zrbtchc_Finding {
                    file: rel.clone(),
                    line,
                    command: format!(
                        "export {}",
                        names.join(" "), //
                    ),
                    detail: "an export the roster does not name".to_string(),
                }),
            }
        }
    }
    for (k, (file, name)) in ZRBTCHC_EXPORT_ROSTER.iter().enumerate() {
        if !answered[k] {
            findings.push(zrbtchc_Finding {
                file: file.to_string(),
                line: 0,
                command: format!(
                    "export {}",
                    name, //
                ),
                detail: "a roster entry no export answers".to_string(),
            });
        }
    }
    let scan = zrbtchc_ScanResult {
        findings,
        inventory,
    };
    zrbtchc_report(
        dir,
        ZRBTCHC_LABEL_EXPORT,
        &scan,
        "export roster violation(s) in shipped rb bash",
    )
}

// ── Cases and fixture ───────────────────────────────────────

fn rbtchc_gcb_python(dir: &Path) -> rbtcee_Verdict {
    zrbtchc_run_python(dir)
}

fn rbtchc_kit_exports(dir: &Path) -> rbtcee_Verdict {
    zrbtchc_run_exports(dir)
}

pub static RBTCHC_CASES_CUPEL: &[rbtcee_Case] = &[
    rbtcee_case!(rbtchc_gcb_python),
    rbtcee_case!(rbtchc_kit_exports), //
];

pub static RBTCHC_FIXTURE_CUPEL: rbtcee_Fixture = rbtcee_Fixture {
    name: RBTCEM_FIXTURE_CUPEL,
    disposition: rbtcee_Disposition::Independent,
    setup: None,
    teardown: None,
    cases: RBTCHC_CASES_CUPEL,
    credless: true,
    tariff: rbtcee_Tariff {
        min_secs: None,
        max_secs: None,
        invocations: Some(0),
    },
};
