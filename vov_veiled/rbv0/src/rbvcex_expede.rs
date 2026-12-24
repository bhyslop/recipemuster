// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// Author: Brad Hyslop <bhyslop@scaleinvariant.org>
//
// RBVCEX — expede: the cut. Build the delivery regulus by ADDITION into a
// clone of the public repository (RBSHC "The cut, and the single matcher";
// RBSHE step 3). Absorbed into the hierophant by the 260718 re-ruling —
// essai runs this in-process, judging every path through the one matcher
// (rbvcem_perambulation).
//
// TWO WORKERS RUN AS SUBPROCESSES, AND NEITHER JUDGES. The regulus's own
// sterilize must be the clone's copy. The parcel engine is a builder: it forms
// a parcel of the carried kits from the commit being cut and installs it into
// the clone, and whether anything it lays may stay is the matcher's to say.
//
// THE CANDIDATE IS BUILT TWICE, AND THE TWO MUST BE ONE TREE. The parcel build
// is the candidate, the only one committed and returned. The copier, which lays
// every shipped path itself, builds the comparison in a second clone at the same
// base commit, and the cut refuses naming each path that differs by content, by
// mode or by presence. No difference is admitted.
//
// EXPEDE IS A PURE LOCAL CONSTRUCTOR. It clones the real public base, builds
// the regulus atop it, and PUSHES NOTHING. It severs the clone's origin, so
// the finished regulus holds zero remotes and no upstream: the cut wires no
// remote that could reach the public target, so no bug in it can, and a bare
// push from the regulus goes nowhere. The three public pushes are ostend's
// alone, each naming its address and its one refspec behind its own prompt.
//
// THE CUT WRITES ONE LINE OF THE KIT. The olympiad's public name goes into the
// kit's one constant holding it, ahead of the sterilize, so the links a
// delivered kit prints name the tag ostend puts on the promoted commit. The
// freshness re-cut writes the name the standing regulus carries, read off its
// commit, since a re-cut without it would differ from every standing regulus.
//
// THE REGULUS IS BUILT BY ADDITION, and everything else here follows from
// it. The clone is of the PUBLIC repository, so the object graph the push
// walks began with no private object in it and never receives one. The install
// does lay withheld files in the clone's working tree, from inside the carried
// kits, and every one leaves before anything is staged, so none is ever written
// into the clone's object store. The 2026-07-13 regulus
// was built the other way — the whole repository, then removals — and its TIP
// was spotless while its history went to the remote at 292 MiB. Construction
// is the prevention; the delta sweep below is not the guard, it is the proof
// that the guard held.

use std::collections::{
    BTreeMap,
    BTreeSet, //
};
use std::path::{
    Path,
    PathBuf, //
};

use crate::rbvccd_docimasy::RBVCCD_TT_SUBDIR;
use crate::rbvcel_log;
use crate::rbvcem_perambulation;
use crate::rbvcep_repo;
use crate::rbvcer_run;
use crate::rbvcew_world;
use crate::rbvgeb_breviary;

// ── The cut's constants ─────────────────────────────────────

// The world-specific endpoints — the base remote, its push sentinel and URL,
// and the narthex in both its forms — are the elected bundle's
// (rbvcew_world), read through the world each entry point takes; none is
// spelled here.

/// The expected HTTP status of an anonymous read of a private narthex.
const RBVCEX_NARTHEX_PRIVATE_STATUS: &str = "404";

/// The regulus's local branch — and, reused by operator ruling (260715),
/// the public staging branch name too. Deliberately NOT "main": a branch
/// named main would let a default-shaped push land on public main. It is the
/// only branch the finished clone carries; the preview and staging pushes
/// both spell POSTULANT_LOCAL:POSTULANT_LOCAL, and only ostend's promotion
/// spells POSTULANT_LOCAL:main, exactly once.
pub const RBVCEX_REGULUS_BRANCH: &str = "POSTULANT_LOCAL";

/// The shell variable every printed fresh-clone recipe names its clone by:
/// the operator edits the one line that sets it and copies every other line
/// verbatim, as the rendered procedure's recipes spell it.
pub const RBVCEX_FRESH_CLONE_VAR: &str = "FRESH_CLONE";

/// The placeholder the one editable line of every fresh-clone recipe prints.
/// It asks for an absolute path because the recipe discards the clone with
/// rm -rf on the variable: a relative path resolved after a change of
/// directory would aim that delete somewhere else.
pub const RBVCEX_FRESH_CLONE_PLACE: &str = "«an absolute path for a new directory»";

/// The subject of the freshness re-cut's single commit. The freshness matcher
/// compares trees, never commits, so its re-cut carries this fixed subject and
/// no prepared text; the regulus essai cuts carries the prepared text.
const RBVCEX_REGULUS_SUBJECT: &str = concat!(
    "Recipe ",
    crate::rbvgeb_breviary::rbvgeb_bottle_base_lettrine!(),
    " release candidate", //
);

/// The prepared text's shape (operator, 261210): a brief, a blank line, then
/// three to five bullets, no line wider than a pull request shows unwrapped.
/// The tool checks the shape and writes none of the words.
pub const RBVCEX_TEXT_WIDTH: usize = 72;
const RBVCEX_TEXT_BULLETS_MIN: usize = 3;
const RBVCEX_TEXT_BULLETS_MAX: usize = 5;
const RBVCEX_TEXT_BULLET: &str = "- ";
const RBVCEX_TEXT_CONTINUE: &str = "  ";

/// The kit's own bash constants module, relative to a repo root: the home of the
/// one line holding the olympiad's public name, and of the probe branch's name.
pub(crate) const RBVCEX_CONSTANTS_MODULE: &str = "Tools/rbk/rbc0/rbcc_constants.sh";

/// The one line of that module holding the olympiad's public name, as the text
/// ahead of the name and the text after it; the line carries nothing else.
const RBVCEX_NAME_OPEN: &str = "readonly RBCC_olympiad_name=\"";
const RBVCEX_NAME_CLOSE: &str = "\"";

/// How many numbers an olympiad's public name holds, and what parts them.
const RBVCEX_NAME_NUMBERS: usize = 3;
const RBVCEX_NAME_JOINT: char = '.';

/// The sterilize script, repo-relative. The cut runs THE REGULUS'S copy of
/// this path, never the maintainer's — the perambulation is what guarantees
/// the regulus has it (RBSHC: the one boundary deliberately not absorbed).
const RBVCEX_STERILIZE_PATH: &str = "Tools/rbk/rbl0/rblm_sterilize.sh";

/// The scratch directory each build holds of its own, beside its clone and never
/// inside it, so `git add --all` in the clone can never stage what lands here:
/// the archive tar, the sterilize subprocess's temp root, and in the parcel
/// build the parcel and its settings file.
const RBVCEX_SCRATCH_SUBDIR: &str = "scratch";

/// The BUK module subtree, relative to a repo root — joined onto the CLONE and
/// handed to the sterilize subprocess as its BURD_BUK_DIR, in the dispatch file
/// and in the exported pair alike. The script sources BUK from its own tree and
/// refuses a kit directory that is not that tree's own, so the clone's kit is the
/// only one it accepts.
const RBVCEX_BUK_SUBDIR: &str = "Tools/buk";

/// The dispatch file the cut composes for the sterilize subprocess, written
/// beneath the scratch directory: the subprocess holds no dispatch of its own,
/// so its values reach it through this file and the pointer naming it.
const RBVCEX_BURD_FILE: &str = "burd.env";

/// The config regime of a repo root, relative to it — the dispatch file names
/// the regulus's own, which the command module sources beside the dispatch file.
/// Its directory is the moorings directory the dispatch file names as well, which
/// BUK's dispatch regime reads when it kindles.
const RBVCEX_BURC_PATH: &str = "rbmm_moorings/burc.env";

/// The route from a repo root to its kits, its closing slash part of it: a kit is
/// one directory beneath it, named by its prefix and the letter that closes every
/// kit's name.
const RBVCEX_KITS_ROUTE: &str = "Tools/";
const RBVCEX_KIT_CLOSE: char = 'k';

/// The parcel engine's binary, relative to the maintainer root: the residence and
/// the byname its collar declares.
pub(crate) const RBVCEX_ENGINE_PATH: &str = "Tools/brk/bpe0/target/release/bpx";

/// The door that builds the parcel engine, as the refusal over an absent one
/// names it. The cut never drives it.
pub(crate) const RBVCEX_ENGINE_HEEL: &str = "tt/bkw-h.Heel.sh bpen_app";

/// The engine's verb that forms a parcel, spelled here alone.
const RBVCEX_ENGINE_FORM: &str = "truss";

