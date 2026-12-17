// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// Author: Brad Hyslop <bhyslop@scaleinvariant.org>
//
// RBVTCO — ostend's private-reading gate (RBSHO step 2) and its three public
// pushes (RBSHO steps 4, 5 and 6). Scratch bare repositories on the file protocol
// stand as the narthex and the public base: a narthex whose main holds the
// regulus tree admits the showing, and one whose main is unmerged or absent
// refuses with the compare link. In both worlds each push goes from the
// regulus to the bundle's base URL alone, naming one refspec and no flag; run
// over the scratch base, the staging push leaves main untouched, the promotion
// fast-forwards it to the regulus tip, a moved main refuses the promotion, and
// the regulus keeps no remote and no upstream through both. The tag that gives
// the promoted commit its public name is pushed on yes and on no other answer,
// a tag already at the tip asks nothing, and a name the base holds elsewhere, as
// a tag or as a branch, refuses with no question asked. The scratch stands
// under the crate's own ignored build directory; every git call the hurdle
// makes runs with a scratch global, no system config and the file protocol
// alone, set per command and never on the process.

use std::path::{
    Path,
    PathBuf, //
};

use crate::rbvcco_ostend::{
    zrbvcco_Tagged,
    zrbvcco_narthex_main_tree,
    zrbvcco_promoted,
    zrbvcco_prompted_tag,
    zrbvcco_promotion_refspec,
    zrbvcco_push,
    zrbvcco_push_args,
    zrbvcco_reading_verdict,
    zrbvcco_staging_refspec,
    zrbvcco_tag_refspec, //
};
use crate::rbvcep_repo::rbvcep_ls_remote_capture;
use crate::rbvcew_world::{
    RBVCEW_AGORA,
    RBVCEW_PALAESTRA, //
};
use crate::rbvcex_expede::{
    rbvcex_name_free,
    rbvcex_tag_commit,
    RBVCEX_REGULUS_BRANCH, //
};

/// A compare link standing in for the bundle's, spelled here as the oracle.
const ZRBVTCO_COMPARE: &str =
    "https://github.com/bhyslop/recipebottle-picadero-practice/compare/main...POSTULANT_LOCAL";

/// The flags a public push of the ceremony never carries.
const ZRBVTCO_FORBIDDEN: [&str; 8] = [
    "-f",
    "--force",
    "--force-with-lease",
    "-u",
    "--set-upstream",
    "--all",
    "--mirror",
    "--tags",
];

/// A public name no olympiad and no repository holds, and its tag's ref.
const ZRBVTCO_NAME: &str = "7.8.9";
const ZRBVTCO_TAG_REF: &str = "refs/tags/7.8.9";

/// How the hurdles' scratch base is named in what is said about it.
const ZRBVTCO_NOUN: &str = "scratch base";

pub(crate) struct zrbvtco_Scratch {
    pub(crate) root: PathBuf,
    pub(crate) global: PathBuf,
    pub(crate) public: PathBuf,
    pub(crate) regulus: PathBuf,
    pub(crate) base: String,
    pub(crate) tip: String,
}

fn zrbvtco_git(dir: &Path, args: &[&str], global: &Path) -> String {
    crate::rbvtce_essai::zrbvtce_git(dir, args, global)
}

fn zrbvtco_str(p: &Path) -> String {
    p.to_str().expect("scratch path is UTF-8").to_string()
}

