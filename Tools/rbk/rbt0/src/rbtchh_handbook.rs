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
// RBTDRF — handbook-render reveille-tier fixture for theurge
//
// Exercises every handbook display tabtarget and reports per-case pass/fail.
// Each render case invokes a handbook colophon with no arguments and asserts
// exit 0. One case beside them judges the address those handbooks' links open:
// the kit's own with the setting blank, the setting's own where it is filled.

use std::path::Path;

use crate::rbtcee_case;
use crate::rbtcee_engine::{
    rbtcee_Case,
    rbtcee_Disposition,
    rbtcee_Fixture,
    rbtcee_Tariff,
    rbtcee_Verdict, //
};
use crate::rbtcei_invocation::{
    rbtcei_find_tabtarget_global,
    rbtcei_rooted_tabtarget_command, //
};
use crate::rbtcem_manifest::RBTCEM_FIXTURE_HANDBOOK_RENDER;
use crate::rbtcep_platform::rbtcep_native_to_posix;
use crate::rbtchf_fast::{
    rbtchf_run_bash,
    RBTCHF_RBK_ROOT, //
};
use crate::rbtgeb_breviary::{
    RBTGEB_PAYOR_ESTABLISH_PEDIMENT,
    RBTGEB_QUOTA_BUILD_PEDIMENT,
    RBTGEB_RBHOCC_CRASH_COURSE_PEDIMENT,
    RBTGEB_RBHODF_DIRECTOR_FIRST_BUILD_PEDIMENT,
    RBTGEB_RBHOFC_FIRST_CRUCIBLE_PEDIMENT,
    RBTGEB_RBHOPW_PAYOR_HANDBOOK_PEDIMENT,
    RBTGEB_RBHOSH_START_HERE_PEDIMENT, //
};

// ── Helper ───────────────────────────────────────────────────

/// Invoke a handbook tabtarget with no arguments and return Pass iff exit 0.
/// Writes stdout/stderr traces to the per-case directory for diagnostic review.
fn rbtchh_hb_render(dir: &Path, colophon: &str, label: &str) -> rbtcee_Verdict {
    let root = match std::env::current_dir() {
        Ok(r) => r,
        Err(e) => {
            return rbtcee_Verdict::Fail(format!(
                "cannot get cwd: {}",
                e, //
            ));
        }
    };

    let tt = match rbtcei_find_tabtarget_global(&root, colophon) {
        Ok(p) => p,
        Err(e) => return rbtcee_Verdict::Fail(e),
    };

    let mut cmd = match rbtcei_rooted_tabtarget_command(&tt, dir) {
        Ok(c) => c,
        Err(e) => return rbtcee_Verdict::Fail(e),
    };
    let output = match cmd.current_dir(&root).output() {
        Ok(o) => o,
        Err(e) => {
            return rbtcee_Verdict::Fail(format!(
                "{}: failed to run {}: {}",
                label,
                tt.display(),
                e, //
            ));
        }
    };

    let code = output.status.code().unwrap_or(-1);
    let _ = std::fs::write(
        dir.join(format!(
            "{}-stdout.txt",
            label, //
        )),
        &output.stdout,
    );
    let _ = std::fs::write(
        dir.join(format!(
            "{}-stderr.txt",
            label, //
        )),
        &output.stderr,
    );

    if code != 0 {
        return rbtcee_Verdict::Fail(format!(
            "{}: {} exited {} — {}",
            label,
            colophon,
            code,
            String::from_utf8_lossy(&output.stderr), //
        ));
    }
    rbtcee_Verdict::Pass
}

// ── Onboarding cases (8) ────────────────────────────────────

fn rbtchh_hb_onboard_start_here(dir: &Path) -> rbtcee_Verdict {
    rbtchh_hb_render(dir, RBTGEB_RBHOSH_START_HERE_PEDIMENT, "onboard-start-here")
}

fn rbtchh_hb_onboard_crash_course(dir: &Path) -> rbtcee_Verdict {
    rbtchh_hb_render(
        dir,
        RBTGEB_RBHOCC_CRASH_COURSE_PEDIMENT,
        "onboard-crash-course",
    )
}

