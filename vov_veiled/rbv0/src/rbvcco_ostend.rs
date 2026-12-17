// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// Author: Brad Hyslop <bhyslop@scaleinvariant.org>
//
// RBVCCO — ostend: the reveal ceremony's irreversible showing (RBSHO). The
// once-per-cycle kerygma of the standing dry regulus under a granted
// cachet: the re-asserted ground, the private reading proven merged, the
// operator's own file-list eyes, the kerygma, and promotion — every assert
// machine-performed, and the two public pushes made by this module itself,
// each behind a yes-or-no prompt of its own. Never re-cuts: the dry regulus
// is bit-for-bit what ships, and a terminal re-cut would break exactly that
// identity.
//
// Machine-asserts-around-prompted-pushes (RBSHC "The command seam"): this
// module holds no cloud credential and spends nothing; its acts are remote
// reads and two pushes, each from the regulus to the elected world's base URL
// alone, naming one explicit refspec, never forced and never fanned out. The
// regulus keeps no remote and no upstream through both, so a bare push from it
// still goes nowhere.
//
// The ostend conducts in the world its one argument elects (RBSHC "The
// election"): it admits only a cachet granted in that world, in both
// directions, and in the practice world the kerygma and the promotion land on
// the private stand-in, never on the public repository.

use std::path::Path;
use std::process::ExitCode;

use crate::rbvccd_docimasy;
use crate::rbvcel_log;
use crate::rbvcep_repo;
use crate::rbvcer_run;
use crate::rbvcet_cachet;
use crate::rbvcew_world;
use crate::rbvcex_expede;
use crate::rbvgeb_breviary;

/// The throwaway bare repository the narthex's main is fetched into, beside
/// the regulus in the world's regulus directory — never the regulus, never the
/// maintainer tree — seposed before and after the read.
const RBVCCO_READING_DIRNAME: &str = "narthex_main.git";

/// Conduct the ostend in the elected world. Fatal on any deficit;
/// ExitCode::SUCCESS only when the kerygma and promotion both verified by
/// remote read.
pub fn rbvcco_ostend_conduct(world: rbvcew_world::rbvcew_World) -> ExitCode {
    rbvcel_log::rbvcel_elect(world);
    let bundle = rbvcew_world::rbvcew_bundle(world);
    rbvcel_log::rbvcel_section("Hierophant Ostend — the reveal's irreversible showing (RBSHO)");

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
        "Standing regulus: {} (tip {})",
        regulus_clone.display(),
        regulus_tip, //
    ));

    zrbvcco_require_cachet(&regulus_parent, &regulus_clone, &top, world);
    zrbvcco_reassert_ground(
        &top,
        &parent,
        &regulus_parent,
        &regulus_clone,
        &regulus_tip,
        world,
    );
    zrbvcco_file_list_review(&top, &regulus_clone);

    zrbvcco_kerygma(&top, &regulus_clone, &regulus_tip, world, bundle);
    zrbvcco_promotion(&top, &regulus_clone, &regulus_tip, bundle);
    zrbvcco_close(world, bundle);

    if world == rbvcew_world::rbvcew_World::Palaestra {
        rbvcel_log::rbvcel_success(&format!(
            "{} complete in the {} — staged and promoted on the {}, every assert machine-performed, both pushes made behind their prompts (RBSHO completion).",
            rbvgeb_breviary::RBVGEB_OSTEND_BASE_LETTRINE,
            rbvcew_world::rbvcew_word(world),
            bundle.base_noun, //
        ));
        return ExitCode::SUCCESS;
    }
    rbvcel_log::rbvcel_success("Ostend complete — disclosed and promoted, every assert machine-performed, both pushes made behind their prompts (RBSHO completion).");
    ExitCode::SUCCESS
}

// ── Step 1: require the cachet ──────────────────────────────

fn zrbvcco_require_cachet(
    regulus_parent: &Path,
    regulus_clone: &Path,
    top: &Path,
    world: rbvcew_world::rbvcew_World,
) {
    rbvcel_log::rbvcel_section("Require the cachet (RBSHO step 1)");
    rbvcet_cachet::rbvcet_require(regulus_parent, regulus_clone, top, world);
}

