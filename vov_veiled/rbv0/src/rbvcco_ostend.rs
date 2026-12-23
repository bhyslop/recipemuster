// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// Author: Brad Hyslop <bhyslop@scaleinvariant.org>
//
// RBVCCO — ostend: the reveal ceremony's irreversible showing (RBSHO). The
// once-per-cycle kerygma of the standing dry regulus under a granted
// cachet: the re-asserted ground, the private reading proven merged, the
// operator's own file-list eyes, the kerygma, promotion, and the tag that gives
// the promoted commit its public name — every assert
// machine-performed, and the three public pushes made by this module itself,
// each behind a yes-or-no prompt of its own. Never re-cuts: the dry regulus
// is bit-for-bit what ships, and a terminal re-cut would break exactly that
// identity.
//
// Machine-asserts-around-prompted-pushes (RBSHC "The command seam"): this
// module holds no cloud credential and spends nothing; its acts are remote
// reads and three pushes, each from the regulus to the elected world's base URL
// alone, naming one explicit refspec, never forced and never fanned out. The
// regulus keeps no remote and no upstream through all three, so a bare push
// from it still goes nowhere.
//
// The ostend conducts in the world its one argument elects (RBSHC "The
// election"): it admits only a cachet granted in that world, in both
// directions, and in the practice world the kerygma and the promotion land on
// the private stand-in, never on the public repository.

