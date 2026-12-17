// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// Author: Brad Hyslop <bhyslop@scaleinvariant.org>
//
// RBVTCD — docimasy's narthex gate (RBSHD step 1) and the split of every
// printed command. The freshness predicate admits an empty narthex and the
// refs this cut's own reading leaves — its preview, its base and its pull
// request — and refuses an earlier cut's branch or pull request head and any
// other ref. The not-fresh refusal carries the procedure's narthex steps in
// the palaestra alone — the console recreate sentence naming the practice
// narthex and the read proving it empty — while the agora's refusal carries
// none of them. Every printed command splits into lines of at most 72
// characters that the shell reads back as the command unsplit. The expected
// lines are the procedure's own, spelled here as the independent oracle.
//
// Docimasy's two pushes into the narthex (RBSHD step 3): in both worlds each
// goes from the regulus to the bundle's narthex URL alone, never its base URL,
// naming one refspec and no flag. Run over a scratch bare narthex and a
// severed candidate, ostend's scratch, each push is made on yes and not made
// on any other answer, the scratch base receives nothing, and the candidate
// keeps no remote and no upstream. Every git call the hurdle makes runs with a
// scratch global, no system config and the file protocol alone.

use std::path::{
    Path,
    PathBuf, //
};

use crate::rbvccd_docimasy::{
    zrbvccd_base_refspec,
    zrbvccd_narthex_fresh,
    zrbvccd_narthex_refusal,
    zrbvccd_preview_refspec,
    zrbvccd_prompted_push,
    zrbvccd_push_args, //
};
use crate::rbvcel_log::{
    rbvcel_command_block,
    RBVCEL_COMMAND_WIDTH, //
};
use crate::rbvcew_world::{
    rbvcew_Bundle,
    rbvcew_World,
    RBVCEW_AGORA,
    RBVCEW_PALAESTRA, //
};
use crate::rbvcex_expede::RBVCEX_REGULUS_BRANCH;
use crate::rbvtco_ostend::{
    zrbvtco_Scratch,
    zrbvtco_scratch, //
};

/// The practice narthex, as the console shows it.
const ZRBVTCD_NARTHEX_SLUG: &str = "bhyslop/recipebottle-picadero-practice";

/// The console delete sentence the procedure gives the practice narthex,
/// the governed word cited rather than spelled.
fn zrbvtcd_console() -> String {
    format!(
        "At the GitHub console, by hand, delete the practice {} {} at the foot of its settings page:",
        crate::rbvgeb_breviary::RBVGEB_NARTHEX_BASE,
        ZRBVTCD_NARTHEX_SLUG, //
    )
}

/// The console create sentence that follows the delete link, the same words
/// in the essai's stand-in steps.
const ZRBVTCD_CREATE_SENTENCE: &str = "Then create it again, private and empty, with no README, ignore file or license, from this page, which fills in the owner, the name and Private; look that Private is selected before you create it:";

/// The practice narthex's settings page, whose foot carries the delete.
const ZRBVTCD_NARTHEX_SETTINGS: &str =
    "https://github.com/bhyslop/recipebottle-picadero-practice/settings";

/// The practice narthex's new-repository form, owner, name and private filled.
const ZRBVTCD_NARTHEX_NEW: &str =
    "https://github.com/new?owner=bhyslop&name=recipebottle-picadero-practice&visibility=private";

/// The console steps' lines in order: the delete sentence, its link alone on a
/// line at the first column, the create sentence and its link the same way.
pub(crate) fn zrbvtcd_assert_console_lines(
    case: &str,
    text: &str,
    delete: &str,
    settings: &str,
    new: &str,
) {
    let lines: Vec<&str> = text.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.ends_with(delete))
        .unwrap_or_else(|| panic!("{}: no line ends on '{}':\n{}", case, delete, text));
    let expected = [settings, ZRBVTCD_CREATE_SENTENCE, new];
    for (i, want) in expected.iter().enumerate() {
        assert_eq!(
            lines.get(at + 1 + i).copied(),
            Some(*want),
            "{}: line {} after the delete sentence is not '{}':\n{}",
            case,
            i + 1,
            want,
            text, //
        );
    }
}

