// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// Author: Brad Hyslop <bhyslop@scaleinvariant.org>
//
// RBVCCE — essai: the reversible repair cohobation (RBSHE). The whole cycle end to end
// — gate, assay, cut, prove — run as many times as it takes, with ZERO remote
// acts. Its product is a proven, pristine regulus that is bit-for-bit what a
// subsequent ostend would push.
//
// Workers are sequenced as subprocesses, never re-implemented (RBSHC) — with
// the cut as the one ruled exception: rbvcex_expede runs in-process (RBSHC
// "The cut, and the single matcher"). The four steps below are RBSHE's four
// `//axhos_step` blocks in order; the regulus battery is RELEASE.md step 5,
// which essai automates. A finding at any red means RE-CUT, never patch
// forward — the accumulated-state bug class the ceremony exists to catch.
//
// The cohobation conducts in the world its first argument elects (RBSHC "The
// election"): the base it gates and cuts atop and the regulus directory are
// the elected bundle's. In the palaestra alone, step 1
// also reads the stand-in and real public main, and refuses to cut atop a
// stand-in that no longer carries public main's two branches at its commit.
//
// Its second argument is the absolute path of the prepared text, the
// regulus's commit message (RBSHE step 1): checked against its shape before
// the gate and before any prior regulus is seposed, and committed by the cut
// exactly as checked, so a pull request of the one commit fills its title and
// description from it and the same words reach public main at promotion.
//
// Its third argument is the olympiad's public name, three numbers joined by
// dots: its shape is judged with the arguments, ahead of everything, the gate
// refuses a name the base already holds as a tag or a branch, and the cut
// writes it into the kit, whose links then name the tag ostend makes.

use std::path::{
    Path,
    PathBuf, //
};
use std::process::ExitCode;

use brp::brprs_scrivener::brprs_program_copy;

use crate::rbvccd_docimasy::{
    zrbvccd_find_tt,
    RBVCCD_COL_SUITE,
    RBVCCD_TT_SUBDIR, //
};
use crate::rbvcec_collation;
use crate::rbvcel_log;
use crate::rbvcep_repo;
use crate::rbvcer_run;
use crate::rbvceu_loupe;
use crate::rbvcew_world;
use crate::rbvcex_expede;
use crate::rbvgeb_breviary;

// ── Worker location: colophons and imprints ─────────────────

/// Tabtarget colophon prefixes, matched against the leading segment of a
/// tabtarget filename. The frontispiece varies; the colophon does not.
const RBVCCE_COL_FIXTURE: &str = "rbw-tf.";
const RBVCCE_COL_QUALIFY_FAST: &str = "rbw-tq.";
const RBVCCE_COL_BUILD: &str = "rbw-tb.";

/// Suite and fixture imprints.
const RBVCCE_SUITE_REVEILLE: &str = "reveille";
const RBVCCE_FIX_CUPEL: &str = "cupel";
const RBVCCE_FIX_PYX: &str = "pyx";
const RBVCCE_FIX_DAMNATIO: &str = "damnatio";

/// The bash child that sources the regulus clone's own constants module
/// (rbvcex_expede::RBVCEX_CONSTANTS_MODULE) and prints the probe branch's name:
/// the one declaration of it, and the copy the feign door reads. The essai
/// declares no second name.
const RBVCCE_PROBE_READ: &str = r#"source "$1" && printf '%s\n' "${RBCC_probe_branch}""#;

/// The marshal feign tabtarget the regulus must be handed: its verb ships
/// (rblm_cli.sh), but its tabtarget is withheld from delivery, so the regulus
/// carries the verb and no launcher for it. A copy of any regulus tabtarget
/// under this name dispatches to feign (the trampolines are byte-generic).
const RBVCCE_FEIGN_TT: &str = "rbw-MF.MarshalFeigns.sh";

/// The regulus's identity-free station (RELEASE.md step 5, the expede step) — the
/// consumer's first onboarding act reproduced, never a leak.
const RBVCCE_STATION_USER: &str = crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE;
const RBVCCE_STATION_TINCTURE: &str = "cnd";

/// The real repository's trunk branch, which the practice stand-in carries
/// beside the regulus branch, both at public main's commit (RBSHE step 1).
const RBVCCE_MAIN_BRANCH: &str = "main";

