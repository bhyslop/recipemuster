// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// Author: Brad Hyslop <bhyslop@scaleinvariant.org>
//
// RBVCCD — docimasy: the reveal ceremony's reversible proving act (RBSHD).
// Narthex gates, freshness assert, the preview conduction with the base
// beside it, credential preflight, the private reading's hand-off, and the
// once-per-cycle gauntlet stage — granting the cachet on green. Named for the Athenian civic examination of a candidate's
// qualification before taking office.
//
// Workers are sequenced as subprocesses, never re-implemented (RBSHC), mirroring
// rbvcce_essai's worker-sequencing and tabtarget-location shape. Its two
// pushes, both into the private narthex, it makes itself, each behind a
// yes-or-no prompt of its own: from the regulus to the elected bundle's
// narthex URL alone, never its base URL, naming one explicit refspec, never
// forced, and re-verified by remote read after. The regulus keeps no remote
// and no upstream through both. The three public pushes are ostend's (RBSHO).
//
// The docimasy conducts in the world its one argument elects (RBSHC "The
// election"). In the real world every step runs. In the practice world the
// credential preflight and the gauntlet stage are skipped — their cost an hour
// and two payor projects a round — and the cachet granted records the
// practice world, so it admits a showing there alone. There too, a narthex
// gate refusing a narthex that is not fresh prints the practice narthex's
// recreate steps and the read proving it empty, since the practice narthex is
// recreated before every round.

use std::io::BufRead;
use std::path::{
    Path,
    PathBuf, //
};
use std::process::ExitCode;

use crate::rbvcco_ostend;
use crate::rbvcel_log;
use crate::rbvcep_repo;
use crate::rbvcer_run;
use crate::rbvcet_cachet;
use crate::rbvcew_world;
use crate::rbvcex_expede;
use crate::rbvgeb_breviary;

/// Tabtarget colophon prefixes this command sequences, on the MAINTAINER
/// tree — credential preflight and the gauntlet ladder are host/session-level
/// and source-tree-only concerns (rbw-MZ's own gate demands an upstream and a
/// pushed HEAD, and its own completeness gate is explicitly source-only: "a
/// stripped consumer never has this tabtarget and never runs it"), never the
/// severed, remote-less regulus clone.
const RBVCCD_COL_PAYOR_CHECK: &str = "rbw-ap.";
const RBVCCD_COL_NOVATE_SEDERUNT: &str = "rbw-aN.";
const RBVCCD_COL_MARSHAL_ZERO: &str = "rbw-MZ.";
pub(crate) const RBVCCD_COL_SUITE: &str = "rbw-ts.";
const RBVCCD_SUITE_GAUNTLET: &str = "gauntlet";

/// The confirmation marshal zero is handed: docimasy's own prompt before the
/// gauntlet stage stands as the operator's one answer, so the worker's typed
/// gate is skipped through the stream's env, as essai's feign call does
/// (RBSHD "Run the gauntlet stage").
const RBVCCD_ENV_CONFIRM: &str = "BURE_CONFIRM";
const RBVCCD_CONFIRM_SKIP: &str = "skip";

/// The `tt/` subdirectory holding tabtargets, relative to a repo root.
pub(crate) const RBVCCD_TT_SUBDIR: &str = "tt";