fn rbtchh_hb_onboard_first_crucible(dir: &Path) -> rbtcee_Verdict {
    rbtchh_hb_render(
        dir,
        RBTGEB_RBHOFC_FIRST_CRUCIBLE_PEDIMENT,
        "onboard-first-crucible",
    )
}

fn rbtchh_hb_onboard_dir_first_build(dir: &Path) -> rbtcee_Verdict {
    rbtchh_hb_render(
        dir,
        RBTGEB_RBHODF_DIRECTOR_FIRST_BUILD_PEDIMENT,
        "onboard-dir-first-build",
    )
}

fn rbtchh_hb_onboard_payor_hb(dir: &Path) -> rbtcee_Verdict {
    rbtchh_hb_render(
        dir,
        RBTGEB_RBHOPW_PAYOR_HANDBOOK_PEDIMENT,
        concat!(
            "onboard-",
            crate::rbtgeb_breviary::rbtgeb_payor_base!(),
            "-hb", //
        ),
    )
}

// ── Payor cases (2) ─────────────────────────────────────────

fn rbtchh_hb_payor_establish(dir: &Path) -> rbtcee_Verdict {
    rbtchh_hb_render(
        dir,
        RBTGEB_PAYOR_ESTABLISH_PEDIMENT,
        concat!(
            crate::rbtgeb_breviary::rbtgeb_payor_base!(),
            "-establish", //
        ),
    )
}

fn rbtchh_hb_quota_build(dir: &Path) -> rbtcee_Verdict {
    rbtchh_hb_render(dir, RBTGEB_QUOTA_BUILD_PEDIMENT, "quota-build")
}

// ── Link address case (1) ───────────────────────────────────

/// The two kit modules the link vocabulary needs sourced ahead of it.
const ZRBTCHH_BUC_COMMAND: &str = "Tools/buk/buc0/buc_command.sh";
const ZRBTCHH_BUYM_YELP: &str = "Tools/buk/buy0/buym_yelp.sh";

/// Where the kit's own address opens, ahead of the olympiad's name.
const ZRBTCHH_PUBLIC_BLOB: &str = "https://github.com/scaleinv/recipebottle/blob/";

/// The page the kit's own address names, whose directory every page a link opens
/// stands beneath.
const ZRBTCHH_README_PAGE: &str = "README.md";

/// An override as a fork would write it: no real address, its ref unlike any the
/// kit could hold.
const ZRBTCHH_OVERRIDE: &str = "https://docs.example.invalid/fork/blob/elsewhere/README.md";

/// Build the link vocabulary once with the setting at `setting`, and read back
/// the name the constant holds, the README's address, one linked term, and the
/// page and the fragment that term's constants give it.
fn zrbtchh_address(
    root: &Path,
    dir: &Path,
    label: &str,
    setting: &str,
) -> Result<[String; 5], String> {
    let rbk = rbtcep_native_to_posix(&root.join(RBTCHF_RBK_ROOT));
    let script = format!(
        "set -euo pipefail\n\
         source '{buc}'\n\
         source '{buym}'\n\
         source '{rbk}/rbc0/rbcc_constants.sh'\n\
         source '{rbk}/rby0/rbyc_common.sh'\n\
         buym_plain\n\
         RBRR_PUBLIC_DOCS_URL='{setting}'\n\
         zrbyc_kindle\n\
         printf '%s\\n' \"${{RBCC_olympiad_name}}\" \"${{RBYC_README_URL}}\" \"${{RBYC_DEPOT}}\" \"${{RBCG_RBSGI_DEPOT_MASCARON_PAGE}}\" \"${{RBCG_RBSGI_DEPOT_MASCARON_FRAGMENT}}\"\n",
        buc = rbtcep_native_to_posix(&root.join(ZRBTCHH_BUC_COMMAND)),
        buym = rbtcep_native_to_posix(&root.join(ZRBTCHH_BUYM_YELP)),
        rbk = rbk,
        setting = setting, //
    );
    let (code, stdout, stderr) = rbtchf_run_bash(root, &script, dir, label)?;
    let lines: Vec<&str> = stdout.lines().collect();
    match (code, lines.as_slice()) {
        (0, [name, readme, depot, page, fragment]) => Ok([
            name.to_string(),
            readme.to_string(),
            depot.to_string(),
            page.to_string(),
            fragment.to_string(),
        ]),
        _ => Err(format!(
            "{}: the address read exited {} with {} line(s), not 0 with 5: {}",
            label,
            code,
            lines.len(),
            stderr.trim(), //
        )),
    }
}