/// A scratch root: a bare public base whose main holds one commit, and a
/// regulus cloned from it carrying one commit more on its sole branch, its
/// origin severed, as the cut leaves it. Shared with docimasy's hurdles.
pub(crate) fn zrbvtco_scratch(tag: &str) -> zrbvtco_Scratch {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after the epoch")
        .as_nanos();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!(
            "rbvtco_ostend_{}_{}_{}",
            tag,
            std::process::id(),
            nanos, //
        ));
    let seed = root.join("seed");
    std::fs::create_dir_all(&seed).expect("scratch seed must be creatable");
    let global = root.join("global.gitconfig");
    std::fs::write(
        &global,
        "[user]\n\tname = rbvtco\n\temail = rbvtco@example.invalid\n[init]\n\tdefaultBranch = main\n",
    )
    .expect("scratch global must be writable");
    let public = root.join("public.git");
    zrbvtco_git(
        &root,
        &["init", "-q", "--bare", &zrbvtco_str(&public)],
        &global,
    );
    zrbvtco_git(&seed, &["init", "-q", "-b", "main"], &global);
    std::fs::write(seed.join("README.md"), "base\n").expect("seed file must be writable");
    zrbvtco_git(&seed, &["add", "README.md"], &global);
    zrbvtco_git(&seed, &["commit", "-q", "-m", "base"], &global);
    let base = zrbvtco_git(&seed, &["rev-parse", "HEAD"], &global);
    zrbvtco_git(
        &seed,
        &["push", "-q", &zrbvtco_str(&public), "main:refs/heads/main"],
        &global,
    );

    let regulus = root.join("candidate");
    zrbvtco_git(
        &root,
        &["clone", "-q", &zrbvtco_str(&public), &zrbvtco_str(&regulus)],
        &global,
    );
    zrbvtco_git(&regulus, &["remote", "remove", "origin"], &global);
    zrbvtco_git(
        &regulus,
        &["checkout", "-q", "-b", RBVCEX_REGULUS_BRANCH],
        &global,
    );
    zrbvtco_git(&regulus, &["branch", "-q", "-D", "main"], &global);
    std::fs::write(regulus.join("README.md"), "candidate\n")
        .expect("regulus file must be writable");
    zrbvtco_git(&regulus, &["commit", "-q", "-am", "candidate"], &global);
    let tip = zrbvtco_git(&regulus, &["rev-parse", "HEAD"], &global);
    zrbvtco_Scratch {
        root,
        global,
        public,
        regulus,
        base,
        tip,
    }
}

/// A scratch narthex holding the base as main and the regulus as its branch,
/// merged by a merge commit onto main where `merged`.
fn zrbvtco_narthex(s: &zrbvtco_Scratch, merged: bool) -> PathBuf {
    let narthex = s.root.join("antechamber.git");
    zrbvtco_git(
        &s.root,
        &["init", "-q", "--bare", &zrbvtco_str(&narthex)],
        &s.global,
    );
    let target = zrbvtco_str(&narthex);
    zrbvtco_git(
        &s.regulus,
        &[
            "push",
            "-q",
            &target,
            &format!(
                "{}:refs/heads/main",
                s.base, //
            ),
        ],
        &s.global,
    );
    zrbvtco_git(
        &s.regulus,
        &["push", "-q", &target, &zrbvcco_staging_refspec()],
        &s.global,
    );
    if merged {
        let work = s.root.join("merger");
        zrbvtco_git(
            &s.root,
            &["clone", "-q", &target, &zrbvtco_str(&work)],
            &s.global,
        );
        zrbvtco_git(
            &work,
            &[
                "merge",
                "-q",
                "--no-ff",
                "-m",
                "Merge pull request #1",
                &format!(
                    "origin/{}",
                    RBVCEX_REGULUS_BRANCH, //
                ),
            ],
            &s.global,
        );
        zrbvtco_git(&work, &["push", "-q", "origin", "main:main"], &s.global);
    }
    narthex
}

fn zrbvtco_regulus_tree(s: &zrbvtco_Scratch) -> String {
    zrbvtco_git(&s.regulus, &["rev-parse", "HEAD^{tree}"], &s.global)
}

/// A narthex whose main merged the regulus holds the regulus tree, and the
/// verdict admits the showing.
#[test]
fn rbvtco_merged_reading_admits() {
    let s = zrbvtco_scratch("merged");
    let narthex = zrbvtco_narthex(&s, true);
    let tree =
        zrbvcco_narthex_main_tree(&zrbvtco_str(&narthex), &s.root.join("reading.git"), &s.root);
    assert_eq!(tree, Ok(zrbvtco_regulus_tree(&s)));
    assert_eq!(
        zrbvcco_reading_verdict(&tree, &zrbvtco_regulus_tree(&s), ZRBVTCO_COMPARE),
        Ok(()),
    );
    std::fs::remove_dir_all(&s.root).expect("scratch root must be removable");
}