/// The read proving the recreated narthex empty.
const ZRBVTCD_EMPTY_READ: &str =
    "git ls-remote git@github.com:bhyslop/recipebottle-picadero-practice.git";

const ZRBVTCD_TIP: &str = "1111111111111111111111111111111111111111";
const ZRBVTCD_OTHER: &str = "2222222222222222222222222222222222222222";

fn zrbvtcd_ref(sha: &str, name: &str) -> (String, String) {
    (sha.to_string(), name.to_string())
}

fn zrbvtcd_regulus_ref() -> String {
    format!(
        "refs/heads/{}",
        RBVCEX_REGULUS_BRANCH, //
    )
}

/// A printed block read back as the shell reads it: each backslash-newline
/// removed, and the whitespace left between words closed to one space. Shared
/// with the essai's hurdles, whose seed steps print split.
pub(crate) fn zrbvtcd_unsplit(block: &str) -> String {
    block
        .replace("\\\n", "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Every line of a printed block stands within the width, indent counted.
pub(crate) fn zrbvtcd_assert_narrow(block: &str) {
    for line in block.lines() {
        assert!(
            line.chars().count() <= RBVCEL_COMMAND_WIDTH,
            "a printed line is wider than {}: '{}'",
            RBVCEL_COMMAND_WIDTH,
            line, //
        );
    }
}

const ZRBVTCD_BASE: &str = "3333333333333333333333333333333333333333";

fn zrbvtcd_pull(number: u32, leaf: &str) -> String {
    format!(
        "refs/pull/{}/{}",
        number,
        leaf, //
    )
}

/// An empty narthex, this cut's own preview, its base and its pull request,
/// merged or not, are fresh.
#[test]
fn rbvtcd_narthex_freshness_admits_this_cuts_reading() {
    let own = zrbvtcd_regulus_ref();
    let base = Some(ZRBVTCD_BASE);
    let main = "refs/heads/main";
    assert!(zrbvccd_narthex_fresh(&[], ZRBVTCD_TIP, base));
    assert!(zrbvccd_narthex_fresh(
        &[zrbvtcd_ref(ZRBVTCD_TIP, &own)],
        ZRBVTCD_TIP,
        base
    ));
    assert!(zrbvccd_narthex_fresh(
        &[
            zrbvtcd_ref(ZRBVTCD_BASE, main),
            zrbvtcd_ref(ZRBVTCD_TIP, &own)
        ],
        ZRBVTCD_TIP,
        base
    ));
    assert!(zrbvccd_narthex_fresh(
        &[
            zrbvtcd_ref(ZRBVTCD_BASE, main),
            zrbvtcd_ref(ZRBVTCD_TIP, &own),
            zrbvtcd_ref(ZRBVTCD_TIP, &zrbvtcd_pull(1, "head")),
            zrbvtcd_ref(ZRBVTCD_OTHER, &zrbvtcd_pull(1, "merge")),
        ],
        ZRBVTCD_TIP,
        base
    ));
    // Merged: main stands at the merge commit, beside the pull head at the tip.
    assert!(zrbvccd_narthex_fresh(
        &[
            zrbvtcd_ref(ZRBVTCD_OTHER, main),
            zrbvtcd_ref(ZRBVTCD_TIP, &own),
            zrbvtcd_ref(ZRBVTCD_TIP, &zrbvtcd_pull(7, "head")),
        ],
        ZRBVTCD_TIP,
        base
    ));
}

/// An earlier cut's branch, an earlier cut's pull request head, a main away
/// from the base with no pull head at the tip, and any other ref refuse.
#[test]
fn rbvtcd_narthex_freshness_refuses_an_earlier_cut() {
    let own = zrbvtcd_regulus_ref();
    let base = Some(ZRBVTCD_BASE);
    let main = "refs/heads/main";
    // An earlier cut's branch.
    assert!(!zrbvccd_narthex_fresh(
        &[zrbvtcd_ref(ZRBVTCD_OTHER, &own)],
        ZRBVTCD_TIP,
        base
    ));
    // An earlier cut's pull request head, beside this cut's own preview.
    assert!(!zrbvccd_narthex_fresh(
        &[
            zrbvtcd_ref(ZRBVTCD_BASE, main),
            zrbvtcd_ref(ZRBVTCD_TIP, &own),
            zrbvtcd_ref(ZRBVTCD_OTHER, &zrbvtcd_pull(1, "head")),
        ],
        ZRBVTCD_TIP,
        base
    ));
    // An earlier cut's merged reading: main moved, its pull head elsewhere.
    assert!(!zrbvccd_narthex_fresh(
        &[
            zrbvtcd_ref(ZRBVTCD_TIP, main),
            zrbvtcd_ref(ZRBVTCD_OTHER, &zrbvtcd_pull(1, "head")),
        ],
        ZRBVTCD_TIP,
        base
    ));
    // Main away from the base with no pull head at the tip.
    assert!(!zrbvccd_narthex_fresh(
        &[
            zrbvtcd_ref(ZRBVTCD_TIP, main),
            zrbvtcd_ref(ZRBVTCD_TIP, &own)
        ],
        ZRBVTCD_TIP,
        base
    ));
    // A root regulus has no base for main to stand at.
    assert!(!zrbvccd_narthex_fresh(
        &[zrbvtcd_ref(ZRBVTCD_BASE, main)],
        ZRBVTCD_TIP,
        None
    ));
    // Any other ref.
    for stray in [
        "refs/heads/other",
        "refs/tags/v1",
        "refs/pull/x/head",
        "refs/pull//merge",
    ] {
        assert!(
            !zrbvccd_narthex_fresh(
                &[
                    zrbvtcd_ref(ZRBVTCD_TIP, &own),
                    zrbvtcd_ref(ZRBVTCD_TIP, stray)
                ],
                ZRBVTCD_TIP,
                base
            ),
            "a stray '{}' must refuse",
            stray, //
        );
    }
}

/// A printed command splits into lines no wider than the width, between words
/// and inside a word too long for a line, and the shell reads the block back
/// as the words unsplit, each its own argument.
#[test]
fn rbvtcd_printed_command_splits_within_the_width_and_reads_back_whole() {
    let long_path = format!(
        "/home/somebody/{}/practice-cut/candidate",
        "a-practice-home-of-some-length-".repeat(4), //
    );
    let refspec = format!(
        "{}:refs/heads/main",
        ZRBVTCD_BASE, //
    );
    let cases: Vec<Vec<&str>> = vec![
        vec!["git", "ls-remote"],
        vec![
            "git",
            "-C",
            &long_path,
            "push",
            "git@github.com:bhyslop/recipebottle-picadero-practice.git",
            &refspec,
        ],
        vec![
            "git",
            "push",
            "git@github.com:bhyslop/recipebottle-grandstand-practice.git",
            "main:POSTULANT_LOCAL",
        ],
    ];
    for words in &cases {
        let block = rbvcel_command_block(words);
        zrbvtcd_assert_narrow(&block);
        assert_eq!(zrbvtcd_unsplit(&block), words.join(" "));
        let script = format!(
            "printf '%s\\n' {}",
            block.trim_start(), //
        );
        let out = crate::rbvcer_run::rbvcer_capture(
            "bash",
            &["-c", &script],
            Path::new(env!("CARGO_MANIFEST_DIR")),
        );
        assert_eq!(out.code, 0, "bash refused the block:\n{}", block);
        let read: Vec<String> = out.stdout.lines().map(|l| l.to_string()).collect();
        assert_eq!(
            read,
            words.iter().map(|w| w.to_string()).collect::<Vec<_>>(),
            "the shell read the block apart from its words:\n{}",
            block, //
        );
    }
}

/// The practice refusal names the narthex, its console sentence and the empty
/// read beside the ref listing; the agora refusal carries none of the three.
#[test]
fn rbvtcd_practice_refusal_prints_the_narthex_steps_and_agora_does_not() {
    let refs = vec![zrbvtcd_ref(ZRBVTCD_OTHER, &zrbvtcd_regulus_ref())];
    let listing = format!(
        "  {} {}",
        ZRBVTCD_OTHER,
        zrbvtcd_regulus_ref(), //
    );

    let console = zrbvtcd_console();
    let practice = zrbvccd_narthex_refusal(&refs, rbvcew_World::Palaestra);
    let read_back = zrbvtcd_unsplit(&practice);
    assert!(
        read_back.contains(ZRBVTCD_EMPTY_READ),
        "the practice refusal lacks '{}':\n{}",
        ZRBVTCD_EMPTY_READ,
        practice, //
    );
    for needle in [ZRBVTCD_NARTHEX_SLUG, console.as_str(), listing.as_str()] {
        assert!(
            practice.contains(needle),
            "the practice refusal lacks '{}':\n{}",
            needle,
            practice, //
        );
    }
    zrbvtcd_assert_console_lines(
        "practice refusal",
        &practice,
        &console,
        ZRBVTCD_NARTHEX_SETTINGS,
        ZRBVTCD_NARTHEX_NEW, //
    );

    let agora = zrbvccd_narthex_refusal(&refs, rbvcew_World::Agora);
    assert!(
        agora.contains(&listing),
        "the real-world refusal lost its ref listing:\n{}",
        agora, //
    );
    for needle in [
        ZRBVTCD_NARTHEX_SLUG,
        console.as_str(),
        ZRBVTCD_EMPTY_READ,
        "https://github.com/", //
    ] {
        assert!(
            !agora.contains(needle),
            "the real-world refusal carries '{}':\n{}",
            needle,
            agora, //
        );
    }
    assert!(
        practice.starts_with(&agora),
        "the practice refusal does not open on the real world's text", //
    );
}

/// The flags a push of the ceremony never carries.
const ZRBVTCD_FORBIDDEN: [&str; 8] = [
    "-f",
    "--force",
    "--force-with-lease",
    "-u",
    "--set-upstream",
    "--all",
    "--mirror",
    "--tags",
];

/// The answers that are no: a decline, an empty line, closed input, and words
/// that only begin like a yes.
const ZRBVTCD_NO_ANSWERS: [&str; 6] = ["n\n", "no\n", "\n", "", "yep\n", "y es\n"];

fn zrbvtcd_git(dir: &Path, args: &[&str], global: &Path) -> String {
    crate::rbvtce_essai::zrbvtce_git(dir, args, global)
}

/// Every ref a repository holds, one `sha name` line each.
fn zrbvtcd_refs(repo: &Path, global: &Path) -> String {
    zrbvtcd_git(
        repo,
        &["for-each-ref", "--format=%(objectname) %(refname)"],
        global,
    )
}

/// Ostend's scratch with an empty bare narthex beside it, and a bundle whose
/// narthex URL is that narthex and whose base URL is the scratch public base,
/// the practice bundle's other fields kept. Leaked, since a bundle holds
/// static addresses.
fn zrbvtcd_scratch(tag: &str) -> (zrbvtco_Scratch, PathBuf, &'static rbvcew_Bundle) {
    let s = zrbvtco_scratch(tag);
    let narthex = s.root.join("antechamber.git");
    let path = narthex.to_str().expect("scratch path is UTF-8").to_string();
    zrbvtcd_git(&s.root, &["init", "-q", "--bare", &path], &s.global);
    let public = s
        .public
        .to_str()
        .expect("scratch path is UTF-8")
        .to_string();
    let bundle: &'static rbvcew_Bundle = Box::leak(Box::new(rbvcew_Bundle {
        narthex_url: Box::leak(path.into_boxed_str()),
        base_url: Box::leak(public.into_boxed_str()),
        ..RBVCEW_PALAESTRA
    }));
    (s, narthex, bundle)
}