/// Elect the world, the prepared text and the olympiad's public name from the
/// arguments that follow essai: the world, judged by the election's own parser,
/// then the absolute path of the prepared text, then the name in its shape, and
/// nothing after it. Pure — the self-proofs reach it.
pub fn rbvcce_elect(
    command: &str,
    args: &[String],
) -> Result<(rbvcew_world::rbvcew_World, PathBuf, String), String> {
    let world = rbvcew_world::rbvcew_elect(command, &args[..args.len().min(1)])?;
    let conductor = rbvgeb_breviary::RBVGEB_HIEROPHANT_BASE;
    match &args[1..] {
        [] => Err(format!(
            "{} {}: no prepared text named — give the absolute path of the {} commit message after the world",
            conductor,
            command,
            rbvgeb_breviary::RBVGEB_REGULUS_POSSESSIVE, //
        )),
        [text, ..] if !Path::new(text).is_absolute() => Err(format!(
            "{} {}: the prepared text's path is not absolute: {}",
            conductor,
            command,
            text, //
        )),
        [_] => Err(format!(
            "{} {}: no public name given; name the {} after the prepared text, three numbers joined by dots, as 1.2.3",
            conductor,
            command,
            rbvgeb_breviary::RBVGEB_OLYMPIAD_BASE, //
        )),
        [text, name] => rbvcex_expede::rbvcex_name_shape(name)
            .map(|_| (world, PathBuf::from(text), name.to_string()))
            .map_err(|fault| {
                format!(
                    "{} {}: {}",
                    conductor,
                    command,
                    fault, //
                )
            }),
        [_, _, extra, ..] => Err(format!(
            "{} {}: unexpected extra argument '{}' after the public name",
            conductor,
            command,
            extra, //
        )),
    }
}

/// Conduct one essai cohobation in the elected world, the regulus carrying the
/// prepared text at `text_path` and its kit the olympiad's public `name`. Fatal (exit 1) on any deficit or red;
/// ExitCode::SUCCESS only when a proven regulus stands.
pub fn rbvcce_essai_conduct(
    world: rbvcew_world::rbvcew_World,
    text_path: &Path,
    name: &str,
) -> ExitCode {
    rbvcel_log::rbvcel_elect(world);
    let bundle = rbvcew_world::rbvcew_bundle(world);
    rbvcel_log::rbvcel_section(concat!(
        crate::rbvgeb_breviary::rbvgeb_hierophant_base_lettrine!(),
        " ",
        crate::rbvgeb_breviary::rbvgeb_essai_base_lettrine!(),
        " — the reversible repair cohobation (RBSHE)", //
    ));
    rbvcel_log::rbvcel_line("Gate, cut, prove — zero remote acts. A finding means re-cut.");
    rbvcel_log::rbvcel_line(&format!(
        "The {} public name: {}",
        rbvgeb_breviary::RBVGEB_OLYMPIAD_POSSESSIVE,
        name, //
    ));

    let text = zrbvcce_prepared_text(text_path);

    let top = rbvcep_repo::rbvcep_toplevel();
    let parent = rbvcep_repo::rbvcep_parent(&top);
    rbvcel_log::rbvcel_line(&format!(
        "Maintainer tree: {}",
        top.display(), //
    ));

    zrbvcce_gate(&top, world, bundle, name);
    zrbvcce_precut_assays(&top);
    let regulus_clone = zrbvcce_cut(&top, &parent, world, name, &text);
    zrbvcce_prove(&parent, &regulus_clone, &top, bundle);

    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_line(&format!(
        "Proven {}: {}",
        crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        regulus_clone.display(), //
    ));
    rbvcel_log::rbvcel_success(concat!(
        crate::rbvgeb_breviary::rbvgeb_essai_base_lettrine!(),
        " cohobation complete — a proven ",
        crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
        " stands.", //
    ));
    rbvcel_log::rbvcel_line(concat!(
        "Dispose and re-cut, or hand the standing ",
        crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
        " to ",
        crate::rbvgeb_breviary::rbvgeb_docimasy_base!(),
        " — the reveal's proving act (RBSHE completion).", //
    ));

    ExitCode::SUCCESS
}

// ── Step 1, first: the prepared text ───────────────────────

/// Read and check the prepared text before anything else is touched. Fatal on
/// an unreadable file or any line at fault, every fault named; the checked
/// text is shown and returned as the cut will commit it.
fn zrbvcce_prepared_text(text_path: &Path) -> String {
    rbvcel_log::rbvcel_section("Check the prepared text (RBSHE step 1)");
    let raw = std::fs::read_to_string(text_path).unwrap_or_else(|e| {
        crate::rbvcel_fatal!(
            "cannot read the prepared text {}: {}",
            text_path.display(),
            e, //
        )
    });
    let text = rbvcex_expede::rbvcex_text_verdict(&raw).unwrap_or_else(|faults| {
        for fault in &faults {
            rbvcel_log::rbvcel_line(&format!(
                "prepared text: {}",
                fault, //
            ));
        }
        crate::rbvcel_fatal!(
            "the prepared text {} is out of shape ({} fault(s)) — a brief of at most {} characters, a blank line, then three to five bullets opening \"- \"; repair it, then run {} again",
            text_path.display(),
            faults.len(),
            rbvcex_expede::RBVCEX_TEXT_WIDTH,
            rbvgeb_breviary::RBVGEB_ESSAI_BASE, //
        )
    });
    rbvcel_log::rbvcel_line(&format!(
        "prepared text in shape: {}",
        text_path.display(), //
    ));
    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_raw(&text);
    rbvcel_log::rbvcel_blank();
    text
}