/// What a kit's slash-command file and its hook file wear after the kit's prefix.
const RBVCEX_WEAR_SLASH: &str = "c-";
const RBVCEX_WEAR_HOOK: &str = "h-";

/// The parcel and the settings file it is formed for, both beneath the parcel
/// build's scratch directory and both deleted once the install has ended.
const RBVCEX_PARCEL_SUBDIR: &str = "parcel";
const RBVCEX_PARCEL_SETTINGS: &str = "parcel-target.env";

/// The parcel's own bootstrap, at its root.
const RBVCEX_PARCEL_INSTALL: &str = "bpi_install.sh";

/// The copier's build, beneath the target dir: a clone and a scratch directory
/// of its own, deleted whole once the two builds are read as one tree.
const RBVCEX_COPIER_SUBDIR: &str = "copier";
const RBVCEX_COPIER_CLONE_SUBDIR: &str = "clone";

/// The directory of a clone the removal of withheld files never enters.
const RBVCEX_GIT_SUBDIR: &str = ".git";

// ── The cut ─────────────────────────────────────────────────

/// The prepared text judged against its shape, pure: the text as the regulus
/// commit carries it on success — one trailing newline dropped, nothing else
/// changed — or every line at fault. Line 1 is the brief, 1 to 72 characters;
/// line 2 is empty; then 3 to 5 bullets, each opening "- ", a line opening two
/// spaces continuing the line before it; nothing else stands, no line is wider
/// than 72 characters, and none carries a control character or trailing space.
pub fn rbvcex_text_verdict(raw: &str) -> Result<String, Vec<String>> {
    let body = raw.strip_suffix('\n').unwrap_or(raw);
    let lines: Vec<&str> = body.split('\n').collect();
    let mut faults: Vec<String> = Vec::new();
    let mut bullets = 0;
    for (i, line) in lines.iter().enumerate() {
        let n = i + 1;
        let len = line.chars().count();
        if line.chars().any(|c| c.is_control()) {
            faults.push(format!(
                "line {} carries a control character (a tab or a carriage return)",
                n, //
            ));
        }
        if len > RBVCEX_TEXT_WIDTH {
            faults.push(format!(
                "line {} is {} characters, wider than {}",
                n,
                len,
                RBVCEX_TEXT_WIDTH, //
            ));
        }
        if line.ends_with(' ') {
            faults.push(format!(
                "line {} ends in a space",
                n, //
            ));
        }
        let opens_word = |prefix: &str| {
            line.strip_prefix(prefix)
                .and_then(|rest| rest.chars().next())
                .is_some_and(|c| !c.is_whitespace())
        };
        match n {
            1 => {
                if line.is_empty() || line.starts_with(char::is_whitespace) {
                    faults.push("line 1, the brief, is empty or opens on a space".to_string());
                }
            }
            2 => {
                if !line.is_empty() {
                    faults.push("line 2 is not empty".to_string());
                }
            }
            _ => {
                if opens_word(RBVCEX_TEXT_BULLET) {
                    bullets += 1;
                } else if !(opens_word(RBVCEX_TEXT_CONTINUE) && bullets > 0) {
                    faults.push(format!(
                        "line {} neither opens a bullet with \"{}\" nor continues one with two spaces",
                        n, RBVCEX_TEXT_BULLET, //
                    ));
                }
            }
        }
    }
    if !(RBVCEX_TEXT_BULLETS_MIN..=RBVCEX_TEXT_BULLETS_MAX).contains(&bullets) {
        faults.push(format!(
            "{} bullet(s), not {} to {}",
            bullets,
            RBVCEX_TEXT_BULLETS_MIN,
            RBVCEX_TEXT_BULLETS_MAX, //
        ));
    }
    if faults.is_empty() {
        Ok(body.to_string())
    } else {
        Err(faults)
    }
}

/// An olympiad's public name judged against its shape, pure: three decimal
/// numbers joined by dots, none opening on a zero unless it is zero itself, and
/// nothing else.
pub fn rbvcex_name_shape(name: &str) -> Result<(), String> {
    let numbers: Vec<&str> = name.split(RBVCEX_NAME_JOINT).collect();
    let number = |n: &&str| {
        !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) && (*n == "0" || !n.starts_with('0'))
    };
    if numbers.len() == RBVCEX_NAME_NUMBERS && numbers.iter().all(number) {
        return Ok(());
    }
    Err(format!(
        "'{}' is not an {} public name: three numbers joined by dots, none opening on a zero, as 1.2.3",
        name,
        rbvgeb_breviary::RBVGEB_OLYMPIAD_POSSESSIVE, //
    ))
}

/// The name one line of the constants module holds, where the line is the one
/// that holds it.
fn zrbvcex_name_on(line: &str) -> Option<&str> {
    line.strip_prefix(RBVCEX_NAME_OPEN)
        .and_then(|rest| rest.strip_suffix(RBVCEX_NAME_CLOSE))
}

/// The one name the constants module's text holds, pure: a refusal where no
/// line holds one, or more than one does.
pub(crate) fn zrbvcex_name_read(module: &str) -> Result<String, String> {
    let held: Vec<&str> = module.lines().filter_map(zrbvcex_name_on).collect();
    match held.as_slice() {
        [name] => Ok(name.to_string()),
        _ => Err(format!(
            "{} carries {} line(s) holding the {} public name, not exactly one",
            RBVCEX_CONSTANTS_MODULE,
            held.len(),
            rbvgeb_breviary::RBVGEB_OLYMPIAD_POSSESSIVE, //
        )),
    }
}

/// The constants module's text with `name` on its one line, every other byte as
/// it stood, pure: a refusal unless exactly one such line stands.
pub(crate) fn zrbvcex_name_written(module: &str, name: &str) -> Result<String, String> {
    zrbvcex_name_read(module)?;
    Ok(module
        .split_inclusive('\n')
        .map(|line| {
            let body = line.strip_suffix('\n').unwrap_or(line);
            match zrbvcex_name_on(body) {
                Some(_) => format!(
                    "{}{}{}{}",
                    RBVCEX_NAME_OPEN,
                    name,
                    RBVCEX_NAME_CLOSE,
                    &line[body.len()..], //
                ),
                None => line.to_string(),
            }
        })
        .collect())
}

/// Write the olympiad's public name into the clone's own constants module,
/// before its sterilize sources it. Fatal unless exactly one line holds it.
fn zrbvcex_write_name(clone_dir: &Path, name: &str) {
    let path = clone_dir.join(RBVCEX_CONSTANTS_MODULE);
    let module = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        crate::rbvcel_fatal!(
            "cannot read {}: {}",
            path.display(),
            e, //
        )
    });
    let written = zrbvcex_name_written(&module, name).unwrap_or_else(|refusal| {
        crate::rbvcel_fatal!(
            "{}",
            refusal, //
        )
    });
    std::fs::write(&path, written).unwrap_or_else(|e| {
        crate::rbvcel_fatal!(
            "cannot write {}: {}",
            path.display(),
            e, //
        )
    });
}

/// The olympiad's public name a standing regulus carries, read off its one
/// commit and never its working files. Fatal where it holds none of the shape,
/// as one cut before the name was written into it does.
pub fn rbvcex_standing_name(regulus_clone: &Path, top: &Path) -> String {
    let clone = rbvcep_repo::rbvcep_as_str(regulus_clone);
    let blob = format!(
        "HEAD:{}",
        RBVCEX_CONSTANTS_MODULE, //
    );
    let got = rbvcer_run::rbvcer_capture("git", &["-C", &clone, "show", &blob], top);
    let name = if got.code == 0 {
        zrbvcex_name_read(&got.stdout)
    } else {
        Err(got.stderr.trim().to_string())
    };
    name.and_then(|n| rbvcex_name_shape(&n).map(|_| n))
        .unwrap_or_else(|refusal| {
            crate::rbvcel_fatal!(
                "the standing {} carries no {} public name: {}; run {} again, naming one",
                rbvgeb_breviary::RBVGEB_REGULUS_BASE,
                rbvgeb_breviary::RBVGEB_OLYMPIAD_POSSESSIVE,
                refusal,
                rbvgeb_breviary::RBVGEB_ESSAI_BASE, //
            )
        })
}

/// The ref an olympiad's public name stands at as a tag.
pub(crate) fn rbvcex_tag_ref(name: &str) -> String {
    format!(
        "refs/tags/{}",
        name, //
    )
}

/// The commit a listing's tag of `name` comes to, pure: the peeled line where
/// the tag is annotated, else the tag's own; None where no such tag is listed.
pub(crate) fn rbvcex_tag_commit(refs: &[(String, String)], name: &str) -> Option<String> {
    let tag_ref = rbvcex_tag_ref(name);
    let peeled_ref = format!(
        "{}^{{}}",
        tag_ref, //
    );
    let at = |wanted: &str| {
        refs.iter()
            .find(|(_, n)| n == wanted)
            .map(|(sha, _)| sha.clone())
    };
    at(&peeled_ref).or_else(|| at(&tag_ref))
}