/// The candidate keeps no remote and no branch config, so no upstream.
fn zrbvtcd_assert_severed(s: &zrbvtco_Scratch) {
    assert_eq!(zrbvtcd_git(&s.regulus, &["remote"], &s.global), "");
    let config = zrbvtcd_git(&s.regulus, &["config", "--local", "--list"], &s.global);
    assert!(
        !config.lines().any(|l| l.starts_with("branch.")),
        "the candidate carries branch config: {}",
        config, //
    );
}

/// In both worlds each push into the narthex names the regulus, the bundle's
/// narthex URL alone and one refspec, never its base URL, and no flag a
/// force, an upstream or a fan-out would need.
#[test]
fn rbvtcd_narthex_pushes_name_the_narthex_url_and_one_refspec_in_both_worlds() {
    let base = format!(
        "{}:refs/heads/main",
        ZRBVTCD_BASE, //
    );
    let preview = format!(
        "{}:{}",
        RBVCEX_REGULUS_BRANCH,
        RBVCEX_REGULUS_BRANCH, //
    );
    assert_eq!(zrbvccd_base_refspec(ZRBVTCD_BASE), base);
    assert_eq!(zrbvccd_preview_refspec(), preview);
    for bundle in [&RBVCEW_AGORA, &RBVCEW_PALAESTRA] {
        assert_ne!(bundle.narthex_url, bundle.base_url);
        for refspec in [&base, &preview] {
            let args = zrbvccd_push_args("/r", bundle, refspec);
            assert_eq!(
                args,
                vec!["-C", "/r", "push", bundle.narthex_url, refspec.as_str()],
            );
            assert!(
                !args.iter().any(|a| a == bundle.base_url),
                "a private push names the base URL",
            );
            for flag in ZRBVTCD_FORBIDDEN {
                assert!(!args.iter().any(|a| a == flag), "a push carries {}", flag);
            }
        }
    }
}