// ── Step 2: re-assert the ground ────────────────────────────

fn zrbvcco_reassert_ground(
    top: &Path,
    parent: &Path,
    regulus_parent: &Path,
    regulus_clone: &Path,
    regulus_tip: &str,
    world: rbvcew_world::rbvcew_World,
) {
    rbvcel_log::rbvcel_section("Re-assert the ground (RBSHO step 2)");
    let bundle = rbvcew_world::rbvcew_bundle(world);

    rbvcex_expede::rbvcex_assert_narthex_private(top, world);

    let branch = rbvcex_expede::RBVCEX_REGULUS_BRANCH;
    let branch_ref = format!(
        "refs/heads/{}",
        branch, //
    );
    let refs = rbvcep_repo::rbvcep_ls_remote(bundle.narthex_url, top);
    let preview_stands = refs
        .iter()
        .any(|(sha, name)| name == &branch_ref && sha == regulus_tip);
    if !preview_stands {
        crate::rbvcel_fatal!(
            "the narthex's {} tip does not equal the regulus tip {} — the preview does not stand; the cycle returns to essai, never forward",
            branch, regulus_tip, //
        );
    }
    rbvcel_log::rbvcel_line("preview stands: narthex tip equals the regulus tip");

    zrbvcco_reading_merged(top, regulus_parent, regulus_clone, bundle);

    rbvcex_expede::rbvcex_assert_fresh(top, parent, regulus_clone, world);
}

/// The private reading proven merged: the narthex's main, fetched into a
/// throwaway bare repository beside the regulus, holds the regulus's tree.
fn zrbvcco_reading_merged(
    top: &Path,
    regulus_parent: &Path,
    regulus_clone: &Path,
    bundle: &rbvcew_world::rbvcew_Bundle,
) {
    rbvcel_log::rbvcel_step(&format!(
        "Reading the {} main for the merged pull request",
        rbvgeb_breviary::RBVGEB_NARTHEX_POSSESSIVE, //
    ));
    let reading_dir = regulus_parent.join(RBVCCO_READING_DIRNAME);
    rbvcep_repo::rbvcep_guard_disposable(&reading_dir, RBVCCO_READING_DIRNAME, top);
    rbvcep_repo::rbvcep_sepose(&reading_dir, top);
    let main_tree = zrbvcco_narthex_main_tree(bundle.narthex_url, &reading_dir, top);
    rbvcep_repo::rbvcep_sepose(&reading_dir, top);

    let regulus_tree = rbvcep_repo::rbvcep_tree_hash(regulus_clone, top);
    if let Err(refusal) = zrbvcco_reading_verdict(
        &main_tree,
        &regulus_tree,
        &rbvccd_docimasy::rbvccd_compare_link(bundle),
    ) {
        crate::rbvcel_fatal!(
            "{}",
            refusal, //
        );
    }
    rbvcel_log::rbvcel_line(&format!(
        "reading merged: the {} main holds the {} tree {}",
        rbvgeb_breviary::RBVGEB_NARTHEX_POSSESSIVE,
        rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        regulus_tree, //
    ));
}

/// The tree the narthex's main holds, fetched into a new bare repository at
/// `reading_dir`, which must not stand; git's trimmed error where main is
/// absent or the fetch fails. The repository is the caller's to dispose of.
pub(crate) fn zrbvcco_narthex_main_tree(
    narthex_url: &str,
    reading_dir: &Path,
    cwd: &Path,
) -> Result<String, String> {
    let dir = rbvcep_repo::rbvcep_as_str(reading_dir);
    let steps: [&[&str]; 3] = [
        &["init", "--quiet", "--bare", &dir],
        &[
            "-C",
            &dir,
            "fetch",
            "--quiet",
            "--no-tags",
            narthex_url,
            rbvccd_docimasy::RBVCCD_MAIN_REF,
        ],
        &["-C", &dir, "rev-parse", "--verify", "FETCH_HEAD^{tree}"],
    ];
    let mut tree = String::new();
    for args in steps {
        let got = rbvcer_run::rbvcer_capture("git", args, cwd);
        if got.code != 0 {
            return Err(got.stderr.trim().to_string());
        }
        tree = got.stdout.trim().to_string();
    }
    Ok(tree)
}