/// Whether `name` is free to be given on the repository a listing was read from,
/// pure. A branch of that name refuses wherever it stands, since a link could
/// not tell it from the tag; a tag of it refuses unless it comes to `tip`, the
/// commit being given the name, where one is given. A name once held is spent:
/// a tag never moves.
pub(crate) fn rbvcex_name_free(
    refs: &[(String, String)],
    name: &str,
    tip: Option<&str>,
    base_noun: &str,
) -> Result<(), String> {
    let branch_ref = format!(
        "refs/heads/{}",
        name, //
    );
    let branch = refs.iter().find(|(_, n)| n == &branch_ref);
    let (kind, sha) = match (branch, rbvcex_tag_commit(refs, name)) {
        (Some((sha, _)), _) => ("a branch", sha.clone()),
        (None, Some(sha)) if tip != Some(sha.as_str()) => ("a tag", sha),
        _ => return Ok(()),
    };
    Err(format!(
        "the {} already holds {} as {} at {}, and an {} public name is given once and never moved; run {} again under a name nothing holds",
        base_noun,
        name,
        kind,
        sha,
        rbvgeb_breviary::RBVGEB_OLYMPIAD_POSSESSIVE,
        rbvgeb_breviary::RBVGEB_ESSAI_BASE, //
    ))
}