/// On yes each push is made: the narthex's main stands at the base and its
/// regulus branch at the tip, nothing else, the scratch base receives
/// nothing, and the candidate keeps no remote and no upstream.
#[test]
fn rbvtcd_narthex_pushes_made_on_yes() {
    let (s, narthex, bundle) = zrbvtcd_scratch("docimasy_yes");
    let public_before = zrbvtcd_refs(&s.public, &s.global);
    let branch_ref = format!(
        "refs/heads/{}",
        RBVCEX_REGULUS_BRANCH, //
    );

    assert_eq!(
        zrbvccd_prompted_push(
            &s.regulus,
            bundle,
            &zrbvccd_base_refspec(&s.base),
            "base",
            &s.root,
            &mut "y\n".as_bytes(),
        ),
        Some(0),
    );
    assert_eq!(
        zrbvtcd_git(&narthex, &["rev-parse", "refs/heads/main"], &s.global),
        s.base,
    );
    assert_eq!(
        zrbvccd_prompted_push(
            &s.regulus,
            bundle,
            &zrbvccd_preview_refspec(),
            "preview",
            &s.root,
            &mut " YES \n".as_bytes(),
        ),
        Some(0),
    );
    assert_eq!(
        zrbvtcd_refs(&narthex, &s.global),
        format!(
            "{} {}\n{} refs/heads/main",
            s.tip,
            branch_ref,
            s.base, //
        ),
    );
    assert_eq!(
        zrbvtcd_refs(&s.public, &s.global),
        public_before,
        "the scratch base received a push",
    );
    zrbvtcd_assert_severed(&s);
    std::fs::remove_dir_all(&s.root).expect("scratch root must be removable");
}

/// On any answer but yes neither push is made: the narthex stays empty, the
/// scratch base receives nothing, and the candidate keeps no remote and no
/// upstream.
#[test]
fn rbvtcd_narthex_pushes_not_made_on_no() {
    let (s, narthex, bundle) = zrbvtcd_scratch("docimasy_no");
    let public_before = zrbvtcd_refs(&s.public, &s.global);
    for answer in ZRBVTCD_NO_ANSWERS {
        for (refspec, what) in [
            (zrbvccd_base_refspec(&s.base), "base"),
            (zrbvccd_preview_refspec(), "preview"),
        ] {
            assert_eq!(
                zrbvccd_prompted_push(
                    &s.regulus,
                    bundle,
                    &refspec,
                    what,
                    &s.root,
                    &mut answer.as_bytes(),
                ),
                None,
                "the {} push was made on {:?}",
                what,
                answer, //
            );
        }
    }
    assert_eq!(zrbvtcd_refs(&narthex, &s.global), "");
    assert_eq!(
        zrbvtcd_refs(&s.public, &s.global),
        public_before,
        "the scratch base received a push",
    );
    zrbvtcd_assert_severed(&s);
    std::fs::remove_dir_all(&s.root).expect("scratch root must be removable");
}