// ── Step 1: gate the maintainer tree and the base ───────────

fn zrbvcce_gate(
    top: &Path,
    world: rbvcew_world::rbvcew_World,
    bundle: &rbvcew_world::rbvcew_Bundle,
    name: &str,
) {
    rbvcel_log::rbvcel_section("Gate the maintainer tree and the base (RBSHE step 1)");

    // Clean, fully-pushed working tree. The regulus is cut from COMMITTED
    // bytes, so an uncommitted edit would silently be absent; an unpushed commit
    // means the base the operator later reveals from is behind the tree cut.
    let status = rbvcer_run::rbvcer_capture("git", &["status", "--porcelain"], top);
    zrbvcce_require_source(status.code, "git status");
    if !status.stdout.trim().is_empty() {
        crate::rbvcel_fatal!(
            "working tree not clean — commit before essai; the regulus is cut from committed bytes:\n{}",
            status.stdout.trim(), //
        );
    }

    let upstream = rbvcer_run::rbvcer_capture(
        "git",
        &["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"],
        top,
    );
    if upstream.code != 0 {
        crate::rbvcel_fatal!(
            "current branch has no upstream — set tracking and push before essai:\n{}",
            upstream.stderr.trim(), //
        );
    }
    let unpushed = rbvcer_run::rbvcer_capture("git", &["rev-list", "--count", "@{u}..HEAD"], top);
    zrbvcce_require_source(unpushed.code, "git rev-list");
    if unpushed.stdout.trim() != "0" {
        crate::rbvcel_fatal!(
            "HEAD has {} unpushed commit(s) — push before essai (a session that opened an officium starts one ahead; push it)",
            unpushed.stdout.trim(), //
        );
    }
    rbvcel_log::rbvcel_line("working tree clean and fully pushed");

    // The base — read-only by construction. The gate and the cut read the one
    // elected bundle (rbvcew_world), so this preflight can never drift from
    // the cut-time refusal.
    let base_remote = bundle.base_remote;
    let push_sentinel = bundle.base_push_disabled;

    let fetch = rbvcer_run::rbvcer_capture("git", &["remote", "get-url", base_remote], top);
    if fetch.code != 0 {
        crate::rbvcel_fatal!(
            "base remote {} is not configured — the {} is built by addition atop the {}, so a remote pointing at it is required:\n{}",
            base_remote,
            rbvgeb_breviary::RBVGEB_REGULUS_BASE,
            bundle.base_noun,
            fetch.stderr.trim(), //
        );
    }
    let push =
        rbvcer_run::rbvcer_capture("git", &["remote", "get-url", "--push", base_remote], top);
    if push.code != 0 {
        crate::rbvcel_fatal!(
            "cannot read {} push url:\n{}",
            base_remote,
            push.stderr.trim(), //
        );
    }
    if push.stdout.trim() != push_sentinel {
        crate::rbvcel_fatal!(
            "{} has a push-capable url ({}) — the base must be READ-ONLY. Neuter it:\n{}",
            base_remote,
            push.stdout.trim(),
            rbvcel_log::rbvcel_command_block(&[
                "git",
                "remote",
                "set-url",
                "--push",
                base_remote,
                push_sentinel,
            ]), //
        );
    }
    rbvcel_log::rbvcel_line(&format!(
        "base {} configured, push side neutered",
        base_remote, //
    ));

    if world == rbvcew_world::rbvcew_World::Palaestra {
        zrbvcce_gate_standin(top, bundle);
    }

    // After the stand-in's own gate, whose refusal of a tagged stand-in carries
    // the steps that recreate it.
    let refs = rbvcep_repo::rbvcep_ls_remote(bundle.base_url, top);
    if let Err(refusal) = rbvcex_expede::rbvcex_name_free(&refs, name, None, bundle.base_noun) {
        crate::rbvcel_fatal!(
            "{}",
            refusal, //
        );
    }
    rbvcel_log::rbvcel_line(&format!(
        "the {} holds no tag and no branch named {}",
        bundle.base_noun,
        name, //
    ));
}