/// Cut the delivery regulus by addition into {target_dir}/regulus, atop the
/// elected world's public base, its kit carrying `name` as the olympiad's public
/// name and its one commit carrying `text` as its message —
/// the prepared text essai checked — or, given none, the fixed subject the
/// freshness re-cut carries. The regulus is built by parcel; the copier builds it
/// again beside it, and the two staged must be one git tree.
/// Fatal on any deficit; returns the regulus clone path only when every
/// refusal is satisfied: a staged change against the base, refused in plain
/// words ahead of the commit where the candidate carries none; two builds of one
/// tree; one commit atop the public base on POSTULANT_LOCAL, no withheld path in the delta,
/// zero remotes.
pub fn rbvcex_cut(
    top: &Path,
    target_dir: &Path,
    world: rbvcew_world::rbvcew_World,
    name: &str,
    text: Option<&str>,
) -> PathBuf {
    let bundle = rbvcew_world::rbvcew_bundle(world);
    if !target_dir.is_absolute() {
        crate::rbvcel_fatal!(
            "target directory must be an absolute path: {}",
            target_dir.display(), //
        );
    }
    if target_dir.exists() {
        crate::rbvcel_fatal!(
            "target directory already exists: {}",
            target_dir.display(), //
        );
    }

    // Clean-tree gate. Every shipped byte is taken from the COMMITTED record,
    // so an uncommitted edit would be silently absent from the regulus —
    // the tree the operator is looking at would not be the tree that shipped.
    let status = rbvcer_run::rbvcer_capture("git", &["status", "--porcelain"], top);
    if status.code != 0 {
        crate::rbvcel_fatal!(
            "git status failed:\n{}",
            status.stderr.trim(), //
        );
    }
    if !status.stdout.trim().is_empty() {
        crate::rbvcel_fatal!(
            "working tree not clean — commit before the cut; the regulus is cut from committed bytes:\n{}",
            status.stdout.trim(), //
        );
    }

    // The parcel engine must already stand. The cut names its door and never
    // drives it: a build here would reach past the ceremony into the kennel.
    let engine = top.join(RBVCEX_ENGINE_PATH);
    if let Err(refusal) = zrbvcex_engine_verdict(&engine) {
        crate::rbvcel_fatal!(
            "{}",
            refusal, //
        );
    }

    // The perambulation must be structurally sound and TOTAL before anything
    // is cut from it. An unjudged path is not a warning to be carried
    // forward: it means the project has not ruled on a file it tracks, and a
    // regulus cut in that state would silently ship it or silently drop it.
    // Red until judged, and the cut is where that bites.
    if let Err(e) = rbvcem_perambulation::rbvcem_validate(rbvcem_perambulation::RBVCEM_ROWS) {
        crate::rbvcel_fatal!(
            "{}",
            e, //
        );
    }
    let tracked = zrbvcex_tracked(top);
    let unjudged = rbvcem_perambulation::rbvcem_unjudged(&tracked);
    if !unjudged.is_empty() {
        for path in &unjudged {
            rbvcel_log::rbvcel_line(&format!(
                "unjudged: {}",
                path, //
            ));
        }
        crate::rbvcel_fatal!(
            "{} tracked path(s) the perambulation has not judged — rule them ship or withhold in the perambulation table",
            unjudged.len(), //
        );
    }
    let dead = rbvcem_perambulation::rbvcem_dead_rows(&tracked);
    if !dead.is_empty() {
        for (prefix, disposition) in &dead {
            rbvcel_log::rbvcel_line(&format!(
                "dead row: {}|{}",
                prefix,
                disposition, //
            ));
        }
        crate::rbvcel_fatal!(
            "{} perambulation row(s) judge no tracked path — stale or shadowed",
            dead.len(), //
        );
    }

    // The base. A regulus is one commit atop the real PUBLIC main, so the
    // base remote is not optional scenery — it is the thing being added to.
    // The cut only ever CLONES it; it is severed from the clone below.
    let fetch = rbvcer_run::rbvcer_capture("git", &["remote", "get-url", bundle.base_remote], top);
    if fetch.code != 0 {
        crate::rbvcel_fatal!(
            "{} is not configured — the {} is built by addition atop the {}, so a remote pointing at it is required:\n{}\n{}",
            bundle.base_remote,
            rbvgeb_breviary::RBVGEB_REGULUS_BASE,
            bundle.base_noun,
            rbvcel_log::rbvcel_command_block(&[
                "git",
                "remote",
                "add",
                bundle.base_remote,
                bundle.base_url,
            ]),
            fetch.stderr.trim(), //
        );
    }
    let fetch_url = fetch.stdout.trim().to_string();
    if fetch_url.is_empty() {
        crate::rbvcel_fatal!(
            "{} URL is empty",
            bundle.base_remote, //
        );
    }

    // The base's IDENTITY, asserted before anything is cloned — the safety
    // condition of the non-fatal base inventory (see rbvcew_Bundle base_url).
    if fetch_url != bundle.base_url {
        crate::rbvcel_fatal!(
            "{} points at {}, not the expected public base {} — refusing to cut atop the wrong repository (the base-inventory sweep is non-fatal ONLY because the base is the genuinely public repo)",
            bundle.base_remote, fetch_url, bundle.base_url, //
        );
    }

    // The base is read-only, asserted. A live push url to the public target
    // is refused before a single object is cloned.
    let push = rbvcer_run::rbvcer_capture(
        "git",
        &["remote", "get-url", "--push", bundle.base_remote],
        top,
    );
    if push.code != 0 {
        crate::rbvcel_fatal!(
            "cannot read {} push url:\n{}",
            bundle.base_remote,
            push.stderr.trim(), //
        );
    }
    if push.stdout.trim() != bundle.base_push_disabled {
        crate::rbvcel_fatal!(
            "{} has a live push url ({}) — the base must be read-only. Neuter it:\n{}",
            bundle.base_remote,
            push.stdout.trim(),
            rbvcel_log::rbvcel_command_block(&[
                "git",
                "remote",
                "set-url",
                "--push",
                bundle.base_remote,
                bundle.base_push_disabled,
            ]), //
        );
    }

    let head = rbvcer_run::rbvcer_capture("git", &["rev-parse", "HEAD"], top);
    if head.code != 0 {
        crate::rbvcel_fatal!(
            "git rev-parse HEAD failed:\n{}",
            head.stderr.trim(), //
        );
    }
    let head = head.stdout.trim().to_string();

    let shipped = rbvcem_perambulation::rbvcem_shipped(&tracked);
    if shipped.is_empty() {
        crate::rbvcel_fatal!("the perambulation ships nothing — refusing to cut an empty regulus");
    }

    let kits = zrbvcex_carried_kits();
    let beside: Vec<String> = shipped
        .iter()
        .filter(|path| !zrbvcex_is_carried(path, &kits))
        .cloned()
        .collect();

    let clone_dir = target_dir.join(rbvcep_repo::RBVCEP_REGULUS_SUBDIR);
    let clone = rbvcep_repo::rbvcep_as_str(&clone_dir);

    rbvcel_log::rbvcel_section(concat!(
        "The cut — build the ",
        crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
        " by addition (RBSHE step 3)", //
    ));
    rbvcel_log::rbvcel_line(&format!(
        "Source commit:        {}",
        head, //
    ));
    rbvcel_log::rbvcel_line(&format!(
        "Public base remote:   {}",
        bundle.base_remote, //
    ));
    rbvcel_log::rbvcel_line(&format!(
        "Public base URL:      {}",
        fetch_url, //
    ));
    rbvcel_log::rbvcel_line(&format!(
        "{} clone:      {}",
        crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE_LETTRINE,
        clone_dir.display(), //
    ));
    rbvcel_log::rbvcel_line(&format!(
        "{} branch:     {}",
        crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE_LETTRINE,
        RBVCEX_REGULUS_BRANCH, //
    ));
    rbvcel_log::rbvcel_line(&format!(
        "Public name:        {}",
        name, //
    ));
    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_line(&format!(
        "The {} is built by ADDITION in a clone of the {}.",
        rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        bundle.base_noun, //
    ));
    rbvcel_log::rbvcel_line("No private object enters the object graph: what an install lays that");
    rbvcel_log::rbvcel_line("the perambulation withholds leaves before anything is staged.");
    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_line(&format!(
        "It is built twice from the committed bytes. By parcel: the kits {}",
        zrbvcex_kit_list(&kits), //
    ));
    rbvcel_log::rbvcel_line(&format!(
        "are formed and installed, and the other {} of {} shipped paths laid.",
        beside.len(),
        shipped.len(), //
    ));
    rbvcel_log::rbvcel_line("By the copier, in a second clone: every shipped path laid. Each is");
    rbvcel_log::rbvcel_line("lustrated and regenerated by its own clone's rblm_sterilize.sh, and");
    rbvcel_log::rbvcel_line("the cut refuses unless the two, staged, are one git tree.");
    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_line("The clone receives NO station and NO secrets directory, and it is");
    rbvcel_log::rbvcel_line(concat!(
        "SEVERED from its origin: the finished ",
        crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
        " holds zero remotes,", //
    ));
    rbvcel_log::rbvcel_line("so the cut cannot push it anywhere. The reveal is ostend's.");
    rbvcel_log::rbvcel_blank();

    rbvcel_log::rbvcel_step("Cloning the public base");
    if let Err(e) = std::fs::create_dir(target_dir) {
        crate::rbvcel_fatal!(
            "failed to create target directory {}: {}",
            target_dir.display(),
            e, //
        );
    }
    let scratch_dir = target_dir.join(RBVCEX_SCRATCH_SUBDIR);
    if let Err(e) = std::fs::create_dir(&scratch_dir) {
        crate::rbvcel_fatal!(
            "failed to create scratch directory {}: {}",
            scratch_dir.display(),
            e, //
        );
    }
    let code = rbvcer_run::rbvcer_stream("git", &["clone", &fetch_url, &clone], top, &[]);
    if code != 0 {
        crate::rbvcel_fatal!(
            "failed to clone the public base (git exited {})",
            code, //
        );
    }

    // The base is surveyed BEFORE anything is added to it, over its whole
    // object graph. Under a real public base this is an INVENTORY, not a
    // gate: the public history may already carry withheld paths a prior era
    // disclosed, and already-disclosed history can be known but not
    // un-disclosed. Surfaced for the operator to acknowledge — loud, never
    // fatal, never silent. What this cut is answerable for is the DELTA it
    // adds, swept fatally below.
    rbvcel_log::rbvcel_step("Surveying the public base (inventory)");
    let base_graph = zrbvcex_graph_paths(&clone_dir, &["--all"], "base");
    let base_inventory = zrbvcex_base_inventory(&base_graph);
    if base_inventory.is_empty() {
        rbvcel_log::rbvcel_line("Base object graph clean: no withheld path in the public history");
    } else {
        rbvcel_log::rbvcel_blank();
        rbvcel_log::rbvcel_warn(&format!(
            "BASE INVENTORY — {} withheld path(s) already in the public history.",
            base_inventory.len(), //
        ));
        rbvcel_log::rbvcel_line(
            "Already disclosed; cannot be un-disclosed by this cut. This is not",
        );
        rbvcel_log::rbvcel_line("a leak of THIS cut — acknowledge and proceed.");
        for path in &base_inventory {
            rbvcel_log::rbvcel_line(&format!(
                "  {}",
                path, //
            ));
        }
        rbvcel_log::rbvcel_blank();
    }

    // The public repository may carry no commit at all — an empty base is the
    // legitimate state before the first regulus is ever published. Then the
    // regulus is a ROOT commit, and "one commit atop the base" means one
    // commit, full stop. The base SHA is captured now, as a value, so the
    // delta range and the commit count below survive the branch surgery.
    let base_sha = {
        let got = rbvcer_run::rbvcer_capture("git", &["-C", &clone, "rev-parse", "HEAD"], top);
        if got.code == 0 {
            let sha = got.stdout.trim().to_string();
            rbvcel_log::rbvcel_line(&format!(
                "Public base commit:   {}",
                sha, //
            ));
            Some(sha)
        } else {
            rbvcel_log::rbvcel_line(concat!(
                "Public base commit:   (none — the base is empty; this ",
                crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
                " is a root commit)", //
            ));
            None
        }
    };

    // Sever the clone from its origin. From here the clone holds no remote,
    // so nothing it does can reach the public repository. Every byte laid comes
    // from the maintainer repo (the parcel, and git archive of HEAD), never from
    // the clone's remote, so the sever costs the build nothing.
    // Zero remotes is asserted again at the end, as the finished regulus's
    // standing property.
    rbvcel_log::rbvcel_step("Severing the clone from its origin");
    zrbvcex_git_capture(
        &clone,
        &["remote", "remove", "origin"],
        top,
        "sever the clone's origin",
    );

    // Open the regulus's own branch, and drop every other. The clone must
    // carry exactly ONE branch, named POSTULANT_LOCAL — so even a forbidden
    // fan-out push (--all) could name nothing but POSTULANT_LOCAL, never
    // main. On an empty base the unborn branch is simply renamed.
    rbvcel_log::rbvcel_step(&format!(
        "Opening the {} branch {}",
        crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        RBVCEX_REGULUS_BRANCH, //
    ));
    zrbvcex_git_capture(
        &clone,
        &["checkout", "-b", RBVCEX_REGULUS_BRANCH],
        top,
        concat!(
            "open the ",
            crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
            " branch", //
        ),
    );
    let heads = rbvcer_run::rbvcer_capture(
        "git",
        &[
            "-C",
            &clone,
            "for-each-ref",
            "--format=%(refname:short)",
            "refs/heads/",
        ],
        top,
    );
    if heads.code != 0 {
        crate::rbvcel_fatal!(
            "failed to list the clone's branches:\n{}",
            heads.stderr.trim(), //
        );
    }
    for head_ref in heads.stdout.lines() {
        let head_ref = head_ref.trim();
        if head_ref.is_empty() || head_ref == RBVCEX_REGULUS_BRANCH {
            continue;
        }
        zrbvcex_git_capture(
            &clone,
            &["branch", "-D", head_ref],
            top,
            "drop a base branch",
        );
    }

    // The second clone is taken from the first, now, while the first stands at the
    // base commit with nothing laid in it: the same base by construction, however
    // the public repository moves meanwhile.
    let copier_dir = target_dir.join(RBVCEX_COPIER_SUBDIR);
    let copier_clone_dir = copier_dir.join(RBVCEX_COPIER_CLONE_SUBDIR);
    let copier_scratch_dir = copier_dir.join(RBVCEX_SCRATCH_SUBDIR);
    let copier_clone = rbvcep_repo::rbvcep_as_str(&copier_clone_dir);
    rbvcel_log::rbvcel_step("Cloning the base again for the copier's build");
    zrbvcex_make_dir(&copier_scratch_dir);
    let code = rbvcer_run::rbvcer_stream("git", &["clone", &clone, &copier_clone], top, &[]);
    if code != 0 {
        crate::rbvcel_fatal!(
            "failed to clone the base for the copier's build (git exited {})",
            code, //
        );
    }
    zrbvcex_git_capture(
        &copier_clone,
        &["remote", "remove", "origin"],
        top,
        "sever the copier's clone",
    );

    // By parcel. The install goes ahead of the clearing, since it refuses a
    // target holding any uncommitted change and a cleared base is all change.
    zrbvcex_install_kits(top, &engine, &clone_dir, &scratch_dir, &kits);
    zrbvcex_clear_base(&clone_dir, top, &kits);
    rbvcel_log::rbvcel_step("Removing what the install laid that the perambulation withholds");
    let gone = zrbvcex_remove_withheld(&clone_dir).unwrap_or_else(|refusal| {
        crate::rbvcel_fatal!(
            "{}",
            refusal, //
        )
    });
    for path in &gone {
        rbvcel_log::rbvcel_line(&format!(
            "removed: {}",
            path, //
        ));
    }
    zrbvcex_lay_paths(top, &head, &beside, &clone_dir, &scratch_dir);
    zrbvcex_name_and_sterilize(top, &clone_dir, &scratch_dir, name);

    rbvcel_log::rbvcel_step("Building the same candidate by the copier");
    zrbvcex_clear_base(&copier_clone_dir, top, &[]);
    zrbvcex_lay_paths(top, &head, &shipped, &copier_clone_dir, &copier_scratch_dir);
    zrbvcex_name_and_sterilize(top, &copier_clone_dir, &copier_scratch_dir, name);

    rbvcel_log::rbvcel_step(concat!(
        "Committing the ",
        crate::rbvgeb_breviary::rbvgeb_regulus_base!(), //
    ));
    zrbvcex_git_capture(
        &clone,
        &["add", "--all"],
        top,
        concat!(
            "stage the ",
            crate::rbvgeb_breviary::rbvgeb_regulus_base!(), //
        ),
    );
    let staged = zrbvcex_staged_reads(&clone, top);
    if let Err(refusal) = zrbvcex_staged_verdict(&staged) {
        crate::rbvcel_fatal!(
            "{}",
            refusal, //
        );
    }

    // The two builds, staged, held against each other. On a difference the
    // copier's clone stays, to be read beside the regulus.
    zrbvcex_git_capture(
        &copier_clone,
        &["add", "--all"],
        top,
        "stage the copier's build",
    );
    let read = |clone: &str| {
        zrbvcex_index_reads(clone, top).unwrap_or_else(|refusal| {
            crate::rbvcel_fatal!(
                "{}",
                refusal, //
            )
        })
    };
    let by_parcel = read(&clone);
    let by_copier = read(&copier_clone);
    if let Err(refusal) = zrbvcex_one_tree_verdict(&by_parcel, &by_copier) {
        crate::rbvcel_fatal!(
            "{}\nthe copier's build stays to be read: {}",
            refusal,
            copier_clone_dir.display(), //
        );
    }
    zrbvcex_remove_dir(&copier_dir);
    rbvcel_log::rbvcel_line(&format!(
        "Both builds are one tree: {}",
        by_parcel.tree, //
    ));

    // Verbatim: git's default cleanup would drop a brief opening on '#', and
    // the prepared text is committed exactly as essai checked it.
    let message = text.unwrap_or(RBVCEX_REGULUS_SUBJECT);
    zrbvcex_git_capture(
        &clone,
        &["commit", "--cleanup=verbatim", "-m", message],
        top,
        concat!(
            "commit the ",
            crate::rbvgeb_breviary::rbvgeb_regulus_base!(), //
        ),
    );

    // One commit. Not a convention — the property that makes the regulus
    // mergeable by construction and provable by inspection.
    let range = match &base_sha {
        Some(base) => format!(
            "{}..HEAD",
            base, //
        ),
        None => "HEAD".to_string(),
    };
    let count =
        rbvcer_run::rbvcer_capture("git", &["-C", &clone, "rev-list", "--count", &range], top);
    if count.code != 0 {
        crate::rbvcel_fatal!(
            "git rev-list failed in the clone:\n{}",
            count.stderr.trim(), //
        );
    }
    if count.stdout.trim() != "1" {
        crate::rbvcel_fatal!(
            "the regulus is {} commits atop the public base, not 1 — refusing to call it a regulus",
            count.stdout.trim(), //
        );
    }

    // Sweep the DELTA, fatally. The object graph the regulus adds atop the
    // base must carry no withheld path. This is the assertion the base
    // inventory is not: the base's already-disclosed history is tolerated,
    // but THIS cut adds nothing withheld, and a leak here is fatal.
    rbvcel_log::rbvcel_step(concat!(
        "Sweeping the ",
        crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
        " delta", //
    ));
    let delta_graph = zrbvcex_graph_paths(
        &clone_dir,
        &[range.as_str()],
        crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE,
    );
    let leaks = rbvcem_perambulation::rbvcem_sweep(&delta_graph);
    if !leaks.is_empty() {
        for path in &leaks {
            rbvcel_log::rbvcel_line(&format!(
                "leak: {}",
                path, //
            ));
        }
        crate::rbvcel_fatal!(
            "the regulus delta adds {} withheld path(s)",
            leaks.len(), //
        );
    }
    rbvcel_log::rbvcel_line(concat!(
        crate::rbvgeb_breviary::rbvgeb_regulus_base_lettrine!(),
        " delta clean: this cut adds no withheld path", //
    ));

    // Zero remotes, asserted as the finished regulus's standing property.
    // The clone was severed above; this proves the sever held and nothing
    // re-wired a remote. With no remote, no bare command in the clone can
    // reach the public target: only a push naming the address outright does,
    // and ostend's three are the only such pushes.
    rbvcel_log::rbvcel_step(concat!(
        "Asserting the ",
        crate::rbvgeb_breviary::rbvgeb_regulus_base!(),
        " holds zero remotes", //
    ));
    let remotes = rbvcer_run::rbvcer_capture("git", &["-C", &clone, "remote"], top);
    if remotes.code != 0 {
        crate::rbvcel_fatal!(
            "failed to read the clone's remotes:\n{}",
            remotes.stderr.trim(), //
        );
    }
    if !remotes.stdout.trim().is_empty() {
        crate::rbvcel_fatal!(
            "the regulus clone carries a remote — the cut must leave zero:\n{}",
            remotes.stdout.trim(), //
        );
    }

    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_line(&format!(
        "{}:  {}",
        crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE_LETTRINE,
        clone_dir.display(), //
    ));
    rbvcel_log::rbvcel_line(&format!(
        "Branch:     {}",
        RBVCEX_REGULUS_BRANCH, //
    ));
    rbvcel_log::rbvcel_line(&format!(
        "Base:       {}",
        base_sha
            .as_deref()
            .unwrap_or("(root commit — the base was empty)"), //
    ));
    rbvcel_log::rbvcel_line("Commits:    1");
    rbvcel_log::rbvcel_line("Remotes:    0 (severed — the cut can reach nothing)");
    rbvcel_log::rbvcel_blank();
    rbvcel_log::rbvcel_success(concat!(
        crate::rbvgeb_breviary::rbvgeb_regulus_base_lettrine!(),
        " expedited — one commit atop the public base, zero remotes, no withheld path in the delta", //
    ));

    clone_dir
}