/// Conduct the docimasy in the elected world. Fatal on any deficit;
/// ExitCode::SUCCESS only when the standing regulus is previewed on the
/// world's narthex, the gauntlet ran green (in the real world alone), and a
/// cachet of that world stands.
pub fn rbvccd_docimasy_conduct(world: rbvcew_world::rbvcew_World) -> ExitCode {
    rbvcel_log::rbvcel_elect(world);
    let bundle = rbvcew_world::rbvcew_bundle(world);
    rbvcel_log::rbvcel_section(concat!(
        crate::rbvgeb_breviary::rbvgeb_hierophant_base_lettrine!(),
        " ",
        crate::rbvgeb_breviary::rbvgeb_docimasy_base_lettrine!(),
        " — the reveal's reversible proving act (RBSHD)", //
    ));

    let top = rbvcep_repo::rbvcep_toplevel();
    let parent = rbvcep_repo::rbvcep_parent(&top);
    rbvcel_log::rbvcel_line(&format!(
        "Maintainer tree: {}",
        top.display(), //
    ));

    let regulus_parent = parent.join(bundle.regulus_dirname);
    let regulus_clone = regulus_parent.join(rbvcep_repo::RBVCEP_REGULUS_SUBDIR);
    if !regulus_clone.is_dir() {
        crate::rbvcel_fatal!(
            "no standing regulus at {} — run essai first (RBSHE)",
            regulus_clone.display(), //
        );
    }
    let regulus_tip = rbvcep_repo::rbvcep_commit_sha(&regulus_clone, &top);
    rbvcel_log::rbvcel_line(&format!(
        "Standing {}: {} (tip {})",
        crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        regulus_clone.display(),
        regulus_tip, //
    ));

    let regulus_base = rbvcep_repo::rbvcep_parent_sha(&regulus_clone, &top);

    zrbvccd_gate_narthex(&top, &regulus_tip, regulus_base.as_deref(), world);
    rbvcex_expede::rbvcex_assert_fresh(&top, &parent, &regulus_clone, world);
    zrbvccd_preview(
        &top,
        &regulus_clone,
        &regulus_tip,
        regulus_base.as_deref(),
        bundle,
    );

    match world {
        rbvcew_world::rbvcew_World::Agora => {
            zrbvccd_credential_preflight(&top);
            zrbvccd_reading(&top, &regulus_clone, &regulus_tip, world, bundle);
            zrbvccd_gauntlet_stage(&top);
        }
        rbvcew_world::rbvcew_World::Palaestra => {
            zrbvccd_reading(&top, &regulus_clone, &regulus_tip, world, bundle);
            rbvcel_log::rbvcel_blank();
            rbvcel_log::rbvcel_warn(&format!(
                "In the {} the credential preflight and the gauntlet stage are skipped; the {} written below admits a showing in the {} alone.",
                rbvcew_world::rbvcew_word(world),
                rbvgeb_breviary::RBVGEB_CACHET_BASE,
                rbvcew_world::rbvcew_word(world), //
            ));
        }
    }

    rbvcel_log::rbvcel_section(concat!(
        "Grant the ",
        crate::rbvgeb_breviary::rbvgeb_cachet_base!(),
        " (RBSHD grant step)", //
    ));
    rbvcet_cachet::rbvcet_grant(&regulus_parent, &regulus_clone, &top, world);

    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_line(
        concat!(
            "Hand-off: the reveal's irreversible act is now admissible — run ",
            crate::rbvgeb_breviary::rbvgeb_ostend_base!(),
            ".", //
        ),
    );
    if world == rbvcew_world::rbvcew_World::Palaestra {
        rbvcel_log::rbvcel_success(&format!(
            "{} complete in the {} — {} previewed, practice {} in hand (RBSHD completion).",
            rbvgeb_breviary::RBVGEB_DOCIMASY_BASE_LETTRINE,
            rbvcew_world::rbvcew_word(world),
            rbvgeb_breviary::RBVGEB_REGULUS_BASE,
            rbvgeb_breviary::RBVGEB_CACHET_BASE, //
        ));
        return ExitCode::SUCCESS;
    }
    rbvcel_log::rbvcel_success(
        concat!(
            crate::rbvgeb_breviary::rbvgeb_docimasy_base_lettrine!(),
            " complete — ",
            crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
            " previewed, gauntlet green, ",
            crate::rbvgeb_breviary::rbvgeb_cachet_base!(),
            " granted (RBSHD completion).", //
        ),
    );

    ExitCode::SUCCESS
}

// ── Step 1: gate the narthex ─────────────────────────────

fn zrbvccd_gate_narthex(
    top: &Path,
    regulus_tip: &str,
    regulus_base: Option<&str>,
    world: rbvcew_world::rbvcew_World,
) {
    rbvcel_log::rbvcel_section(concat!(
        "Gate the ",
        crate::rbvgeb_breviary::rbvgeb_narthex_base!(),
        " (RBSHD step 1)", //
    ));

    rbvcex_expede::rbvcex_assert_narthex_private(top, world);

    let narthex_url = rbvcew_world::rbvcew_bundle(world).narthex_url;
    let refs = rbvcep_repo::rbvcep_ls_remote(narthex_url, top);
    if !zrbvccd_narthex_fresh(&refs, regulus_tip, regulus_base) {
        crate::rbvcel_fatal!(
            "{}",
            zrbvccd_narthex_refusal(&refs, world), //
        );
    }
    rbvcel_log::rbvcel_line(&format!(
        "{} fresh: no refs, or only this cut's own preview, its base and its pull request",
        rbvgeb_breviary::RBVGEB_NARTHEX_BASE, //
    ));
}