/// The practice stand-in's fitness to cut atop (RBSHE step 1, the palaestra
/// arm): the stand-in carries exactly real public main's `main` and the regulus
/// branch, both at public main's commit, or the cohobation refuses and prints the
/// procedure's recreate and seed steps. Here and never in the cut: the cut is
/// also the freshness matcher docimasy and ostend re-run, after a practice
/// round has already deleted the stand-in's regulus branch.
fn zrbvcce_gate_standin(top: &Path, bundle: &rbvcew_world::rbvcew_Bundle) {
    let seed_url = rbvcew_world::rbvcew_palaestra_seed_source();
    rbvcel_log::rbvcel_step(&format!(
        "Reading the stand-in {} and real public main {}",
        bundle.base_url,
        seed_url, //
    ));
    let (standin, seed) = zrbvcce_standin_reads(bundle.base_url, seed_url, top);
    match zrbvcce_standin_verdict(&standin, &seed, bundle.base_url, seed_url) {
        Ok(commit) => {
            rbvcel_log::rbvcel_line(&format!(
                "stand-in carries {} and {} at real public main's commit {}",
                RBVCCE_MAIN_BRANCH,
                rbvcex_expede::RBVCEX_REGULUS_BRANCH,
                commit, //
            ));
        }
        Err(refusal) => {
            rbvcel_log::rbvcel_blank();
            rbvcel_log::rbvcel_raw(&refusal);
            rbvcel_log::rbvcel_blank();
            crate::rbvcel_fatal!(
                "the stand-in is not fit to cut atop — act on the lines above, then run {} again (RBSHE step 1)",
                rbvgeb_breviary::RBVGEB_ESSAI_BASE, //
            );
        }
    }
}

/// The two reads the stand-in gate judges, each with an unreachable remote
/// captured rather than fatal: the stand-in's refs, then the seed source's.
pub(crate) fn zrbvcce_standin_reads(
    standin_url: &str,
    seed_url: &str,
    cwd: &Path,
) -> (
    Result<Vec<(String, String)>, String>,
    Result<Vec<(String, String)>, String>,
) {
    (
        rbvcep_repo::rbvcep_ls_remote_capture(standin_url, cwd),
        rbvcep_repo::rbvcep_ls_remote_capture(seed_url, cwd),
    )
}