/// A BLANK SETTING GIVES THE KIT'S OWN ADDRESS AND A FILLED ONE OVERRIDES IT:
/// blank, the README's address is the public repository's at the name the
/// constant holds, whatever that name is; filled, it is the setting's own. In
/// both arms a linked term opens its own page beneath that README's directory.
fn rbtchh_link_address(dir: &Path) -> rbtcee_Verdict {
    let judged = (|| {
        let root = std::env::current_dir().map_err(|e| {
            format!(
                "cannot get cwd: {}",
                e, //
            )
        })?;
        for (label, setting) in [("blank", ""), ("filled", ZRBTCHH_OVERRIDE)] {
            let [name, readme, depot, page, fragment] =
                zrbtchh_address(&root, dir, label, setting)?;
            if name.is_empty() {
                return Err(format!(
                    "{}: the constant holds no name",
                    label, //
                ));
            }
            if page.is_empty() || fragment.is_empty() {
                return Err(format!(
                    "{}: the linked term's constants hold page {:?} and fragment {:?}, neither to be empty",
                    label,
                    page,
                    fragment, //
                ));
            }
            let expected = if setting.is_empty() {
                format!(
                    "{}{}/{}",
                    ZRBTCHH_PUBLIC_BLOB,
                    name,
                    ZRBTCHH_README_PAGE, //
                )
            } else {
                setting.to_string()
            };
            if readme != expected {
                return Err(format!(
                    "{}: the README's address is {}, not {}",
                    label,
                    readme,
                    expected, //
                ));
            }
            let Some(base) = expected.strip_suffix(ZRBTCHH_README_PAGE) else {
                return Err(format!(
                    "{}: the address {} names no {}",
                    label,
                    expected,
                    ZRBTCHH_README_PAGE, //
                ));
            };
            let opened = format!(
                "{}{}#{}",
                base,
                page,
                fragment, //
            );
            if !depot.contains(&opened) {
                return Err(format!(
                    "{}: the linked term does not open {}: {}",
                    label,
                    opened,
                    depot, //
                ));
            }
        }
        Ok(())
    })();
    match judged {
        Ok(()) => rbtcee_Verdict::Pass,
        Err(e) => rbtcee_Verdict::Fail(e),
    }
}

// ── Case array ──────────────────────────────────────────────

pub static RBTCHH_CASES_HANDBOOK_RENDER: &[rbtcee_Case] = &[
    rbtcee_case!(rbtchh_hb_onboard_start_here),
    rbtcee_case!(rbtchh_hb_onboard_crash_course),
    rbtcee_case!(rbtchh_hb_onboard_first_crucible),
    rbtcee_case!(rbtchh_hb_onboard_dir_first_build),
    rbtcee_case!(rbtchh_hb_onboard_payor_hb),
    rbtcee_case!(rbtchh_hb_payor_establish),
    rbtcee_case!(rbtchh_hb_quota_build),
    rbtcee_case!(rbtchh_link_address), //
];

// ── Fixture static ───────────────────────────────────────────

pub static RBTCHH_FIXTURE_HANDBOOK_RENDER: rbtcee_Fixture = rbtcee_Fixture {
    name: RBTCEM_FIXTURE_HANDBOOK_RENDER,
    disposition: rbtcee_Disposition::Independent,
    setup: None,
    teardown: None,
    cases: RBTCHH_CASES_HANDBOOK_RENDER,
    credless: true,
    tariff: rbtcee_Tariff {
        min_secs: None,
        max_secs: None,
        invocations: Some(7),
    },
};