/// A narthex whose main is still the base, and one with no main, refuse with
/// the compare link.
#[test]
fn rbvtco_unmerged_or_absent_reading_refuses_with_the_compare_link() {
    let s = zrbvtco_scratch("unmerged");
    let narthex = zrbvtco_narthex(&s, false);
    let tree =
        zrbvcco_narthex_main_tree(&zrbvtco_str(&narthex), &s.root.join("reading.git"), &s.root);
    assert!(tree.is_ok(), "an unmerged main must still read: {:?}", tree);
    let refusal = zrbvcco_reading_verdict(&tree, &zrbvtco_regulus_tree(&s), ZRBVTCO_COMPARE)
        .expect_err("an unmerged main must refuse");
    assert!(
        refusal.contains(ZRBVTCO_COMPARE) && refusal.contains("not merged"),
        "the unmerged refusal lacks its link: {}",
        refusal, //
    );

    let empty = s.root.join("empty.git");
    zrbvtco_git(
        &s.root,
        &["init", "-q", "--bare", &zrbvtco_str(&empty)],
        &s.global,
    );
    let absent = zrbvcco_narthex_main_tree(
        &zrbvtco_str(&empty),
        &s.root.join("reading-absent.git"),
        &s.root,
    );
    assert!(
        absent.is_err(),
        "an absent main must not read: {:?}",
        absent
    );
    let refusal = zrbvcco_reading_verdict(&absent, &zrbvtco_regulus_tree(&s), ZRBVTCO_COMPARE)
        .expect_err("an absent main must refuse");
    assert!(
        refusal.contains(ZRBVTCO_COMPARE) && refusal.contains("could not be read"),
        "the absent refusal lacks its link: {}",
        refusal, //
    );
    std::fs::remove_dir_all(&s.root).expect("scratch root must be removable");
}

/// In both worlds each push names the regulus, the bundle's base URL alone
/// and one refspec, and no flag a fan-out or a force would need.
#[test]
fn rbvtco_each_push_names_the_base_url_and_one_refspec_in_both_worlds() {
    let staging = format!(
        "{}:{}",
        RBVCEX_REGULUS_BRANCH,
        RBVCEX_REGULUS_BRANCH, //
    );
    let promotion = format!(
        "{}:main",
        RBVCEX_REGULUS_BRANCH, //
    );
    assert_eq!(zrbvcco_staging_refspec(), staging);
    assert_eq!(zrbvcco_promotion_refspec(), promotion);
    let tag = "refs/tags/7.8.9:refs/tags/7.8.9".to_string();
    assert_eq!(zrbvcco_tag_refspec(ZRBVTCO_NAME), tag);
    for bundle in [&RBVCEW_AGORA, &RBVCEW_PALAESTRA] {
        for refspec in [&staging, &promotion, &tag] {
            let args = zrbvcco_push_args("/r", bundle.base_url, refspec);
            assert_eq!(
                args,
                vec!["-C", "/r", "push", bundle.base_url, refspec.as_str()],
            );
            for flag in ZRBVTCO_FORBIDDEN {
                assert!(!args.iter().any(|a| a == flag), "a push carries {}", flag);
            }
        }
    }
    assert_ne!(RBVCEW_AGORA.base_url, RBVCEW_PALAESTRA.base_url);
}

/// Run over a scratch base, the staging push leaves main where it stood and
/// stands the branch at the tip, the promotion fast-forwards main to the tip,
/// and the regulus keeps no remote and no upstream.
#[test]
fn rbvtco_staging_then_promotion_over_a_scratch_base() {
    let s = zrbvtco_scratch("pushes");
    let base_url = zrbvtco_str(&s.public);
    let branch_ref = format!(
        "refs/heads/{}",
        RBVCEX_REGULUS_BRANCH, //
    );

    assert_eq!(
        zrbvcco_push(&s.regulus, &base_url, &zrbvcco_staging_refspec(), &s.root),
        0
    );
    assert_eq!(
        zrbvtco_git(&s.public, &["rev-parse", "refs/heads/main"], &s.global),
        s.base,
    );
    assert_eq!(
        zrbvtco_git(&s.public, &["rev-parse", &branch_ref], &s.global),
        s.tip,
    );

    assert_eq!(
        zrbvcco_push(&s.regulus, &base_url, &zrbvcco_promotion_refspec(), &s.root),
        0
    );
    assert_eq!(
        zrbvtco_git(&s.public, &["rev-parse", "refs/heads/main"], &s.global),
        s.tip,
    );

    assert_eq!(zrbvtco_git(&s.regulus, &["remote"], &s.global), "");
    let upstream = crate::rbvcer_run::rbvcer_capture(
        "git",
        &[
            "-C",
            &zrbvtco_str(&s.regulus),
            "config",
            "--local",
            "--get-regexp",
            "^branch\\.",
        ],
        &s.root,
    );
    assert!(
        upstream.code == 1 && upstream.stdout.trim().is_empty(),
        "the candidate carries branch config: {}",
        upstream.stdout, //
    );
    std::fs::remove_dir_all(&s.root).expect("scratch root must be removable");
}