use std::io::BufRead;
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
/// ExitCode::SUCCESS only when the kerygma, the promotion and the public name's
/// tag each verified by remote read.
pub fn rbvcco_ostend_conduct(world: rbvcew_world::rbvcew_World) -> ExitCode {
    rbvcel_log::rbvcel_elect(world);
    let bundle = rbvcew_world::rbvcew_bundle(world);
    rbvcel_log::rbvcel_section(concat!(
        crate::rbvgeb_breviary::rbvgeb_hierophant_base_lettrine!(),
        " ",
        crate::rbvgeb_breviary::rbvgeb_ostend_base_lettrine!(),
        " — the reveal's irreversible showing (RBSHO)", //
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
    let name = rbvcex_expede::rbvcex_standing_name(&regulus_clone, &top);

    zrbvcco_require_cachet(&regulus_parent, &regulus_clone, &top, world);
    zrbvcco_reassert_ground(
        &top,
        &parent,
        &regulus_parent,
        &regulus_clone,
        &regulus_tip,
        world,
    );
    zrbvcco_file_list_review(&top, &regulus_clone, &name);

    zrbvcco_kerygma(&top, &regulus_clone, &regulus_tip, &name, world, bundle);
    zrbvcco_promotion(&top, &regulus_clone, &regulus_tip, bundle);
    zrbvcco_naming(&top, &regulus_clone, &regulus_tip, &name, bundle);
    zrbvcco_close(world, bundle);

    if world == rbvcew_world::rbvcew_World::Palaestra {
        rbvcel_log::rbvcel_success(&format!(
            "{} complete in the {} — staged, promoted and tagged {} on the {}, every assert machine-performed, each push made behind its prompt (RBSHO completion).",
            rbvgeb_breviary::RBVGEB_OSTEND_BASE_LETTRINE,
            rbvcew_world::rbvcew_word(world),
            name,
            bundle.base_noun, //
        ));
        return ExitCode::SUCCESS;
    }
    rbvcel_log::rbvcel_success(&format!(
        "{} complete — disclosed, promoted and tagged {}, every assert machine-performed, each push made behind its prompt (RBSHO completion).",
        rbvgeb_breviary::RBVGEB_OSTEND_BASE_LETTRINE,
        name, //
    ));
    ExitCode::SUCCESS
}

// ── Step 1: require the cachet ──────────────────────────────

fn zrbvcco_require_cachet(
    regulus_parent: &Path,
    regulus_clone: &Path,
    top: &Path,
    world: rbvcew_world::rbvcew_World,
) {
    rbvcel_log::rbvcel_section(concat!(
        "Require the ",
        crate::rbvgeb_breviary::rbvgeb_cachet_base!(),
        " (RBSHO step 1)", //
    ));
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
    rbvcel_log::rbvcel_line(concat!(
        "preview stands: ",
        crate::rbvgeb_breviary::rbvgeb_narthex_base!(),
        " tip equals the ",
        crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
        " tip", //
    ));

    zrbvcco_reading_merged(top, regulus_parent, regulus_clone, bundle);

    // A run taken up again after its promotion landed, as one is whose tag was
    // declined or refused: everything the freshness guards is already shown, and
    // the re-cut could not be taken, a cut atop the promoted main carrying no
    // change.
    if zrbvcco_promoted(
        &rbvcep_repo::rbvcep_ls_remote(bundle.base_url, top),
        regulus_tip,
    ) {
        rbvcel_log::rbvcel_line(&format!(
            "the {}'s main already stands at the {} tip: the promotion has landed, and no freshness re-cut is taken",
            bundle.base_noun,
            rbvgeb_breviary::RBVGEB_REGULUS_BASE, //
        ));
        return;
    }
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

fn zrbvcco_file_list_review(top: &Path, regulus_clone: &Path, name: &str) {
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
    rbvcel_log::rbvcel_line(&format!(
        "The {} public name, in the kit's links and, after promotion, a tag that never moves: {}",
        rbvgeb_breviary::RBVGEB_OLYMPIAD_POSSESSIVE,
        name, //
    ));
    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_line(
        "no machine judgment substitutes for the maintainer reading what they are about to publish",
    );
    rbvcel_log::rbvcel_confirm(concat!(
        "reviewed the ",
        crate::rbvgeb_breviary::rbvgeb_regulus_possessive!(),
        " file list, message and public name above?", //
    ));
}

// ── The three public pushes ─────────────────────────────────

/// The git arguments of one push from the regulus, pure: to the one URL given,
/// naming one explicit refspec — no force, no upstream, no fan-out, no remote.
/// Ostend's three public pushes give it the elected world's base URL alone;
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

/// The tag push's one refspec: the public name's tag onto its namesake, spelled
/// whole on both sides so it can reach no branch.
pub(crate) fn zrbvcco_tag_refspec(name: &str) -> String {
    let tag_ref = rbvcex_expede::rbvcex_tag_ref(name);
    format!(
        "{}:{}",
        tag_ref,
        tag_ref, //
    )
}

/// Run one of the three pushes with live output, returning git's exit.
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

/// Whether a listing's main stands at the regulus tip: the promotion landed.
pub(crate) fn zrbvcco_promoted(refs: &[(String, String)], regulus_tip: &str) -> bool {
    zrbvcco_main_sha(refs).as_deref() == Some(regulus_tip)
}

// ── Step 4: the kerygma (irreversible) ───────────────────

fn zrbvcco_kerygma(
    top: &Path,
    regulus_clone: &Path,
    regulus_tip: &str,
    name: &str,
    world: rbvcew_world::rbvcew_World,
    bundle: &rbvcew_world::rbvcew_Bundle,
) {
    rbvcel_log::rbvcel_section(concat!(
        "The ",
        crate::rbvgeb_breviary::rbvgeb_kerygma_base!(),
        " (RBSHO step 4) — IRREVERSIBLE", //
    ));
    let public_url = bundle.base_url;
    let branch = rbvcex_expede::RBVCEX_REGULUS_BRANCH;
    let branch_ref = format!(
        "refs/heads/{}",
        branch, //
    );
    let refspec = zrbvcco_staging_refspec();

    // The public name is proven free before anything is shown: past this push the
    // kit that prints it is disclosed, and a name already spent could not be made.
    let before = rbvcep_repo::rbvcep_ls_remote(public_url, top);
    if let Err(refusal) =
        rbvcex_expede::rbvcex_name_free(&before, name, Some(regulus_tip), bundle.base_noun)
    {
        crate::rbvcel_fatal!(
            "{}",
            refusal, //
        );
    }
    let main_before = zrbvcco_main_sha(&before);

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

// ── Step 6: the public name's tag ───────────────────────────

/// What became of the tag: it stood at the tip already, the operator declined
/// it, or it was pushed, carrying git's exit.
#[derive(Debug, PartialEq)]
pub(crate) enum zrbvcco_Tagged {
    Stood,
    Declined,
    Pushed(i32),
}

/// The question the tag's push is asked behind.
fn zrbvcco_tag_question(name: &str, base_noun: &str) -> String {
    format!(
        "make the tag push now, giving the {}'s promoted commit the name {} for good?",
        base_noun,
        name, //
    )
}

/// Stand the public name's tag on the tip in the regulus itself, which holds no
/// remote: the object the push then carries. Lightweight, so it is the commit's
/// own name and no push set to carry annotated tags takes it along.
fn zrbvcco_tag_tip(
    regulus_clone: &Path,
    name: &str,
    regulus_tip: &str,
    cwd: &Path,
) -> Result<(), String> {
    let regulus = rbvcep_repo::rbvcep_as_str(regulus_clone);
    let peeled = format!(
        "{}^{{commit}}",
        rbvcex_expede::rbvcex_tag_ref(name), //
    );
    let standing = rbvcer_run::rbvcer_capture(
        "git",
        &["-C", &regulus, "rev-parse", "--verify", "--quiet", &peeled],
        cwd,
    );
    if standing.code == 0 {
        let at = standing.stdout.trim();
        if at == regulus_tip {
            return Ok(());
        }
        return Err(format!(
            "the {} itself already holds the tag {} at {}, not at its tip {}",
            rbvgeb_breviary::RBVGEB_REGULUS_BASE,
            name,
            at,
            regulus_tip, //
        ));
    }
    let made = rbvcer_run::rbvcer_capture(
        "git",
        &["-C", &regulus, "tag", "--no-sign", name, regulus_tip],
        cwd,
    );
    if made.code != 0 {
        return Err(format!(
            "cannot tag the {} tip {} (git exited {}): {}",
            rbvgeb_breviary::RBVGEB_REGULUS_BASE,
            name,
            made.code,
            made.stderr.trim(), //
        ));
    }
    Ok(())
}

/// Give the promoted commit its public name behind a prompt of its own. A tag
/// already at the tip on the base is said and asked nothing; a name held
/// anywhere else refuses. Otherwise the tip is tagged in the regulus, the
/// address and the one refspec are named, the answer is read from `answer`, and
/// the push is made only on `y` or `yes`.
pub(crate) fn zrbvcco_prompted_tag(
    regulus_clone: &Path,
    base_url: &str,
    base_noun: &str,
    name: &str,
    regulus_tip: &str,
    cwd: &Path,
    answer: &mut dyn BufRead,
) -> Result<zrbvcco_Tagged, String> {
    let refs = rbvcep_repo::rbvcep_ls_remote_capture(base_url, cwd)?;
    rbvcex_expede::rbvcex_name_free(&refs, name, Some(regulus_tip), base_noun)?;
    if rbvcex_expede::rbvcex_tag_commit(&refs, name).is_some() {
        rbvcel_log::rbvcel_line(&format!(
            "the {} already holds the tag {} at the {} tip: no push is made again",
            base_noun,
            name,
            rbvgeb_breviary::RBVGEB_REGULUS_BASE, //
        ));
        return Ok(zrbvcco_Tagged::Stood);
    }
    zrbvcco_tag_tip(regulus_clone, name, regulus_tip, cwd)?;
    let refspec = zrbvcco_tag_refspec(name);
    rbvcel_log::rbvcel_line(&format!(
        "{} pushes the {} public name from the {} to {}, the one refspec {}: a tag, which never moves once it is made.",
        rbvgeb_breviary::RBVGEB_OSTEND_BASE_LETTRINE,
        rbvgeb_breviary::RBVGEB_OLYMPIAD_POSSESSIVE,
        rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        base_url,
        refspec, //
    ));
    if !rbvcel_log::rbvcel_ask(&zrbvcco_tag_question(name, base_noun), answer) {
        return Ok(zrbvcco_Tagged::Declined);
    }
    Ok(zrbvcco_Tagged::Pushed(zrbvcco_push(
        regulus_clone,
        base_url,
        &refspec,
        cwd,
    )))
}

/// The naming, answered on the hierophant's own stdin: fatal on a refusal, a
/// decline and a push git refused, each saying the promotion stands and the run
/// is taken up again, and proven by remote read.
fn zrbvcco_naming(
    top: &Path,
    regulus_clone: &Path,
    regulus_tip: &str,
    name: &str,
    bundle: &rbvcew_world::rbvcew_Bundle,
) {
    rbvcel_log::rbvcel_section("The public name's tag (RBSHO step 6)");
    let again = format!(
        "the promotion has landed and stands; run {} again to give it its name",
        rbvgeb_breviary::RBVGEB_OSTEND_BASE, //
    );
    let tagged = zrbvcco_prompted_tag(
        regulus_clone,
        bundle.base_url,
        bundle.base_noun,
        name,
        regulus_tip,
        top,
        &mut std::io::stdin().lock(),
    );
    match tagged {
        Err(refusal) => crate::rbvcel_fatal!(
            "the tag was not pushed: {}",
            refusal, //
        ),
        Ok(zrbvcco_Tagged::Declined) => crate::rbvcel_fatal!(
            "declined: {} {}",
            zrbvcco_tag_question(name, bundle.base_noun),
            again, //
        ),
        Ok(zrbvcco_Tagged::Pushed(code)) if code != 0 => crate::rbvcel_fatal!(
            "the tag push failed (git exited {}); {}",
            code,
            again, //
        ),
        Ok(_) => {}
    }
    let refs = rbvcep_repo::rbvcep_ls_remote(bundle.base_url, top);
    match rbvcex_expede::rbvcex_tag_commit(&refs, name) {
        Some(sha) if sha == regulus_tip => {
            rbvcel_log::rbvcel_line(&format!(
                "named: the {}'s tag {} comes to the {} tip, verified by remote read",
                bundle.base_noun,
                name,
                rbvgeb_breviary::RBVGEB_REGULUS_BASE, //
            ));
        }
        other => crate::rbvcel_fatal!(
            "the {}'s tag {} comes to {} and not the {} tip {}; never move it, read the {} before anything else",
            bundle.base_noun,
            name,
            other.as_deref().unwrap_or("nothing"),
            rbvgeb_breviary::RBVGEB_REGULUS_BASE,
            regulus_tip,
            bundle.base_noun, //
        ),
    }
}

// ── Close ────────────────────────────────────────────────────

fn zrbvcco_close(world: rbvcew_world::rbvcew_World, bundle: &rbvcew_world::rbvcew_Bundle) {
    rbvcel_log::rbvcel_section("Close the reveal (RBSHO close)");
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