/// The reading's verdict, pure: the narthex's main holds exactly the regulus
/// tree, or the refusal naming what it read and the compare link the pull
/// request is opened from.
pub(crate) fn zrbvcco_reading_verdict(
    main_tree: &Result<String, String>,
    regulus_tree: &str,
    compare_link: &str,
) -> Result<(), String> {
    let read = match main_tree {
        Ok(tree) if tree == regulus_tree => return Ok(()),
        Ok(tree) => format!(
            "the {} main holds tree {}, not the {} tree {}",
            rbvgeb_breviary::RBVGEB_NARTHEX_POSSESSIVE,
            tree,
            rbvgeb_breviary::RBVGEB_REGULUS_BASE,
            regulus_tree, //
        ),
        Err(e) => format!(
            "the {} main could not be read: {}",
            rbvgeb_breviary::RBVGEB_NARTHEX_POSSESSIVE,
            e, //
        ),
    };
    Err(format!(
        "{} — the private reading is not merged. Open the pull request from the compare link, read its changed files and merge it at the web console, never deleting its branch, then run {} again:\n        {}",
        read,
        rbvgeb_breviary::RBVGEB_OSTEND_BASE,
        compare_link, //
    ))
}

// ── Step 3: file-list review — the operator's own eyes ──────

fn zrbvcco_file_list_review(top: &Path, regulus_clone: &Path) {
    rbvcel_log::rbvcel_section("File-list review — the operator's own eyes (RBSHO step 3)");
    let clone = rbvcep_repo::rbvcep_as_str(regulus_clone);
    let files = rbvcer_run::rbvcer_capture("git", &["-C", &clone, "ls-files"], top);
    if files.code != 0 {
        crate::rbvcel_fatal!(
            "git ls-files failed in the regulus:\n{}",
            files.stderr.trim(), //
        );
    }
    rbvcel_log::rbvcel_raw(files.stdout.trim_end());
    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_line("The commit's message, the prepared text public main will carry:");
    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_raw(&rbvccd_docimasy::rbvccd_regulus_text(regulus_clone, top));
    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_line(
        "no machine judgment substitutes for the maintainer reading what they are about to publish",
    );
    rbvcel_log::rbvcel_confirm("reviewed the regulus's file list and message above?");
}

// ── The two public pushes ───────────────────────────────────

/// The git arguments of one push from the regulus, pure: to the one URL given,
/// naming one explicit refspec — no force, no upstream, no fan-out, no remote.
/// Ostend's two public pushes give it the elected world's base URL alone;
/// docimasy's two into the narthex give it the narthex URL alone.
pub(crate) fn zrbvcco_push_args(regulus: &str, base_url: &str, refspec: &str) -> Vec<String> {
    ["-C", regulus, "push", base_url, refspec]
        .iter()
        .map(|a| a.to_string())
        .collect()
}

/// The staging push's one refspec: the regulus branch onto its namesake.
pub(crate) fn zrbvcco_staging_refspec() -> String {
    format!(
        "{}:{}",
        rbvcex_expede::RBVCEX_REGULUS_BRANCH,
        rbvcex_expede::RBVCEX_REGULUS_BRANCH, //
    )
}

/// The promotion's one refspec: the regulus branch onto main, the one place
/// it is spelled.
pub(crate) fn zrbvcco_promotion_refspec() -> String {
    format!(
        "{}:main",
        rbvcex_expede::RBVCEX_REGULUS_BRANCH, //
    )
}