/// The stand-in verdict, pure: real public main's commit where the stand-in
/// carries exactly `refs/heads/main` and the regulus branch, both at that
/// commit; otherwise the whole refusal text. A tag, a third branch, a missing
/// branch, a branch at another commit, an empty or unreachable stand-in each
/// refuse with the recreate and seed steps; real public main unreadable or
/// absent refuses naming the read, since no reset can be judged without it.
/// The URLs name the repositories in the text, apart from where the reads were
/// taken.
pub(crate) fn zrbvcce_standin_verdict(
    standin: &Result<Vec<(String, String)>, String>,
    seed: &Result<Vec<(String, String)>, String>,
    standin_url: &str,
    seed_url: &str,
) -> Result<String, String> {
    let main_ref = format!(
        "refs/heads/{}",
        RBVCCE_MAIN_BRANCH, //
    );
    let regulus_ref = format!(
        "refs/heads/{}",
        rbvcex_expede::RBVCEX_REGULUS_BRANCH, //
    );
    let seed_refs = seed.as_ref().map_err(|e| {
        format!(
            "cannot read real public main at {} — the stand-in cannot be judged without it. This read must answer from where {} runs:\n{}\n{}",
            seed_url,
            rbvgeb_breviary::RBVGEB_ESSAI_BASE,
            rbvcel_log::rbvcel_command_block(&["git", "ls-remote", "--heads", seed_url, RBVCCE_MAIN_BRANCH]),
            e, //
        )
    })?;
    let commit = seed_refs
        .iter()
        .find(|(_, name)| name == &main_ref)
        .map(|(sha, _)| sha.clone())
        .ok_or_else(|| {
            format!(
                "real public main is absent: {} carries no {}",
                seed_url,
                main_ref, //
            )
        })?;
    let steps = zrbvcce_standin_steps(standin_url, seed_url);
    let refs = standin.as_ref().map_err(|e| {
        format!(
            "cannot read the stand-in at {}:\n{}\n\n{}",
            standin_url,
            e,
            steps, //
        )
    })?;
    let carries = |name: &str| refs.iter().any(|(sha, n)| n == name && sha == &commit);
    if refs.len() == 2 && carries(&main_ref) && carries(&regulus_ref) {
        return Ok(commit);
    }
    let listing = if refs.is_empty() {
        "  (no refs)".to_string()
    } else {
        refs.iter()
            .map(|(sha, name)| {
                format!(
                    "  {} {}",
                    sha,
                    name, //
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    Err(format!(
        "the stand-in {} does not carry exactly {} and {} at real public main's commit {}; it carries:\n{}\n\n{}",
        standin_url,
        RBVCCE_MAIN_BRANCH,
        rbvcex_expede::RBVCEX_REGULUS_BRANCH,
        commit,
        listing,
        steps, //
    ))
}

/// The stand-in's recreate and seed steps, exactly as the procedure's "Opening
/// a round" renders them: the console sentences, each followed by its link
/// whole on a line of its own (the settings page that deletes, then the form
/// that creates), the five seed lines in order, and the closing re-read, each
/// command line split as every printed command is (rbvcel_command_block). No
/// line moves the terminal: the clone is deleted at the end, and a terminal
/// left standing in it can run no later git command. Pure.
pub(crate) fn zrbvcce_standin_steps(standin_url: &str, seed_url: &str) -> String {
    let main = RBVCCE_MAIN_BRANCH;
    let branch = rbvcex_expede::RBVCEX_REGULUS_BRANCH;
    let fresh = rbvcex_expede::RBVCEX_FRESH_CLONE_VAR;
    let assign = format!(
        "{}={}",
        fresh,
        rbvcex_expede::RBVCEX_FRESH_CLONE_PLACE, //
    );
    let quoted = format!(
        "\"${{{}}}\"",
        fresh, //
    );
    let main_refspec = format!(
        "{}:{}",
        main,
        main, //
    );
    let branch_refspec = format!(
        "{}:{}",
        main,
        branch, //
    );
    let block = rbvcel_log::rbvcel_command_block;
    [
        format!(
            "Recreate the stand-in (RELEASE.md \"Opening a round\"). At the GitHub console, by hand, delete the stand-in {} at the foot of its settings page:",
            rbvcep_repo::rbvcep_github_slug(standin_url), //
        ),
        rbvcep_repo::rbvcep_github_settings_link(standin_url),
        "Then create it again, private and empty, with no README, ignore file or license, from this page, which fills in the owner, the name and Private; look that Private is selected before you create it:".to_string(),
        rbvcep_repo::rbvcep_github_new_link(standin_url),
        format!(
            "Then seed it from a fresh clone of real public main by two single-refspec pushes, {} first and then {} at the same commit. Type each line in order, editing only the first to give an absolute path for a new directory, and copy every other line as shown:",
            main,
            branch, //
        ),
        block(&["export", &assign]),
        block(&["git", "clone", seed_url, &quoted]),
        block(&["git", "-C", &quoted, "remote", "remove", "origin"]),
        block(&["git", "-C", &quoted, "push", standin_url, &main_refspec]),
        block(&["git", "-C", &quoted, "push", standin_url, &branch_refspec]),
        "Then read the stand-in again and confirm both branches stand at real public main's commit:".to_string(),
        block(&["git", "ls-remote", standin_url]),
        format!(
            "Discard the fresh clone afterwards with `rm -rf \"${{{}}}\"`; it is never a working directory of the ceremony.",
            fresh, //
        ),
    ]
    .join("\n")
}

// ── Step 2: pre-cut assays, on the maintainer tree ──────────

fn zrbvcce_precut_assays(top: &Path) {
    rbvcel_log::rbvcel_section("Pre-cut assays on the maintainer tree (RBSHE step 2)");
    let tt = top.join(RBVCCD_TT_SUBDIR);

    // main must be green before it is worth cutting.
    let reveille = zrbvccd_find_tt(&tt, RBVCCD_COL_SUITE, Some(RBVCCE_SUITE_REVEILLE));
    zrbvcce_require_source(
        rbvcer_run::rbvcer_stream(&reveille, &[], top, &[]),
        "reveille suite",
    );

    // The veiled-tree assay, in-process (RBSHC "Worker, never authority": the
    // veil assay is one of the hierophant's own absorbed modules, beside the
    // cut). It reads the veiled trees to harvest its census, meaningful
    // only here; in the regulus it is red by construction. The perambulation's
    // totality gate is likewise not a fixture: it is the cut's own first refusal,
    // in-process (step 3).
    let leaks = rbvceu_loupe::rbvceu_assay(top);
    if !leaks.is_empty() {
        for leak in &leaks {
            rbvcel_log::rbvcel_line(&format!(
                "veil leak: {}",
                leak, //
            ));
        }
        crate::rbvcel_fatal!(
            "the veiled-tree assay found {} leak(s) — repair on the maintainer tree, then run essai again (RBSHE)",
            leaks.len(), //
        );
    }
    rbvcel_log::rbvcel_line("maintainer tree green; the veiled-tree assay passes");

    // The one-home corpus check, in-process beside the veil assay (RBSHC "Worker,
    // never authority": one of the hierophant's own absorbed modules). It reads
    // the corpus road the kraal's register names, so it is meaningful only on a
    // maintainer tree standing in a kraal. No register claiming the tree is an
    // absence to log and pass, the locator's self-proof carrying the trust that
    // the absence is honest; a register that cannot be followed is fatal, and so
    // is any finding.
    match rbvcec_collation::rbvcec_assay(top) {
        rbvcec_collation::rbvcec_Reading::Absent(reason) => {
            rbvcel_log::rbvcel_warn(&format!(
                "the one-home corpus check stands down: {}",
                reason, //
            ));
        }
        rbvcec_collation::rbvcec_Reading::Unfollowable(reason) => {
            crate::rbvcel_fatal!(
                "the one-home corpus check cannot follow the register that claims this tree: {} — repair the register or its corpus road, then run {} again (RBSHE)",
                reason,
                rbvgeb_breviary::RBVGEB_ESSAI_BASE, //
            );
        }
        rbvcec_collation::rbvcec_Reading::Ran { findings, tally } => {
            if !findings.is_empty() {
                for finding in &findings {
                    rbvcel_log::rbvcel_line(&format!(
                        "one-home: {}",
                        finding, //
                    ));
                }
                crate::rbvcel_fatal!(
                    "the one-home corpus check found {} violation(s) — repair in the corpus or on the maintainer tree, then run {} again (RBSHE)",
                    findings.len(),
                    rbvgeb_breviary::RBVGEB_ESSAI_BASE, //
                );
            }
            rbvcel_log::rbvcel_line(&tally);
            rbvcel_log::rbvcel_line("the one-home corpus check passes");
        }
    }
}

// ── Step 3: cut the regulus — the absorbed cut, in-process ─

/// Returns the regulus clone path ({parent}/{the world's regulus dirname}/regulus),
/// its kit carrying the public name and its one commit the prepared text.
fn zrbvcce_cut(
    top: &Path,
    parent: &Path,
    world: rbvcew_world::rbvcew_World,
    name: &str,
    text: &str,
) -> PathBuf {
    rbvcel_log::rbvcel_section(concat!(
        "Cut the ",
        crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
        " (RBSHE step 3)", //
    ));

    let regulus_dirname = rbvcew_world::rbvcew_bundle(world).regulus_dirname;
    let regulus_parent = parent.join(regulus_dirname);
    rbvcep_repo::rbvcep_guard_disposable(&regulus_parent, regulus_dirname, top);
    rbvcel_log::rbvcel_step(&format!(
        "Disposing any prior {}: {}",
        crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        regulus_parent.display(), //
    ));
    if !rbvcep_repo::rbvcep_sepose(&regulus_parent, top) {
        rbvcel_log::rbvcel_line(concat!(
            "no prior ",
            crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
            " to ",
            crate::rbvgeb_breviary::rbvgeb_sepose_base!(), //
        ));
    }

    // The absorbed cut (RBSHC "The cut, and the single matcher"): builds by
    // addition into a clone of the public base, refusing on its own gates —
    // clean tree, a standing parcel engine, total perambulation, base identity +
    // neuter, one public-name line, a change against the base, two builds of one
    // tree, single-commit, delta sweep, zero remotes. The parcel engine and the
    // regulus's sterilize build as subprocesses; the judgment is in-process, by
    // the one matcher. Fatal on any deficit; a return
    // is the verdict.
    rbvcel_log::rbvcel_step(&format!(
        "Expediting the {} into {}",
        crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        regulus_parent.display(), //
    ));
    let regulus_clone = rbvcex_expede::rbvcex_cut(top, &regulus_parent, world, name, Some(text));

    rbvcel_log::rbvcel_line(&format!(
        "{} cut: {}",
        crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        regulus_clone.display(), //
    ));
    regulus_clone
}

// ── Step 4: prove the regulus (the battery, in order) ─────

fn zrbvcce_prove(
    parent: &Path,
    regulus_clone: &Path,
    top: &Path,
    bundle: &rbvcew_world::rbvcew_Bundle,
) {
    rbvcel_log::rbvcel_section(concat!(
        "Prove the ",
        crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
        " — the battery (RBSHE step 4)", //
    ));
    let regulus_parent = parent.join(bundle.regulus_dirname);
    let tt = regulus_clone.join(RBVCCD_TT_SUBDIR);

    zrbvcce_write_station(&regulus_parent);

    // The regulus's OWN tabtargets, on its sterile POSTULANT_LOCAL branch. The
    // regulus's z-coachman normalizes cwd to the regulus root, so these assay
    // the regulus though essai never leaves the maintainer tree.
    let qualify = zrbvccd_find_tt(&tt, RBVCCE_COL_QUALIFY_FAST, None);
    zrbvcce_require_regulus(
        rbvcer_run::rbvcer_stream(&qualify, &[], top, &[]),
        concat!(
            crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
            " fast-qualify", //
        ),
    );

    let fixture = zrbvccd_find_tt(&tt, RBVCCE_COL_FIXTURE, None);
    zrbvcce_require_regulus(
        rbvcer_run::rbvcer_stream(&fixture, &[RBVCCE_FIX_CUPEL], top, &[]),
        concat!(
            crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
            " cupel", //
        ),
    );
    zrbvcce_require_regulus(
        rbvcer_run::rbvcer_stream(&fixture, &[RBVCCE_FIX_PYX], top, &[]),
        concat!(
            crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
            " pyx", //
        ),
    );
    // Damnatio on POSTULANT_LOCAL, BEFORE any feigning — the proof of erasure.
    // It reddens on feigned fields by construction, which is what keeps a probe
    // branch from ever being mistaken for a regulus.
    zrbvcce_require_regulus(
        rbvcer_run::rbvcer_stream(&fixture, &[RBVCCE_FIX_DAMNATIO], top, &[]),
        concat!(
            crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
            " damnatio", //
        ),
    );

    // The regulus's root CLAUDE.md, shipped from the maintainer's committed
    // bytes like every other path, must carry no veil needle —
    // re-homed in-process from the theurge damnatio fixture's veil_stripped case,
    // whose census-bearing scan could only run where the veiled trees still
    // stand. The path-grain half (a withheld tree survived the strip) is already
    // covered by expede's object-graph delta sweep at cut time.
    let needles = rbvceu_loupe::rbvceu_assay_regulus(regulus_clone);
    if !needles.is_empty() {
        for needle in &needles {
            rbvcel_log::rbvcel_line(&format!(
                "{} veil needle: {}",
                crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE,
                needle, //
            ));
        }
        crate::rbvcel_fatal!(
            "the regulus's root CLAUDE.md carries {} veil needle(s) — abandon the regulus, repair on the maintainer tree, and re-cut (RBSHE)",
            needles.len(), //
        );
    }

    zrbvcce_feign_probe(regulus_clone, &tt, top);
}

/// Step 4a — write the regulus's identity-free station and empty secrets dir.
fn zrbvcce_write_station(regulus_parent: &Path) {
    rbvcel_log::rbvcel_step(concat!(
        "Writing the ",
        crate::rbvgeb_breviary::rbvgeb_regulus_possessive!(),
        " identity-free station", //
    ));
    let station_dir = regulus_parent.join(rbvcep_repo::RBVCEP_STATION_SUBDIR);
    let secrets_dir = station_dir.join(rbvcep_repo::RBVCEP_SECRETS_SUBDIR);
    let logs_dir = regulus_parent.join(rbvcep_repo::RBVCEP_LOGS_SUBDIR);
    let tackroom_dir = regulus_parent.join(rbvcep_repo::RBVCEP_TACKROOM_SUBDIR);

    zrbvcce_mkdir(&station_dir);
    zrbvcce_mkdir(&secrets_dir);
    zrbvcce_mkdir(&logs_dir);
    zrbvcce_mkdir(&tackroom_dir);

    // The station regime names its stores relative to the project root and
    // refuses an absolute one; the regulus clone is a sibling of both, so each
    // is named one level up from it.
    let burs = format!(
        "BURS_USER={}\nBURS_TINCTURE={}\nBURS_LOG_DIR=../{}\nBURS_TACKROOM=../{}\n",
        RBVCCE_STATION_USER,
        RBVCCE_STATION_TINCTURE,
        rbvcep_repo::RBVCEP_LOGS_SUBDIR,
        rbvcep_repo::RBVCEP_TACKROOM_SUBDIR, //
    );
    let burs_path = station_dir.join(rbvcep_repo::RBVCEP_STATION_FILE);
    std::fs::write(&burs_path, burs).unwrap_or_else(|e| {
        crate::rbvcel_fatal!(
            "failed to write station {}: {}",
            burs_path.display(),
            e, //
        )
    });
    rbvcel_log::rbvcel_line(&format!(
        "station written: {}",
        burs_path.display(), //
    ));
}

/// Step 4f — the consumer-seat probe: cut a throwaway probe branch, hand the
/// regulus its withheld feign tabtarget, feign a false station, run the
/// regulus's reveille from the consumer's seat, then return to the sterile
/// branch and drop the probe branch outright.
fn zrbvcce_feign_probe(regulus_clone: &Path, tt: &Path, top: &Path) {
    rbvcel_log::rbvcel_step("Consumer-seat probe: feign a station on a throwaway branch");
    let clone = rbvcep_repo::rbvcep_as_str(regulus_clone);

    // The sterile branch to return to (expede left the regulus on it). Captured,
    // not hardcoded — expede owns the branch name.
    let head = rbvcer_run::rbvcer_capture(
        "git",
        &["-C", &clone, "rev-parse", "--abbrev-ref", "HEAD"],
        top,
    );
    zrbvcce_require_regulus(
        head.code,
        concat!(
            "read ",
            crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
            " branch", //
        ),
    );
    let sterile_branch = head.stdout.trim().to_string();

    // The probe branch the feign door admits, read from the regulus clone's own
    // declaration rather than named here.
    let probe_branch = zrbvcce_probe_branch(regulus_clone, top);
    zrbvcce_git_stream(
        &clone,
        &["checkout", "-b", &probe_branch],
        top,
        "cut the probe branch",
    );

    // Hand the regulus its feign tabtarget: a byte-copy of an existing
    // regulus tabtarget under the withheld colophon's name (the trampolines are
    // byte-generic; the runtime `${0##*/}` resolves the rbw-MF colophon).
    let donor = zrbvccd_find_tt(tt, RBVCCE_COL_QUALIFY_FAST, None);
    let feign_tt = tt.join(RBVCCE_FEIGN_TT);
    brprs_program_copy(&donor, &feign_tt).unwrap_or_else(|e| {
        crate::rbvcel_fatal!(
            "failed to install the feign tabtarget {}: {}",
            feign_tt.display(),
            e, //
        )
    });

    // Rebuild (regenerates the regulus's tabtarget context from the now-complete
    // tt/ set), then commit the seed so the tree is clean before feign — feign's
    // own clean-tree gate demands it, and the probe commit must carry the seed
    // alone.
    let build = zrbvccd_find_tt(tt, RBVCCE_COL_BUILD, None);
    zrbvcce_require_regulus(
        rbvcer_run::rbvcer_stream(&build, &[], top, &[]),
        concat!(
            crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
            " build (probe)", //
        ),
    );
    zrbvcce_git_stream(&clone, &["add", "-A"], top, "stage the probe seed");
    zrbvcce_git_stream(
        &clone,
        &["commit", "-m", "probe: feign a station"],
        top,
        "commit the probe seed",
    );

    // Feign a visibly-false station (BURE_CONFIRM=skip — the ceremony drives it
    // headlessly), then run the regulus's reveille from the consumer's seat.
    let feign = tt.join(RBVCCE_FEIGN_TT);
    zrbvcce_require_regulus(
        rbvcer_run::rbvcer_stream(&feign, &[], top, &[("BURE_CONFIRM", "skip")]),
        concat!(
            crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
            " feign", //
        ),
    );
    let reveille = zrbvccd_find_tt(tt, RBVCCD_COL_SUITE, Some(RBVCCE_SUITE_REVEILLE));
    zrbvcce_require_regulus(
        rbvcer_run::rbvcer_stream(&reveille, &[], top, &[]),
        concat!(
            crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
            " reveille (consumer seat)", //
        ),
    );

    // Return to the sterile branch and drop the probe outright — it deliberately
    // holds withheld paths (the feigned station, the copied marshal tabtarget), so
    // dropping it leaves the clone carrying exactly one branch and zero remotes.
    rbvcel_log::rbvcel_step("Returning to the sterile branch and dropping the probe");
    zrbvcce_git_stream(
        &clone,
        &["checkout", &sterile_branch],
        top,
        "return to the sterile branch",
    );
    zrbvcce_git_stream(
        &clone,
        &["branch", "-D", &probe_branch],
        top,
        "drop the probe branch",
    );
    rbvcel_log::rbvcel_line(&format!(
        "consumer-seat reveille green; {} back on {}",
        crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        sterile_branch, //
    ));
}

/// The throwaway probe branch's name, printed by a bash child that sources the
/// regulus clone's own constants module — the one declaration, and the copy the
/// feign door reads. Fatal on a nonzero exit or an empty value.
fn zrbvcce_probe_branch(regulus_clone: &Path, top: &Path) -> String {
    let module =
        rbvcep_repo::rbvcep_as_str(&regulus_clone.join(rbvcex_expede::RBVCEX_CONSTANTS_MODULE));
    let got = rbvcer_run::rbvcer_capture("bash", &["-c", RBVCCE_PROBE_READ, "bash", &module], top);
    if got.code != 0 {
        crate::rbvcel_fatal!(
            "failed to read the probe branch from {} (bash exited {}): {}",
            module,
            got.code,
            got.stderr.trim(), //
        );
    }
    let branch = got.stdout.trim().to_string();
    if branch.is_empty() {
        crate::rbvcel_fatal!(
            "the probe branch read from {} is empty",
            module, //
        );
    }
    rbvcel_log::rbvcel_line(&format!(
        "probe branch read from {}: {}",
        module,
        branch, //
    ));
    branch
}

// ── Small shared helpers ────────────────────────────────────

/// git -C <clone> <args>, streamed, fatal on non-zero with the act named.
fn zrbvcce_git_stream(clone: &str, args: &[&str], top: &Path, act: &str) {
    let mut full = vec!["-C", clone];
    full.extend_from_slice(args);
    let code = rbvcer_run::rbvcer_stream("git", &full, top, &[]);
    if code != 0 {
        crate::rbvcel_fatal!(
            "failed to {} (git exited {})",
            act,
            code, //
        );
    }
}

fn zrbvcce_mkdir(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap_or_else(|e| {
        crate::rbvcel_fatal!(
            "failed to create {}: {}",
            dir.display(),
            e, //
        )
    });
}

/// A red in the gate or a pre-cut assay: the fault is on the maintainer tree.
fn zrbvcce_require_source(code: i32, what: &str) {
    if code != 0 {
        crate::rbvcel_fatal!(
            "{} failed (exit {}) — repair on the maintainer tree, then run essai again (RBSHE)",
            what,
            code, //
        );
    }
}

/// A red in the regulus battery: abandon the regulus, repair on the
/// maintainer tree, re-cut. Never patch the regulus forward (RBSHE).
fn zrbvcce_require_regulus(code: i32, what: &str) {
    if code != 0 {
        crate::rbvcel_fatal!(
            "{} failed (exit {}) — abandon the regulus, repair on the maintainer tree, and re-cut (RBSHE: a finding means re-cut, never patch forward)",
            what, code, //
        );
    }
}