/// A main that moved since the cut refuses the promotion, and main stays
/// where it moved to.
#[test]
fn rbvtco_moved_main_refuses_the_promotion() {
    let s = zrbvtco_scratch("moved");
    let base_url = zrbvtco_str(&s.public);
    let mover = s.root.join("mover");
    zrbvtco_git(
        &s.root,
        &["clone", "-q", &base_url, &zrbvtco_str(&mover)],
        &s.global,
    );
    std::fs::write(mover.join("README.md"), "moved\n").expect("mover file must be writable");
    zrbvtco_git(&mover, &["commit", "-q", "-am", "moved"], &s.global);
    zrbvtco_git(&mover, &["push", "-q", "origin", "main:main"], &s.global);
    let moved = zrbvtco_git(&mover, &["rev-parse", "HEAD"], &s.global);

    assert_ne!(
        zrbvcco_push(&s.regulus, &base_url, &zrbvcco_promotion_refspec(), &s.root),
        0,
        "a promotion over a moved main must be refused",
    );
    assert_eq!(
        zrbvtco_git(&s.public, &["rev-parse", "refs/heads/main"], &s.global),
        moved,
    );
    std::fs::remove_dir_all(&s.root).expect("scratch root must be removable");
}

/// Ask for the tag over the scratch base with `answer` typed, and say how much
/// of the answer was read.
fn zrbvtco_ask_tag(s: &zrbvtco_Scratch, answer: &str) -> (Result<zrbvcco_Tagged, String>, u64) {
    let mut typed = std::io::Cursor::new(answer.as_bytes().to_vec());
    let got = zrbvcco_prompted_tag(
        &s.regulus,
        &zrbvtco_str(&s.public),
        ZRBVTCO_NOUN,
        ZRBVTCO_NAME,
        &s.tip,
        &s.root,
        &mut typed,
    );
    (got, typed.position())
}

/// Every ref the scratch base holds, one to a line.
fn zrbvtco_public_refs(s: &zrbvtco_Scratch) -> String {
    zrbvtco_git(
        &s.public,
        &["for-each-ref", "--format=%(objectname) %(refname)"],
        &s.global,
    )
}

/// Promote the candidate over the scratch base, staging push first.
fn zrbvtco_promote(s: &zrbvtco_Scratch) {
    let base_url = zrbvtco_str(&s.public);
    for refspec in [zrbvcco_staging_refspec(), zrbvcco_promotion_refspec()] {
        assert_eq!(zrbvcco_push(&s.regulus, &base_url, &refspec, &s.root), 0);
    }
}

/// On any answer but yes no tag reaches the base and nothing on it moves; on
/// yes the tag stands there at the candidate's tip, both branches where the
/// promotion left them, and the candidate keeps no remote.
#[test]
fn rbvtco_the_tag_is_pushed_on_yes_and_on_nothing_else() {
    let s = zrbvtco_scratch("tag_answer");
    zrbvtco_promote(&s);
    let before = zrbvtco_public_refs(&s);
    for answer in ["n\n", "\n", "", "yess\n"] {
        let (got, _) = zrbvtco_ask_tag(&s, answer);
        assert_eq!(got, Ok(zrbvcco_Tagged::Declined), "answer {:?}", answer);
        assert_eq!(
            zrbvtco_public_refs(&s),
            before,
            "answer {:?} moved a ref",
            answer, //
        );
    }
    let (got, _) = zrbvtco_ask_tag(&s, "y\n");
    assert_eq!(got, Ok(zrbvcco_Tagged::Pushed(0)));
    assert_eq!(
        zrbvtco_git(
            &s.public,
            &["rev-parse", &format!("{}^{{commit}}", ZRBVTCO_TAG_REF)],
            &s.global,
        ),
        s.tip,
    );
    assert_eq!(
        zrbvtco_public_refs(&s),
        format!(
            "{}\n{} {}",
            before,
            s.tip,
            ZRBVTCO_TAG_REF, //
        ),
        "the tag push must add the one ref and move none",
    );
    assert_eq!(zrbvtco_git(&s.regulus, &["remote"], &s.global), "");
    std::fs::remove_dir_all(&s.root).expect("scratch root must be removable");
}