/// Run one of the two pushes with live output, returning git's exit.
pub(crate) fn zrbvcco_push(regulus_clone: &Path, base_url: &str, refspec: &str, cwd: &Path) -> i32 {
    let regulus = rbvcep_repo::rbvcep_as_str(regulus_clone);
    let args = zrbvcco_push_args(&regulus, base_url, refspec);
    let args: Vec<&str> = args.iter().map(|a| a.as_str()).collect();
    rbvcer_run::rbvcer_stream("git", &args, cwd, &[])
}

/// The main a listing carries.
fn zrbvcco_main_sha(refs: &[(String, String)]) -> Option<String> {
    refs.iter()
        .find(|(_, name)| name == rbvccd_docimasy::RBVCCD_MAIN_REF)
        .map(|(sha, _)| sha.clone())
}

// ── Step 4: the kerygma (irreversible) ───────────────────

fn zrbvcco_kerygma(
    top: &Path,
    regulus_clone: &Path,
    regulus_tip: &str,
    world: rbvcew_world::rbvcew_World,
    bundle: &rbvcew_world::rbvcew_Bundle,
) {
    rbvcel_log::rbvcel_section("The kerygma (RBSHO step 4) — IRREVERSIBLE");
    let public_url = bundle.base_url;
    let branch = rbvcex_expede::RBVCEX_REGULUS_BRANCH;
    let branch_ref = format!(
        "refs/heads/{}",
        branch, //
    );
    let refspec = zrbvcco_staging_refspec();

    let main_before = zrbvcco_main_sha(&rbvcep_repo::rbvcep_ls_remote(public_url, top));

    rbvcel_log::rbvcel_blank();
    match world {
        rbvcew_world::rbvcew_World::Agora => {
            rbvcel_log::rbvcel_warn(
                "POINT OF NO RETURN — a public object store cannot be un-disclosed.",
            );
        }
        rbvcew_world::rbvcew_World::Palaestra => {
            rbvcel_log::rbvcel_warn(&format!(
                "PRACTICE POINT OF NO RETURN — in the {} this push cannot be undone; here it lands on the {}.",
                rbvgeb_breviary::RBVGEB_AGORA_BASE,
                bundle.base_noun, //
            ));
        }
    }
    rbvcel_log::rbvcel_line(&format!(
        "{} pushes the {} to {}, the one refspec {}, main untouched.",
        rbvgeb_breviary::RBVGEB_OSTEND_BASE_LETTRINE,
        rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        public_url,
        refspec, //
    ));
    rbvcel_log::rbvcel_confirm(&format!(
        "make the staging push to the {} now?",
        bundle.base_noun, //
    ));
    let code = zrbvcco_push(regulus_clone, public_url, &refspec, top);
    if code != 0 {
        crate::rbvcel_fatal!(
            "the staging push failed (git exited {}) — read the {} before anything else, then resolve and re-run {}",
            code,
            bundle.base_noun,
            rbvgeb_breviary::RBVGEB_OSTEND_BASE, //
        );
    }

    let after = rbvcep_repo::rbvcep_ls_remote(public_url, top);
    let main_after = zrbvcco_main_sha(&after);
    if main_before != main_after {
        crate::rbvcel_fatal!(
            "the {}'s main moved during the {} push ({:?} -> {:?}) — the staging push must never touch main",
            bundle.base_noun,
            rbvgeb_breviary::RBVGEB_KERYGMA_BASE,
            main_before,
            main_after, //
        );
    }
    let staged = after
        .iter()
        .any(|(sha, name)| name == &branch_ref && sha == regulus_tip);
    if !staged {
        crate::rbvcel_fatal!(
            "the {} does not carry {} at the {} tip {} after the push — resolve and re-run {}",
            bundle.base_noun,
            branch,
            rbvgeb_breviary::RBVGEB_REGULUS_BASE,
            regulus_tip,
            rbvgeb_breviary::RBVGEB_OSTEND_BASE, //
        );
    }
    let staged_word = match world {
        rbvcew_world::rbvcew_World::Agora => "disclosed",
        rbvcew_world::rbvcew_World::Palaestra => "staged",
    };
    rbvcel_log::rbvcel_line(&format!(
        "{}: main untouched, {} stands at the {} tip",
        staged_word,
        branch,
        rbvgeb_breviary::RBVGEB_REGULUS_BASE, //
    ));
}