// ── The two builds ──────────────────────────────────────────

/// One kit a parcel carries: its directory's name beneath the tools directory,
/// and the prefix that name opens with.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct zrbvcex_Kit {
    pub name: String,
    pub prefix: String,
}

/// The kits the parcel carries, derived from the perambulation's own rows: each
/// kit directory a row ships. A row reaching inside one is no kit, and what it
/// withholds there is asked of the matcher path by path.
pub(crate) fn zrbvcex_carried_kits() -> Vec<zrbvcex_Kit> {
    rbvcem_perambulation::RBVCEM_ROWS
        .iter()
        .filter(|(_, disposition)| *disposition == rbvcem_perambulation::rbvcem_Disposition::Ship)
        .filter_map(|(row, _)| {
            let name = row.strip_prefix(RBVCEX_KITS_ROUTE)?.strip_suffix('/')?;
            let prefix = name.strip_suffix(RBVCEX_KIT_CLOSE)?;
            (!name.contains('/')).then(|| zrbvcex_Kit {
                name: name.to_string(),
                prefix: prefix.to_string(),
            })
        })
        .collect()
}

/// The kits' names, joined as a settings file declares them.
fn zrbvcex_kit_list(kits: &[zrbvcex_Kit]) -> String {
    kits.iter()
        .map(|kit| kit.name.as_str())
        .collect::<Vec<&str>>()
        .join(",")
}

/// Whether a repo-relative path stands inside one of `kits`.
pub(crate) fn zrbvcex_is_carried(path: &str, kits: &[zrbvcex_Kit]) -> bool {
    path.strip_prefix(RBVCEX_KITS_ROUTE)
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(kit, _)| kits.iter().any(|carried| carried.name == kit))
}

/// The parcel engine's standing, judged: a binary at its residence, or a refusal
/// naming the door that builds it.
pub(crate) fn zrbvcex_engine_verdict(engine: &Path) -> Result<(), String> {
    if engine.is_file() {
        return Ok(());
    }
    Err(format!(
        "no parcel engine stands at {} — the {} is built by parcel, and the cut never builds the engine; build it, then cut again: {}",
        engine.display(),
        rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        RBVCEX_ENGINE_HEEL, //
    ))
}