/// A tag already at the candidate's tip, lightweight or annotated, is said and
/// asked nothing: not a byte of the answer is read and no ref moves.
#[test]
fn rbvtco_a_tag_at_the_tip_asks_nothing() {
    for annotated in [false, true] {
        let s = zrbvtco_scratch("tag_stands");
        zrbvtco_promote(&s);
        let args: Vec<&str> = if annotated {
            vec!["tag", "-a", "-m", "named", ZRBVTCO_NAME, &s.tip]
        } else {
            vec!["tag", ZRBVTCO_NAME, &s.tip]
        };
        zrbvtco_git(&s.public, &args, &s.global);
        let before = zrbvtco_public_refs(&s);
        let (got, read) = zrbvtco_ask_tag(&s, "y\n");
        assert_eq!(got, Ok(zrbvcco_Tagged::Stood), "annotated {}", annotated);
        assert_eq!(read, 0, "an answer was read where none was asked");
        assert_eq!(zrbvtco_public_refs(&s), before);
        let refs =
            rbvcep_ls_remote_capture(&zrbvtco_str(&s.public), &s.root).expect("the base must read");
        assert_eq!(rbvcex_tag_commit(&refs, ZRBVTCO_NAME), Some(s.tip.clone()));
        std::fs::remove_dir_all(&s.root).expect("scratch root must be removable");
    }
}

/// A name the base holds anywhere but at the candidate's tip refuses the
/// showing on the listing taken before the staging push, and refuses the tag
/// with no question asked: a tag at another commit, lightweight or annotated,
/// and a branch, even one at the tip. The base is as it stood.
#[test]
fn rbvtco_a_held_name_refuses_before_the_staging_push() {
    for case in ["tag", "annotated tag", "branch", "branch at the tip"] {
        let s = zrbvtco_scratch("tag_held");
        match case {
            "tag" => zrbvtco_git(&s.public, &["tag", ZRBVTCO_NAME, &s.base], &s.global),
            "annotated tag" => zrbvtco_git(
                &s.public,
                &["tag", "-a", "-m", "held", ZRBVTCO_NAME, &s.base],
                &s.global,
            ),
            "branch" => zrbvtco_git(&s.public, &["branch", ZRBVTCO_NAME, &s.base], &s.global),
            _ => zrbvtco_git(
                &s.regulus,
                &[
                    "push",
                    "-q",
                    &zrbvtco_str(&s.public),
                    "HEAD:refs/heads/7.8.9",
                ],
                &s.global,
            ),
        };
        let before = zrbvtco_public_refs(&s);
        let refs =
            rbvcep_ls_remote_capture(&zrbvtco_str(&s.public), &s.root).expect("the base must read");
        assert!(
            !refs.iter().any(|(_, n)| n.ends_with(RBVCEX_REGULUS_BRANCH)),
            "{}: the listing must be the one before the staging push",
            case, //
        );
        let refusal = rbvcex_name_free(&refs, ZRBVTCO_NAME, Some(&s.tip), ZRBVTCO_NOUN)
            .expect_err("a held name must refuse the showing");
        assert!(
            refusal.contains("already holds 7.8.9"),
            "{}: the refusal does not name what is held: {}",
            case,
            refusal, //
        );
        let (got, read) = zrbvtco_ask_tag(&s, "y\n");
        assert_eq!(got, Err(refusal), "{}", case);
        assert_eq!(read, 0, "{}: an answer was read", case);
        assert_eq!(zrbvtco_public_refs(&s), before, "{}: a ref moved", case);
        std::fs::remove_dir_all(&s.root).expect("scratch root must be removable");
    }
}

/// The base's main reads as promoted only once it stands at the candidate's
/// tip, which is what lets a run be taken up again for its tag alone.
#[test]
fn rbvtco_promoted_reads_the_tip_alone() {
    let s = zrbvtco_scratch("promoted");
    let read = || {
        let refs =
            rbvcep_ls_remote_capture(&zrbvtco_str(&s.public), &s.root).expect("the base must read");
        zrbvcco_promoted(&refs, &s.tip)
    };
    assert!(!read(), "a main at the base is not promoted");
    assert_eq!(
        zrbvcco_push(
            &s.regulus,
            &zrbvtco_str(&s.public),
            &zrbvcco_staging_refspec(),
            &s.root
        ),
        0
    );
    assert!(!read(), "a staged branch is not a promotion");
    zrbvtco_promote(&s);
    assert!(read(), "a main at the tip is promoted");
    assert!(
        !zrbvcco_promoted(&[], &s.tip),
        "an empty base is not promoted"
    );
    std::fs::remove_dir_all(&s.root).expect("scratch root must be removable");
}
