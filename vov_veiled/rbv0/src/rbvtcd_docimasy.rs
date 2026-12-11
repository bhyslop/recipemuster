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

use std::path::Path;

use crate::rbvccd_docimasy::{
    zrbvccd_narthex_fresh,
    zrbvccd_narthex_refusal, //
};
use crate::rbvcel_log::{
    rbvcel_command_block,
    RBVCEL_COMMAND_WIDTH, //
};
use crate::rbvcew_world::rbvcew_World;
use crate::rbvcex_expede::RBVCEX_REGULUS_BRANCH;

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