/// Form a parcel of `kits` from the commit the maintainer tree stands at and
/// install it into the still-clean clone through the parcel's own bootstrap. The
/// settings file standing for the target is composed here, its project root the
/// clone. Both the parcel and that file are deleted before either act is judged,
/// so neither outlives the cut whatever its verdict. Fatal on a failed act.
fn zrbvcex_install_kits(
    top: &Path,
    engine: &Path,
    clone_dir: &Path,
    scratch_dir: &Path,
    kits: &[zrbvcex_Kit],
) {
    // An empty base carries no tools directory, and the engine resolves it.
    zrbvcex_make_dir(&clone_dir.join(RBVCEX_KITS_ROUTE));
    let kit_list = zrbvcex_kit_list(kits);
    let clone = rbvcep_repo::rbvcep_as_str(clone_dir);
    let settings_path = scratch_dir.join(RBVCEX_PARCEL_SETTINGS);
    let mut settings = String::new();
    for (key, value) in [
        ("BURC_ENDONYM", rbvgeb_breviary::RBVGEB_REGULUS_BASE),
        ("BURC_MANAGED_KITS", kit_list.as_str()),
        ("BURC_TOOLS_DIR", RBVCEX_KITS_ROUTE),
        ("BURC_PROJECT_ROOT", clone.as_str()),
    ] {
        settings.push_str(&format!(
            "{}={}\n",
            key,
            value, //
        ));
    }
    std::fs::write(&settings_path, settings).unwrap_or_else(|e| {
        crate::rbvcel_fatal!(
            "failed to write the parcel's settings file {}: {}",
            settings_path.display(),
            e, //
        )
    });

    let forge = rbvcep_repo::rbvcep_as_str(&top.join(RBVCEX_BURC_PATH));
    let settings_file = rbvcep_repo::rbvcep_as_str(&settings_path);
    let parcel_dir = scratch_dir.join(RBVCEX_PARCEL_SUBDIR);
    zrbvcex_make_dir(&parcel_dir);
    let parcel = rbvcep_repo::rbvcep_as_str(&parcel_dir);
    let named: Vec<String> = kits
        .iter()
        .map(|kit| {
            format!(
                "{}={}",
                kit.name,
                kit.prefix, //
            )
        })
        .collect();
    let mut args: Vec<&str> = vec![
        RBVCEX_ENGINE_FORM,
        "--forge",
        &forge,
        "--burc",
        &settings_file,
        "--into",
        &parcel, //
    ];
    for kit in &named {
        args.extend(["--kit", kit.as_str()]);
    }
    args.extend(["--slash", RBVCEX_WEAR_SLASH, "--hooks", RBVCEX_WEAR_HOOK]);

    rbvcel_log::rbvcel_step(&format!(
        "Forming a parcel of {}",
        kit_list, //
    ));
    let formed = rbvcer_run::rbvcer_stream(engine, &args, top, &[]);
    let installed = (formed == 0).then(|| {
        rbvcel_log::rbvcel_step("Installing the parcel into the clone");
        let bootstrap = rbvcep_repo::rbvcep_as_str(&parcel_dir.join(RBVCEX_PARCEL_INSTALL));
        rbvcer_run::rbvcer_stream("bash", &[&bootstrap, &settings_file], top, &[])
    });
    zrbvcex_remove_dir(&parcel_dir);
    std::fs::remove_file(&settings_path).unwrap_or_else(|e| {
        crate::rbvcel_fatal!(
            "failed to delete the parcel's settings file {}: {}",
            settings_path.display(),
            e, //
        )
    });
    match installed {
        Some(0) => {}
        Some(code) => crate::rbvcel_fatal!(
            "the parcel would not install into {} (exit {})",
            clone_dir.display(),
            code, //
        ),
        None => crate::rbvcel_fatal!(
            "the parcel engine would not form a parcel of {} (exit {})",
            kit_list,
            formed, //
        ),
    }
}

/// Remove from a clone's working tree every file the perambulation withholds,
/// and every directory left holding nothing. What an install lays that never
/// ships leaves here, ahead of any staging: a withheld file inside a carried kit,
/// the install's own record, and the empty command directory it makes. The
/// matcher is asked of each file, so no second list of withheld paths stands.
/// Returns the files removed, or a refusal naming a file no row judges.
pub(crate) fn zrbvcex_remove_withheld(clone_dir: &Path) -> Result<Vec<String>, String> {
    let mut gone = Vec::new();
    zrbvcex_remove_beneath(clone_dir, "", &mut gone)?;
    gone.sort();
    Ok(gone)
}

/// One directory of that removal, `rel` its repo-relative path with a trailing
/// slash, or empty at the root. Answers whether it now holds nothing.
fn zrbvcex_remove_beneath(dir: &Path, rel: &str, gone: &mut Vec<String>) -> Result<bool, String> {
    let fault = |path: &Path, e: std::io::Error| {
        format!(
            "failed to clear withheld files at {}: {}",
            path.display(),
            e, //
        )
    };
    let mut holds_nothing = true;
    for entry in std::fs::read_dir(dir).map_err(|e| fault(dir, e))? {
        let entry = entry.map_err(|e| fault(dir, e))?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_str().ok_or_else(|| {
            format!(
                "a file laid in the clone has no UTF-8 name: {}",
                path.display(), //
            )
        })?;
        if rel.is_empty() && name == RBVCEX_GIT_SUBDIR {
            holds_nothing = false;
            continue;
        }
        let here = format!(
            "{}{}",
            rel,
            name, //
        );
        if entry.file_type().map_err(|e| fault(&path, e))?.is_dir() {
            let beneath = format!(
                "{}/",
                here, //
            );
            if zrbvcex_remove_beneath(&path, &beneath, gone)? {
                std::fs::remove_dir(&path).map_err(|e| fault(&path, e))?;
            } else {
                holds_nothing = false;
            }
            continue;
        }
        match rbvcem_perambulation::rbvcem_judge(&here) {
            Some((rbvcem_perambulation::rbvcem_Disposition::Ship, _)) => holds_nothing = false,
            Some((rbvcem_perambulation::rbvcem_Disposition::Withhold, _)) => {
                std::fs::remove_file(&path).map_err(|e| fault(&path, e))?;
                gone.push(here);
            }
            None => {
                return Err(format!(
                    "the install laid a path the perambulation has not judged: {}",
                    here, //
                ));
            }
        }
    }
    Ok(holds_nothing)
}

/// Clear the base's files from a clone, sparing the kits an install has already
/// laid there: the install replaced each of those directories whole.
///
/// Removed rather than overwritten. A path the previous olympiad shipped
/// and this one withholds must LEAVE the tree; materializing on top of the
/// base would let it persist forever, unnoticed, because nothing would
/// ever name it again.
fn zrbvcex_clear_base(clone_dir: &Path, top: &Path, spared: &[zrbvcex_Kit]) {
    rbvcel_log::rbvcel_step("Clearing the base tree");
    let clone = rbvcep_repo::rbvcep_as_str(clone_dir);
    let base_files = rbvcer_run::rbvcer_capture("git", &["-C", &clone, "ls-files"], top);
    if base_files.code != 0 {
        crate::rbvcel_fatal!(
            "git ls-files failed in the clone:\n{}",
            base_files.stderr.trim(), //
        );
    }
    for file in base_files.stdout.lines() {
        let file = file.trim();
        if file.is_empty() || zrbvcex_is_carried(file, spared) {
            continue;
        }
        let path = clone_dir.join(file);
        match std::fs::remove_file(&path) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => crate::rbvcel_fatal!(
                "failed to clear {}: {}",
                path.display(),
                e, //
            ),
        }
    }
}

/// Lay `paths` in a clone from the committed bytes of `head`. Fatal on failure.
fn zrbvcex_lay_paths(
    top: &Path,
    head: &str,
    paths: &[String],
    clone_dir: &Path,
    scratch_dir: &Path,
) {
    // git archive, not a per-path copy: it reads the committed bytes of the
    // named commit and preserves the mode bits. A shipped tree of several
    // hundred scripts that arrived without their executable bit would be a
    // regulus that cannot run. The pathspec is handed as arguments — git
    // archive takes no pathspec file, and a shell relay would split any path
    // that carried a space.
    rbvcel_log::rbvcel_step(&format!(
        "Materializing the shipped paths from {}",
        head, //
    ));
    let clone = rbvcep_repo::rbvcep_as_str(clone_dir);
    let archive_path = scratch_dir.join("shipped.tar");
    let archive = rbvcep_repo::rbvcep_as_str(&archive_path);
    let mut archive_args: Vec<&str> = vec!["archive", "--format=tar", "-o", &archive, head, "--"];
    for path in paths {
        archive_args.push(path.as_str());
    }
    let got = rbvcer_run::rbvcer_capture("git", &archive_args, top);
    if got.code != 0 {
        crate::rbvcel_fatal!(
            "failed to archive the shipped paths from {}:\n{}",
            head,
            got.stderr.trim(), //
        );
    }
    let got = rbvcer_run::rbvcer_capture("tar", &["-x", "-f", &archive, "-C", &clone], top);
    if got.code != 0 {
        crate::rbvcel_fatal!(
            "failed to materialize the shipped paths into the clone:\n{}",
            got.stderr.trim(), //
        );
    }
}