// ── Step 5: promotion (discoverability) ─────────────────────

fn zrbvcco_promotion(
    top: &Path,
    regulus_clone: &Path,
    regulus_tip: &str,
    bundle: &rbvcew_world::rbvcew_Bundle,
) {
    rbvcel_log::rbvcel_section("Promotion (RBSHO step 5)");
    let public_url = bundle.base_url;
    let refspec = zrbvcco_promotion_refspec();

    rbvcel_log::rbvcel_line(&format!(
        "{} pushes the {} to {}, the one refspec {}: a fast-forward of main, never forced.",
        rbvgeb_breviary::RBVGEB_OSTEND_BASE_LETTRINE,
        rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        public_url,
        refspec, //
    ));
    // Worded to hold in either order: the walk may precede promotion (the
    // standing doctrine) or follow it (this olympiad's ruled exception).
    rbvcel_log::rbvcel_confirm(&format!(
        "promote now, fast-forwarding the {}'s main to the {} tip?",
        bundle.base_noun,
        rbvgeb_breviary::RBVGEB_REGULUS_BASE, //
    ));
    let code = zrbvcco_push(regulus_clone, public_url, &refspec, top);
    if code != 0 {
        crate::rbvcel_fatal!(
            "the promotion push was refused (git exited {}) — a refused fast-forward means main moved since the cut: STOP, never --force, re-cut atop the moved base",
            code, //
        );
    }

    match zrbvcco_main_sha(&rbvcep_repo::rbvcep_ls_remote(public_url, top)) {
        Some(sha) if sha == regulus_tip => {
            rbvcel_log::rbvcel_line(&format!(
                "promoted: the {}'s main equals the {} tip — the byte claim is checked, not assumed",
                bundle.base_noun,
                rbvgeb_breviary::RBVGEB_REGULUS_BASE, //
            ));
        }
        Some(sha) => crate::rbvcel_fatal!(
            "the {}'s main is {} after the promotion, not the {} tip {} — STOP, never --force",
            bundle.base_noun,
            sha,
            rbvgeb_breviary::RBVGEB_REGULUS_BASE,
            regulus_tip, //
        ),
        None => crate::rbvcel_fatal!(
            "the {} carries no main ref after the promotion",
            bundle.base_noun, //
        ),
    }
}

// ── Close ────────────────────────────────────────────────────

fn zrbvcco_close(world: rbvcew_world::rbvcew_World, bundle: &rbvcew_world::rbvcew_Bundle) {
    rbvcel_log::rbvcel_section("Close the reveal (RBSHO close)");
    rbvcel_log::rbvcel_line(
        "Hand-off: run the harbinger command for the confirmation introit against promoted main.",
    );
    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_line("Ceremony-hygiene reminders — your own hands, once dispositioned:");
    rbvcel_log::rbvcel_line(&format!(
        "  - delete the staging branch ({}) on the {}",
        rbvcex_expede::RBVCEX_REGULUS_BRANCH,
        bundle.base_noun, //
    ));
    match world {
        rbvcew_world::rbvcew_World::Agora => {
            rbvcel_log::rbvcel_line(&format!(
                "  - delete the private {} repository {} at the foot of its settings page:",
                rbvgeb_breviary::RBVGEB_NARTHEX_BASE,
                rbvcep_repo::rbvcep_github_slug(bundle.narthex_url), //
            ));
            rbvcel_log::rbvcel_raw(&rbvcep_repo::rbvcep_github_settings_link(
                bundle.narthex_url,
            ));
        }
        rbvcew_world::rbvcew_World::Palaestra => {
            rbvcel_log::rbvcel_line(&format!(
                "  - keep the practice {}: the next round recreates it",
                rbvgeb_breviary::RBVGEB_NARTHEX_BASE, //
            ));
        }
    }
    rbvcel_log::rbvcel_line(&format!(
        "  - discard the {} directory",
        rbvgeb_breviary::RBVGEB_REGULUS_BASE, //
    ));
}