/// The ref a narthex's main stands at.
pub(crate) const RBVCCD_MAIN_REF: &str = "refs/heads/main";

/// Whether `name` is a pull request's ref of the given leaf, `head` or
/// `merge`: refs/pull/<number>/<leaf>.
fn zrbvccd_pull_ref(name: &str, leaf: &str) -> bool {
    name.strip_prefix("refs/pull/")
        .and_then(|rest| rest.strip_suffix(leaf))
        .and_then(|rest| rest.strip_suffix('/'))
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// The narthex freshness predicate, pure, over every ref the narthex lists:
/// no refs at all, or each ref one this cut's own reading accounts for — the
/// regulus branch at the regulus tip; main at the tip's parent, the base; a
/// pull request's head at the tip; a pull request's merge ref anywhere; main
/// elsewhere only beside a pull request's head at the tip, a reading already
/// merged. An earlier cut's branch or pull request head, and any other ref,
/// refuse.
pub(crate) fn zrbvccd_narthex_fresh(
    refs: &[(String, String)],
    regulus_tip: &str,
    regulus_base: Option<&str>,
) -> bool {
    let branch_ref = format!(
        "refs/heads/{}",
        rbvcex_expede::RBVCEX_REGULUS_BRANCH, //
    );
    let pull_head_at_tip = refs
        .iter()
        .any(|(sha, name)| zrbvccd_pull_ref(name, "head") && sha == regulus_tip);
    refs.iter().all(|(sha, name)| {
        if name == &branch_ref || zrbvccd_pull_ref(name, "head") {
            sha == regulus_tip
        } else if name == RBVCCD_MAIN_REF {
            regulus_base == Some(sha.as_str()) || pull_head_at_tip
        } else {
            zrbvccd_pull_ref(name, "merge")
        }
    })
}

/// The not-fresh refusal, pure: the ref listing in both worlds, and in the
/// palaestra alone the procedure's narthex steps beside it — the console
/// recreate, its delete and create links each whole on a line of its own, and
/// the read proving the recreated narthex empty (RELEASE.md
/// "Opening a round"). The practice narthex is recreated before every round,
/// so this is where the reset is owed.
pub(crate) fn zrbvccd_narthex_refusal(
    refs: &[(String, String)],
    world: rbvcew_world::rbvcew_World,
) -> String {
    let listing = format!(
        "the {} is not fresh — of its {} ref(s), some are not this cut's own {}, its base or its pull request: an undispositioned prior cut the operator must dispose of:\n{}",
        crate::rbvgeb_breviary::RBVGEB_NARTHEX_BASE,
        refs.len(),
        rbvcex_expede::RBVCEX_REGULUS_BRANCH,
        refs.iter().map(|(sha, name)| format!("  {} {}", sha, name, //
        )).collect::<Vec<_>>().join("\n"), //
    );
    match world {
        rbvcew_world::rbvcew_World::Agora => listing,
        rbvcew_world::rbvcew_World::Palaestra => {
            let narthex_url = rbvcew_world::rbvcew_bundle(world).narthex_url;
            format!(
                "{}\n\nRecreate the practice {} (RELEASE.md \"Opening a round\"). At the GitHub console, by hand, delete the practice {} {} at the foot of its settings page:\n{}\nThen create it again, private and empty, with no README, ignore file or license, from this page, which fills in the owner, the name and Private; look that Private is selected before you create it:\n{}\nThen read it and confirm it is empty — this line prints nothing:\n{}\nThen run {} again.",
                listing,
                rbvgeb_breviary::RBVGEB_NARTHEX_BASE,
                rbvgeb_breviary::RBVGEB_NARTHEX_BASE,
                rbvcep_repo::rbvcep_github_slug(narthex_url),
                rbvcep_repo::rbvcep_github_settings_link(narthex_url),
                rbvcep_repo::rbvcep_github_new_link(narthex_url),
                rbvcel_log::rbvcel_command_block(&["git", "ls-remote", narthex_url]),
                rbvgeb_breviary::RBVGEB_DOCIMASY_BASE, //
            )
        }
    }
}

// ── Step 2 is rbvcex_expede::rbvcex_assert_fresh, called directly by conduct ──

// ── Step 3: preview into the narthex, the base beside it (reversible) ──

fn zrbvccd_preview(
    top: &Path,
    regulus_clone: &Path,
    regulus_tip: &str,
    regulus_base: Option<&str>,
    bundle: &rbvcew_world::rbvcew_Bundle,
) {
    rbvcel_log::rbvcel_section(concat!(
        "Preview into the ",
        crate::rbvgeb_breviary::rbvgeb_narthex_base!(),
        ", the base beside it (RBSHD step 3)", //
    ));
    let branch = rbvcex_expede::RBVCEX_REGULUS_BRANCH;
    let branch_ref = format!(
        "refs/heads/{}",
        branch, //
    );
    let narthex_url = bundle.narthex_url;

    let refs = rbvcep_repo::rbvcep_ls_remote(narthex_url, top);
    let preview_stands = refs
        .iter()
        .any(|(sha, name)| name == &branch_ref && sha == regulus_tip);
    let main_stands = refs.iter().any(|(_, name)| name == RBVCCD_MAIN_REF);
    let base_owed = if main_stands { None } else { regulus_base };
    if preview_stands && base_owed.is_none() {
        rbvcel_log::rbvcel_line(&format!(
            "{} already carries this {} preview and a main — no push is made again",
            rbvgeb_breviary::RBVGEB_NARTHEX_BASE,
            rbvgeb_breviary::RBVGEB_REGULUS_POSSESSIVE, //
        ));
        return;
    }

    if let Some(base) = base_owed {
        rbvcel_log::rbvcel_blank();
        rbvcel_log::rbvcel_line(&format!(
            "Base push — the {} parent, public main's tip, as the {} main:",
            rbvgeb_breviary::RBVGEB_REGULUS_POSSESSIVE,
            rbvgeb_breviary::RBVGEB_NARTHEX_POSSESSIVE, //
        ));
        zrbvccd_push_or_fatal(
            top,
            regulus_clone,
            bundle,
            &zrbvccd_base_refspec(base),
            RBVCCD_PUSH_BASE,
        );
    }
    if !preview_stands {
        rbvcel_log::rbvcel_blank();
        rbvcel_log::rbvcel_line(&format!(
            "Preview push — the {} as the {} {}:",
            rbvgeb_breviary::RBVGEB_REGULUS_BASE,
            rbvgeb_breviary::RBVGEB_NARTHEX_POSSESSIVE,
            branch, //
        ));
        zrbvccd_push_or_fatal(
            top,
            regulus_clone,
            bundle,
            &zrbvccd_preview_refspec(),
            RBVCCD_PUSH_PREVIEW,
        );
    }

    let refs = rbvcep_repo::rbvcep_ls_remote(narthex_url, top);
    let landed = refs
        .iter()
        .any(|(sha, name)| name == &branch_ref && sha == regulus_tip);
    if !landed {
        crate::rbvcel_fatal!(
            "the narthex's {} tip does not equal the regulus tip {} after the push — resolve and re-run docimasy",
            branch, regulus_tip, //
        );
    }
    if let Some(base) = base_owed {
        let based = refs
            .iter()
            .any(|(sha, name)| name == RBVCCD_MAIN_REF && sha == base);
        if !based {
            crate::rbvcel_fatal!(
                "the {} main does not stand at the {} parent {} after the push — resolve and re-run {}",
                rbvgeb_breviary::RBVGEB_NARTHEX_POSSESSIVE,
                rbvgeb_breviary::RBVGEB_REGULUS_POSSESSIVE,
                base,
                rbvgeb_breviary::RBVGEB_DOCIMASY_BASE, //
            );
        }
        rbvcel_log::rbvcel_line(&format!(
            "{} main stands at the {} parent: verified by remote read",
            rbvgeb_breviary::RBVGEB_NARTHEX_BASE_LETTRINE,
            rbvgeb_breviary::RBVGEB_REGULUS_POSSESSIVE, //
        ));
    }
    rbvcel_log::rbvcel_line(concat!(
        crate::rbvgeb_breviary::rbvgeb_narthex_base!(),
        " previews the ",
        crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
        ": tip verified by remote read", //
    ));
}

/// The two pushes into the narthex, as their prompts name them.
const RBVCCD_PUSH_BASE: &str = "base";
const RBVCCD_PUSH_PREVIEW: &str = "preview";

/// The base push's one refspec: the regulus's parent, public main's tip, onto
/// the narthex's main. Pure.
pub(crate) fn zrbvccd_base_refspec(base: &str) -> String {
    format!(
        "{}:{}",
        base,
        RBVCCD_MAIN_REF, //
    )
}

/// The preview push's one refspec: the regulus branch onto its namesake. Pure.
pub(crate) fn zrbvccd_preview_refspec() -> String {
    format!(
        "{}:{}",
        rbvcex_expede::RBVCEX_REGULUS_BRANCH,
        rbvcex_expede::RBVCEX_REGULUS_BRANCH, //
    )
}

/// The git arguments of one of docimasy's two pushes, pure: from the regulus,
/// to the bundle's narthex URL alone, naming one explicit refspec — no force,
/// no upstream, no fan-out, no remote. The address is read off the bundle's
/// narthex_url and nowhere else: a push reaching its base_url would be a
/// disclosure.
pub(crate) fn zrbvccd_push_args(
    regulus: &str,
    bundle: &rbvcew_world::rbvcew_Bundle,
    refspec: &str,
) -> Vec<String> {
    rbvcco_ostend::zrbvcco_push_args(regulus, bundle.narthex_url, refspec)
}

/// The question one push into the narthex is asked behind.
fn zrbvccd_push_question(what: &str) -> String {
    format!(
        "make the {} push to the {} now?",
        what,
        rbvgeb_breviary::RBVGEB_NARTHEX_BASE, //
    )
}

/// One push into the narthex behind a prompt of its own: names the address
/// and the refspec, asks whether to make the `what` push, reads the answer
/// from `answer`, and pushes only on `y` or `yes`. None where the answer is
/// anything else, no push made; otherwise git's exit.
pub(crate) fn zrbvccd_prompted_push(
    regulus_clone: &Path,
    bundle: &rbvcew_world::rbvcew_Bundle,
    refspec: &str,
    what: &str,
    cwd: &Path,
    answer: &mut dyn BufRead,
) -> Option<i32> {
    rbvcel_log::rbvcel_line(&format!(
        "{} pushes from the {} to {}, the one refspec {}.",
        rbvgeb_breviary::RBVGEB_DOCIMASY_BASE_LETTRINE,
        rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        bundle.narthex_url,
        refspec, //
    ));
    if !rbvcel_log::rbvcel_ask(&zrbvccd_push_question(what), answer) {
        return None;
    }
    let regulus = rbvcep_repo::rbvcep_as_str(regulus_clone);
    let args = zrbvccd_push_args(&regulus, bundle, refspec);
    let args: Vec<&str> = args.iter().map(|a| a.as_str()).collect();
    Some(rbvcer_run::rbvcer_stream("git", &args, cwd, &[]))
}

/// One of the conduct's two pushes, answered on the hierophant's own stdin:
/// fatal on a decline, exactly as rbvcel_confirm is, and on a push git
/// refused.
fn zrbvccd_push_or_fatal(
    top: &Path,
    regulus_clone: &Path,
    bundle: &rbvcew_world::rbvcew_Bundle,
    refspec: &str,
    what: &str,
) {
    let made = zrbvccd_prompted_push(
        regulus_clone,
        bundle,
        refspec,
        what,
        top,
        &mut std::io::stdin().lock(),
    );
    match made {
        None => crate::rbvcel_fatal!(
            "declined: {}",
            zrbvccd_push_question(what), //
        ),
        Some(0) => {}
        Some(code) => crate::rbvcel_fatal!(
            "the {} push failed (git exited {}) — read the {}, then resolve and re-run {}",
            what,
            code,
            rbvgeb_breviary::RBVGEB_NARTHEX_BASE,
            rbvgeb_breviary::RBVGEB_DOCIMASY_BASE, //
        ),
    }
}

// ── Step 5: the private reading's hand-off (both worlds) ─

/// The compare link of the narthex's pull request, its base main and its head
/// the regulus branch. Pure.
pub(crate) fn rbvccd_compare_link(bundle: &rbvcew_world::rbvcew_Bundle) -> String {
    format!(
        "{}/compare/main...{}",
        bundle.narthex_https,
        rbvcex_expede::RBVCEX_REGULUS_BRANCH, //
    )
}

/// The regulus's prepared text, read off its one commit.
pub(crate) fn rbvccd_regulus_text(regulus_clone: &Path, top: &Path) -> String {
    let clone = rbvcep_repo::rbvcep_as_str(regulus_clone);
    let got = rbvcer_run::rbvcer_capture(
        "git",
        &["-C", &clone, "show", "--no-patch", "--format=%B", "HEAD"],
        top,
    );
    if got.code != 0 {
        crate::rbvcel_fatal!(
            "cannot read the {} commit message:\n{}",
            rbvgeb_breviary::RBVGEB_REGULUS_POSSESSIVE,
            got.stderr.trim(), //
        );
    }
    got.stdout.trim_end().to_string()
}

/// Hand the operator the private reading: the compare and commit links, the
/// console steps, and the prepared text the pull request fills from. In the
/// agora it falls while the gauntlet runs; in the palaestra, before ostend.
fn zrbvccd_reading(
    top: &Path,
    regulus_clone: &Path,
    regulus_tip: &str,
    world: rbvcew_world::rbvcew_World,
    bundle: &rbvcew_world::rbvcew_Bundle,
) {
    rbvcel_log::rbvcel_section(
        "The private reading — a pull request merged by hand (RBSHD step 5)",
    );
    let branch = rbvcex_expede::RBVCEX_REGULUS_BRANCH;
    let when = match world {
        rbvcew_world::rbvcew_World::Agora => "While the gauntlet below runs".to_string(),
        rbvcew_world::rbvcew_World::Palaestra => format!(
            "Now, before {}",
            rbvgeb_breviary::RBVGEB_OSTEND_BASE, //
        ),
    };
    rbvcel_log::rbvcel_line(&format!(
        "{}, read the candidate in the private {} and merge its pull request there,",
        when,
        rbvgeb_breviary::RBVGEB_NARTHEX_BASE, //
    ));
    rbvcel_log::rbvcel_line(&format!(
        "by hand at the GitHub web console, signed in to GitHub as an account that can read {}:",
        rbvcep_repo::rbvcep_github_slug(bundle.narthex_url), //
    ));
    rbvcel_log::rbvcel_line(
        "  1. Open the compare link below and press \"Create pull request\"; its title and description fill from the commit's message, shown below.",
    );
    rbvcel_log::rbvcel_line("  2. Read the pull request's \"Files changed\".");
    rbvcel_log::rbvcel_line(
        "  3. Choose \"Squash and merge\" from the merge button's menu, and before you confirm, look that the commit's text shows the brief and its bullets and no branch name.",
    );
    rbvcel_log::rbvcel_line(&format!(
        "  4. Never press \"Delete branch\": {} needs {} standing in the {}.",
        rbvgeb_breviary::RBVGEB_OSTEND_BASE,
        branch,
        rbvgeb_breviary::RBVGEB_NARTHEX_BASE, //
    ));
    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_line("Compare link:");
    rbvcel_log::rbvcel_raw(&format!(
        "        {}",
        rbvccd_compare_link(bundle), //
    ));
    rbvcel_log::rbvcel_line("Commit link:");
    rbvcel_log::rbvcel_raw(&format!(
        "        {}/commit/{}",
        bundle.narthex_https,
        regulus_tip, //
    ));
    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_line("The commit's message, the prepared text:");
    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_raw(&rbvccd_regulus_text(regulus_clone, top));
    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_line(&format!(
        "{} refuses to open until the {} main holds this {} tree.",
        rbvgeb_breviary::RBVGEB_OSTEND_BASE_LETTRINE,
        rbvgeb_breviary::RBVGEB_NARTHEX_POSSESSIVE,
        rbvgeb_breviary::RBVGEB_REGULUS_POSSESSIVE, //
    ));
}

// ── Step 4: credential preflight (the real world alone) ───

fn zrbvccd_credential_preflight(top: &Path) {
    rbvcel_log::rbvcel_section("Credential preflight (RBSHD step 4)");
    let tt = top.join(RBVCCD_TT_SUBDIR);

    let check = zrbvccd_find_tt(&tt, RBVCCD_COL_PAYOR_CHECK, None);
    zrbvccd_require(
        rbvcer_run::rbvcer_stream(&check, &[], top, &[]),
        concat!(
            crate::rbvgeb_breviary::rbvgeb_payor_base!(),
            " credential check", //
        ),
    );

    let novate = zrbvccd_find_tt(&tt, RBVCCD_COL_NOVATE_SEDERUNT, None);
    zrbvccd_require(
        rbvcer_run::rbvcer_stream(&novate, &[], top, &[]),
        concat!(
            crate::rbvgeb_breviary::rbvgeb_sederunt_base!(),
            " ",
            crate::rbvgeb_breviary::rbvgeb_sederunt_novate_nominalization!(), //
        ),
    );

    rbvcel_log::rbvcel_line(
        concat!(
            crate::rbvgeb_breviary::rbvgeb_payor_base!(),
            " credential live, ",
            crate::rbvgeb_breviary::rbvgeb_sederunt_base!(),
            " fresh — the gauntlet's build verbs are runway-gated", //
        ),
    );
}

// ── Step 6: run the gauntlet stage (the real world alone) ─

fn zrbvccd_gauntlet_stage(top: &Path) {
    rbvcel_log::rbvcel_section("Run the gauntlet stage (RBSHD step 6)");
    rbvcel_log::rbvcel_warn("Marshal zero blanks the maintainer tree's regime and auto-commits; the ladder costs about an hour and two GCP projects.");
    rbvcel_log::rbvcel_confirm("proceed with marshal zero and the gauntlet ladder?");

    let tt = top.join(RBVCCD_TT_SUBDIR);
    let basename = top.file_name().and_then(|n| n.to_str()).unwrap_or_else(|| {
        crate::rbvcel_fatal!(
            "cannot read the maintainer tree's basename: {}",
            top.display(), //
        )
    });

    // The prompt above is the operator's one answer: marshal zero is handed it,
    // so its own typed gate does not stop the unattended hour a second time.
    let zero = zrbvccd_find_tt(&tt, RBVCCD_COL_MARSHAL_ZERO, None);
    zrbvccd_require(
        rbvcer_run::rbvcer_stream(
            &zero,
            &[basename],
            top,
            &[(RBVCCD_ENV_CONFIRM, RBVCCD_CONFIRM_SKIP)],
        ),
        "marshal zero",
    );

    let suite = zrbvccd_find_tt(&tt, RBVCCD_COL_SUITE, Some(RBVCCD_SUITE_GAUNTLET));
    zrbvccd_require(
        rbvcer_run::rbvcer_stream(&suite, &[], top, &[]),
        "gauntlet suite",
    );

    rbvcel_log::rbvcel_line("gauntlet green — the marshal-zero baseline qualified end to end");
}

// ── Small shared helpers (mirrors rbvcce_essai's shape) ─────

/// Locate the single tabtarget under `tt` whose name starts with `colophon`
/// and, if given, embeds `.{imprint}.`. Fatal on zero or multiple matches.
pub(crate) fn zrbvccd_find_tt(tt: &Path, colophon: &str, imprint: Option<&str>) -> PathBuf {
    let entries = std::fs::read_dir(tt).unwrap_or_else(|e| {
        crate::rbvcel_fatal!(
            "cannot read tabtarget dir {}: {}",
            tt.display(),
            e, //
        )
    });
    let needle = imprint.map(|i| {
        format!(
            ".{}.",
            i, //
        )
    });
    let mut hits: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.starts_with(colophon) || !name.ends_with(".sh") {
            continue;
        }
        if let Some(needle) = &needle {
            if !name.contains(needle.as_str()) {
                continue;
            }
        }
        hits.push(entry.path());
    }
    match hits.len() {
        1 => hits.remove(0),
        0 => crate::rbvcel_fatal!(
            "no tabtarget '{}*{}' under {}",
            colophon,
            imprint
                .map(|i| format!(
                    "{}.",
                    i, //
                ))
                .unwrap_or_default(),
            tt.display(), //
        ),
        n => crate::rbvcel_fatal!(
            "ambiguous: {} tabtargets match '{}*{}' under {}",
            n,
            colophon,
            imprint
                .map(|i| format!(
                    "{}.",
                    i, //
                ))
                .unwrap_or_default(),
            tt.display(), //
        ),
    }
}

/// A red worker: the fault is on the maintainer tree or its credentials.
fn zrbvccd_require(code: i32, what: &str) {
    if code != 0 {
        crate::rbvcel_fatal!(
            "{} failed (exit {}) — resolve on the maintainer tree, then run docimasy again (RBSHD)",
            what,
            code, //
        );
    }
}