/// Write the public name into a clone's kit, then run that clone's own sterilize
/// over it, its scratch directory the temp root. Fatal on failure.
fn zrbvcex_name_and_sterilize(top: &Path, clone_dir: &Path, scratch_dir: &Path, name: &str) {
    rbvcel_log::rbvcel_step(&format!(
        "Writing the {} public name {} into the kit",
        rbvgeb_breviary::RBVGEB_OLYMPIAD_POSSESSIVE,
        name, //
    ));
    zrbvcex_write_name(clone_dir, name);

    // The clone runs ITS OWN copy — a process cannot regenerate from
    // lustrated values unless its modules are the lustrated modules (see
    // rblm_sterilize.sh). Its dispatch values are provided explicitly: the
    // hierophant's stream() scrubs the inherited BURD_ state, and the script
    // needs exactly five values —
    // a temp root (this build's scratch), the clone's own BUK utility modules, the
    // RELATIVE tabtarget dir it regenerates the context from, the regulus's
    // config regime, and the moorings directory that regime stands in. They cross as a dispatch file, the kit refusing a dispatch name
    // that arrives exported; the subprocess is handed the pointer naming that
    // file and the kit directory, the two hand-offs a coordinator takes.
    rbvcel_log::rbvcel_step("Lustrating and regenerating in the clone");
    let sterilize = clone_dir.join(RBVCEX_STERILIZE_PATH);
    if !sterilize.is_file() {
        crate::rbvcel_fatal!(
            "the materialized regulus carries no sterilize script — the perambulation must ship {}",
            RBVCEX_STERILIZE_PATH, //
        );
    }
    let sterilize = rbvcep_repo::rbvcep_as_str(&sterilize);
    let scratch = rbvcep_repo::rbvcep_as_str(scratch_dir);
    let utilities_dir = rbvcep_repo::rbvcep_as_str(&clone_dir.join(RBVCEX_BUK_SUBDIR));
    let burc = rbvcep_repo::rbvcep_as_str(&clone_dir.join(RBVCEX_BURC_PATH));
    let moorings = std::path::Path::new(RBVCEX_BURC_PATH)
        .parent()
        .and_then(|p| p.to_str())
        .unwrap_or_else(|| {
            crate::rbvcel_fatal!(
                "the config regime path names no directory: {}",
                RBVCEX_BURC_PATH, //
            )
        });
    let burd_path = scratch_dir.join(RBVCEX_BURD_FILE);
    let mut burd = String::new();
    for (name, value) in [
        ("BURD_TEMP_DIR", scratch.as_str()),
        ("BURD_BUK_DIR", utilities_dir.as_str()),
        ("BURD_TABTARGET_DIR", RBVCCD_TT_SUBDIR),
        ("BURD_REGIME_FILE", burc.as_str()),
        ("BURD_MOORINGS_DIR", moorings),
    ] {
        if value.contains(['"', '\\', '$', '`', '\n']) {
            crate::rbvcel_fatal!(
                "the sterilize dispatch value {} cannot stand on a dispatch file line: {}",
                name,
                value, //
            );
        }
        burd.push_str(&format!(
            "{}=\"{}\"\n",
            name,
            value, //
        ));
    }
    std::fs::write(&burd_path, burd).unwrap_or_else(|e| {
        crate::rbvcel_fatal!(
            "failed to write the sterilize dispatch file {}: {}",
            burd_path.display(),
            e, //
        )
    });
    let burd_file = rbvcep_repo::rbvcep_as_str(&burd_path);
    let code = rbvcer_run::rbvcer_stream(
        "bash",
        &[&sterilize],
        top,
        &[
            ("BURD_BURD_FILE", &burd_file),
            ("BURD_BUK_DIR", &utilities_dir),
        ],
    );
    if code != 0 {
        crate::rbvcel_fatal!(
            "sterilization failed in the clone (exit {})",
            code, //
        );
    }
}

/// A clone's index as staged: the tree it writes, and each path's mode and blob.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct zrbvcex_Index {
    pub tree: String,
    pub paths: BTreeMap<String, (String, String)>,
}

/// Read a clone's staged index, or say which git read failed.
pub(crate) fn zrbvcex_index_reads(clone: &str, cwd: &Path) -> Result<zrbvcex_Index, String> {
    let read = |args: &[&str]| {
        let mut full = vec!["-C", clone];
        full.extend_from_slice(args);
        let got = rbvcer_run::rbvcer_capture("git", &full, cwd);
        match got.code {
            0 => Ok(got.stdout),
            code => Err(format!(
                "failed to read the staged tree of {} (git {} exited {}):\n{}",
                clone,
                args[0],
                code,
                got.stderr.trim(), //
            )),
        }
    };
    let tree = read(&["write-tree"])?.trim().to_string();
    let mut paths = BTreeMap::new();
    // Each entry is "<mode> <blob> <stage>", a tab, then the path.
    for entry in read(&["ls-files", "--stage", "-z"])?.split_terminator('\0') {
        let fields = entry.split_once('\t').and_then(|(held, path)| {
            let mut held = held.split(' ');
            Some((path, held.next()?, held.next()?))
        });
        let (path, mode, blob) = fields.ok_or_else(|| {
            format!(
                "cannot read a staged entry of {}: {}",
                clone,
                entry, //
            )
        })?;
        paths.insert(path.to_string(), (mode.to_string(), blob.to_string()));
    }
    Ok(zrbvcex_Index { tree, paths })
}

/// The two builds held against each other, pure: one git tree passes, and
/// anything else refuses naming each path that differs and how.
pub(crate) fn zrbvcex_one_tree_verdict(
    by_parcel: &zrbvcex_Index,
    by_copier: &zrbvcex_Index,
) -> Result<(), String> {
    if by_parcel.tree == by_copier.tree {
        return Ok(());
    }
    let every: BTreeSet<&String> = by_parcel
        .paths
        .keys()
        .chain(by_copier.paths.keys())
        .collect();
    let differing: Vec<String> = every
        .into_iter()
        .filter_map(|path| {
            let how = match (by_parcel.paths.get(path), by_copier.paths.get(path)) {
                (Some(_), None) => "stands in the parcel's build alone".to_string(),
                (None, Some(_)) => "stands in the copier's build alone".to_string(),
                (Some((mode, blob)), Some((other_mode, other_blob))) => {
                    let mut how = Vec::new();
                    if blob != other_blob {
                        how.push("differs in content".to_string());
                    }
                    if mode != other_mode {
                        how.push(format!(
                            "differs in mode, {} by parcel and {} by the copier",
                            mode,
                            other_mode, //
                        ));
                    }
                    how.join("; ")
                }
                (None, None) => String::new(),
            };
            (!how.is_empty()).then(|| {
                format!(
                    "{}: {}",
                    path,
                    how, //
                )
            })
        })
        .collect();
    Err(format!(
        "the two builds are not one tree (by parcel {}, by the copier {}): {} path(s) differ\n{}",
        by_parcel.tree,
        by_copier.tree,
        differing.len(),
        differing.join("\n"), //
    ))
}

// ── Helpers ─────────────────────────────────────────────────

/// Make a directory and every one above it. Fatal on failure.
fn zrbvcex_make_dir(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap_or_else(|e| {
        crate::rbvcel_fatal!(
            "failed to create {}: {}",
            dir.display(),
            e, //
        )
    });
}

/// Delete a directory the cut itself made, whole. Fatal on failure.
fn zrbvcex_remove_dir(dir: &Path) {
    std::fs::remove_dir_all(dir).unwrap_or_else(|e| {
        crate::rbvcel_fatal!(
            "failed to delete {}: {}",
            dir.display(),
            e, //
        )
    });
}

/// The live tracked set, from git, never from a list. The perambulation is
/// judged against what the repository actually carries at this commit; any
/// other source of truth is a second copy waiting to drift.
fn zrbvcex_tracked(top: &Path) -> Vec<String> {
    let got = rbvcer_run::rbvcer_capture("git", &["ls-files"], top);
    if got.code != 0 {
        crate::rbvcel_fatal!(
            "git ls-files failed:\n{}",
            got.stderr.trim(), //
        );
    }
    let tracked: Vec<String> = got
        .stdout
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.to_string())
        .collect();
    if tracked.is_empty() {
        crate::rbvcel_fatal!("no tracked paths — the perambulation has nothing to judge");
    }
    tracked
}

/// Walk an object-graph range in the clone and return the PATH of every file
/// reachable in it. rev-list --objects emits "SHA path" for anything with a path
/// and a bare SHA for commits; the bare lines are dropped. Fed --all it reads the
/// whole graph (the base inventory); fed {base}..HEAD it reads only what the
/// regulus added — precisely the reading that would have caught the 292 MiB
/// regulus, whose face was clean and whose history was not.
///
/// Files only: the object-type filter drops every folder entry before a path is
/// judged. The perambulation judges files, and a folder on the way down to a
/// shipped subtree inside a withheld tree, such as the floor crate under the
/// withheld kennel kit, is no leak: shipping the subtree discloses its folder
/// names by construction, and every withheld file beneath any folder is still a
/// file the sweep reads. The filter needs git 2.32 or newer.
fn zrbvcex_graph_paths(clone_dir: &Path, range: &[&str], label: &str) -> Vec<String> {
    let clone = rbvcep_repo::rbvcep_as_str(clone_dir);
    let mut args: Vec<&str> = vec![
        "-C",
        &clone,
        "rev-list",
        "--objects",
        "--filter=object:type=blob", //
    ];
    args.extend_from_slice(range);
    let got = rbvcer_run::rbvcer_capture("git", &args, clone_dir);
    if got.code != 0 {
        crate::rbvcel_fatal!(
            "failed to walk the object graph of {} ({}):\n{}",
            clone_dir.display(),
            label,
            got.stderr.trim(), //
        );
    }
    got.stdout
        .lines()
        .filter_map(|line| line.split_once(' ').map(|(_, path)| path))
        .filter(|path| !path.is_empty())
        .map(|path| path.to_string())
        .collect()
}

/// The base inventory, pure: each withheld path of the base's object graph
/// once, in the graph's order. The graph lists a path once for every stored
/// version of its file, so the sweep's own list repeats one; the delta's fatal
/// sweep reads that list whole.
pub(crate) fn zrbvcex_base_inventory(base_graph: &[String]) -> Vec<String> {
    let mut inventory: Vec<String> = Vec::new();
    for path in rbvcem_perambulation::rbvcem_sweep(base_graph) {
        if !inventory.contains(&path) {
            inventory.push(path);
        }
    }
    inventory
}

/// The staged reading: git diff --cached --quiet in the clone, whose exit
/// says whether the index differs from the base. On an empty base, the
/// unborn branch, git judges the index against the empty tree, so the one
/// reading serves both bases.
pub(crate) fn zrbvcex_staged_reads(clone: &str, cwd: &Path) -> rbvcer_run::rbvcer_Captured {
    rbvcer_run::rbvcer_capture("git", &["-C", clone, "diff", "--cached", "--quiet"], cwd)
}

/// The staged verdict, pure: a change against the base passes; an index equal
/// to the base refuses in plain words ahead of the commit, which would
/// otherwise die inside git's own; any other exit refuses as a failed read.
pub(crate) fn zrbvcex_staged_verdict(staged: &rbvcer_run::rbvcer_Captured) -> Result<(), String> {
    match staged.code {
        1 => Ok(()),
        0 => Err(format!(
            "the candidate carries no change against the base, so the {} would commit nothing — land a change on the committed tree before cutting again",
            rbvgeb_breviary::RBVGEB_REGULUS_BASE, //
        )),
        code => Err(format!(
            "failed to read the staged change against the base (git exited {}):\n{}",
            code,
            staged.stderr.trim(), //
        )),
    }
}

/// git -C <clone> <args>, captured, fatal on non-zero with the act named.
fn zrbvcex_git_capture(clone: &str, args: &[&str], top: &Path, act: &str) {
    let mut full = vec!["-C", clone];
    full.extend_from_slice(args);
    let got = rbvcer_run::rbvcer_capture("git", &full, top);
    if got.code != 0 {
        crate::rbvcel_fatal!(
            "failed to {} (git exited {}):\n{}",
            act,
            got.code,
            got.stderr.trim(), //
        );
    }
}

/// Assert an anonymous read of the elected world's narthex 404s — the single
/// privacy gate shared by docimasy's own narthex gate (RBSHD step 1a) and
/// ostend's re-assertion of the ground (RBSHO step 2): a private GitHub
/// repository 404s to an unauthenticated request, so anything else means the
/// narthex is public or misnamed. Fatal otherwise.
pub fn rbvcex_assert_narthex_private(top: &Path, world: rbvcew_world::rbvcew_World) {
    let narthex_https = rbvcew_world::rbvcew_bundle(world).narthex_https;
    let status = rbvcer_run::rbvcer_capture(
        "curl",
        &["-s", "-o", "/dev/null", "-w", "%{http_code}", narthex_https],
        top,
    );
    if status.code != 0 {
        crate::rbvcel_fatal!(
            "anonymous read of the narthex failed to execute (curl exited {})",
            status.code, //
        );
    }
    if status.stdout.trim() != RBVCEX_NARTHEX_PRIVATE_STATUS {
        crate::rbvcel_fatal!(
            "anonymous read of the narthex ({}) returned HTTP {}, not {} — the narthex is public or misnamed",
            narthex_https, status.stdout.trim(), RBVCEX_NARTHEX_PRIVATE_STATUS, //
        );
    }
    rbvcel_log::rbvcel_line(concat!(
        crate::rbvgeb_breviary::rbvgeb_narthex_base!(),
        " reads anonymous-404: private (or absent), never public", //
    ));
}

// ── The freshness matcher ───────────────────────────────────

/// Assert that a scratch re-cut of the maintainer tree's shipped bytes, right
/// now, is tree-equal to the standing regulus — the ONE freshness matcher
/// shared by the docimasy and the ostend (RBSHD step 2, RBSHO step 2, RBSHC
/// "The cut, and the single matcher": cohobations and the reveal are decoupled in
/// time, so freshness is asserted, never presumed).
///
/// Reuses `cut` itself as the matcher — a second, independent freshness check
/// would be exactly the second matcher the single-matcher rule forbids. The
/// scratch cut lands at a FIXED sibling location distinct from the standing
/// regulus's own (the bundle's freshness_dirname), so this can never collide with,
/// or dispose of, the regulus it is comparing against; it is disposed by
/// the same seposition rename discipline as every other sibling artifact,
/// win or lose.
///
/// The elected world threads into the re-cut and never defaults: a practice
/// re-cut against the real base would pass by coincidence of trees and prove
/// nothing. The re-cut carries the public name the standing regulus carries, read
/// off its commit: the name is the one thing the maintainer tree does not hold.
///
/// Fatal on drift, naming the standing remedy: the cycle returns to essai,
/// never forward.
pub fn rbvcex_assert_fresh(
    top: &Path,
    parent: &Path,
    regulus_clone: &Path,
    world: rbvcew_world::rbvcew_World,
) {
    let freshness_dirname = rbvcew_world::rbvcew_bundle(world).freshness_dirname;
    let freshness_parent = parent.join(freshness_dirname);
    rbvcep_repo::rbvcep_guard_disposable(&freshness_parent, freshness_dirname, top);
    if !rbvcep_repo::rbvcep_sepose(&freshness_parent, top) {
        rbvcel_log::rbvcel_line(concat!(
            "no prior freshness scratch to ",
            crate::rbvgeb_breviary::rbvgeb_sepose_base!(), //
        ));
    }

    rbvcel_log::rbvcel_step(
        "Scratch re-cutting the maintainer tree's shipped bytes to assert freshness",
    );
    let name = rbvcex_standing_name(regulus_clone, top);
    let scratch_clone = rbvcex_cut(top, &freshness_parent, world, &name, None);

    let standing_tree = rbvcep_repo::rbvcep_tree_hash(regulus_clone, top);
    let scratch_tree = rbvcep_repo::rbvcep_tree_hash(&scratch_clone, top);

    rbvcel_log::rbvcel_step("Disposing the freshness scratch");
    rbvcep_repo::rbvcep_sepose(&freshness_parent, top);

    if standing_tree != scratch_tree {
        crate::rbvcel_fatal!(
            "regulus freshness drift: a re-cut of the maintainer tree's shipped bytes now (tree {}) does not match the standing regulus (tree {}) — the cycle returns to essai, never forward",
            scratch_tree, standing_tree, //
        );
    }
    rbvcel_log::rbvcel_line(&format!(
        "{} fresh: re-cut tree {} matches the standing {}",
        crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE,
        standing_tree,
        crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE, //
    ));
}
