// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// Author: Brad Hyslop <bhyslop@scaleinvariant.org>
//
// RBVTCE — essai's step 1: the prepared text's shape and the election that
// names it, and practice essai's stand-in gate (the palaestra arm):
// two scratch bare repositories on the file protocol stand as real public main
// and as the stand-in, the gate's read is taken over them, and its verdict
// passes exactly main and the regulus branch at public main's commit and
// refuses every other shape with the procedure's recreate and seed steps. The
// steps name the practice bundle's repositories whatever the reads were taken
// over, so the expected lines are the procedure's own, spelled here as the
// independent oracle, each printed command read back unsplit and every line
// of it no wider than the width. And the cut's judgment of a staged change
// against the base, read over a scratch repository and judged against the
// refusal's words spelled here. And the olympiad's public name: its shape, the
// refusal of one the base already holds, and the cut's writing of it into the
// kit's one line, taken over the kit's own constants module as this repository
// carries it and proven by the address the kit's own bash then builds. The scratch stands under the crate's own ignored build
// directory; every git call runs with a scratch global, no system config and
// the file protocol alone, set per command and never on the process.

use std::path::{
    Path,
    PathBuf, //
};
use std::process::Command;

use crate::rbvcce_essai::{
    rbvcce_elect,
    zrbvcce_standin_reads,
    zrbvcce_standin_steps,
    zrbvcce_standin_verdict, //
};
use crate::rbvcew_world::rbvcew_World;
use crate::rbvcew_world::{
    rbvcew_palaestra_seed_source,
    RBVCEW_PALAESTRA, //
};
use crate::rbvcex_expede::rbvcex_text_verdict;
use crate::rbvcex_expede::RBVCEX_REGULUS_BRANCH;
use crate::rbvcex_expede::{
    rbvcex_name_free,
    rbvcex_name_shape,
    rbvcex_standing_name,
    zrbvcex_name_read,
    zrbvcex_name_written,
    zrbvcex_staged_reads,
    zrbvcex_staged_verdict, //
};
use crate::rbvtcd_docimasy::{
    zrbvtcd_assert_console_lines,
    zrbvtcd_assert_narrow,
    zrbvtcd_unsplit, //
};

/// The procedure's console sentence names the stand-in by this owner/name.
const ZRBVTCE_STANDIN_SLUG: &str = "bhyslop/recipebottle-grandstand-practice";

/// The stand-in's settings page, whose foot carries the delete.
const ZRBVTCE_STANDIN_SETTINGS: &str =
    "https://github.com/bhyslop/recipebottle-grandstand-practice/settings";

/// The stand-in's new-repository form, owner, name and private filled.
const ZRBVTCE_STANDIN_NEW: &str =
    "https://github.com/new?owner=bhyslop&name=recipebottle-grandstand-practice&visibility=private";

/// The five seed lines, in order, exactly as the procedure renders them.
const ZRBVTCE_SEED_LINES: [&str; 5] = [
    "export FRESH_CLONE=«an absolute path for a new directory»",
    "git clone git@github.com:scaleinv/recipebottle.git \"${FRESH_CLONE}\"",
    "git -C \"${FRESH_CLONE}\" remote remove origin",
    "git -C \"${FRESH_CLONE}\" push git@github.com:bhyslop/recipebottle-grandstand-practice.git main:main",
    "git -C \"${FRESH_CLONE}\" push git@github.com:bhyslop/recipebottle-grandstand-practice.git main:POSTULANT_LOCAL",
];

/// The closing re-read the steps end on.
const ZRBVTCE_REREAD: &str =
    "git ls-remote git@github.com:bhyslop/recipebottle-grandstand-practice.git";

struct zrbvtce_Scratch {
    root: PathBuf,
    global: PathBuf,
    public: PathBuf,
    standin: PathBuf,
    seed: PathBuf,
    first: String,
    second: String,
}

pub(crate) fn zrbvtce_git(dir: &Path, args: &[&str], global: &Path) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", global)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_ALLOW_PROTOCOL", "file")
        .output()
        .expect("test harness git invocation must spawn");
    assert!(
        out.status.success(),
        "git {:?} in {} failed: {}",
        args,
        dir.display(),
        String::from_utf8_lossy(&out.stderr), //
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

pub(crate) fn zrbvtce_str(p: &Path) -> String {
    p.to_str().expect("scratch path is UTF-8").to_string()
}

/// A scratch root holding a seed working tree with two commits, a bare
/// standing as real public main at the first, and an empty bare stand-in.
fn zrbvtce_scratch(tag: &str) -> zrbvtce_Scratch {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after the epoch")
        .as_nanos();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!(
            "rbvtce_essai_{}_{}_{}",
            tag,
            std::process::id(),
            nanos, //
        ));
    let seed = root.join("seed");
    std::fs::create_dir_all(&seed).expect("scratch seed must be creatable");
    let global = root.join("global.gitconfig");
    std::fs::write(
        &global,
        "[user]\n\tname = rbvtce\n\temail = rbvtce@example.invalid\n[init]\n\tdefaultBranch = main\n",
    )
    .expect("scratch global must be writable");
    let public = root.join("public.git");
    let standin = root.join("standin.git");
    zrbvtce_git(
        &root,
        &["init", "-q", "--bare", &zrbvtce_str(&public)],
        &global,
    );
    zrbvtce_git(
        &root,
        &["init", "-q", "--bare", &zrbvtce_str(&standin)],
        &global,
    );
    zrbvtce_git(&seed, &["init", "-q", "-b", "main"], &global);
    std::fs::write(seed.join("README.md"), "first\n").expect("seed file must be writable");
    zrbvtce_git(&seed, &["add", "README.md"], &global);
    zrbvtce_git(&seed, &["commit", "-q", "-m", "first"], &global);
    let first = zrbvtce_git(&seed, &["rev-parse", "HEAD"], &global);
    std::fs::write(seed.join("README.md"), "second\n").expect("seed file must be writable");
    zrbvtce_git(&seed, &["commit", "-q", "-am", "second"], &global);
    let second = zrbvtce_git(&seed, &["rev-parse", "HEAD"], &global);
    zrbvtce_git(
        &seed,
        &[
            "push",
            "-q",
            &zrbvtce_str(&public),
            &format!("{}:refs/heads/main", first),
        ],
        &global,
    );
    zrbvtce_Scratch {
        root,
        global,
        public,
        standin,
        seed,
        first,
        second,
    }
}

/// Push `commit` onto the stand-in under `refname`.
fn zrbvtce_plant(s: &zrbvtce_Scratch, commit: &str, refname: &str) {
    zrbvtce_git(
        &s.seed,
        &[
            "push",
            "-q",
            &zrbvtce_str(&s.standin),
            &format!("{}:{}", commit, refname),
        ],
        &s.global,
    );
}

/// The gate's read over the scratch pair, judged with the practice bundle's
/// repositories naming the text.
fn zrbvtce_judge(s: &zrbvtce_Scratch, standin: &Path) -> Result<String, String> {
    let (standin_read, seed_read) =
        zrbvtce_reads(&zrbvtce_str(standin), &zrbvtce_str(&s.public), &s.root);
    zrbvtce_verdict(&standin_read, &seed_read)
}

fn zrbvtce_reads(
    standin: &str,
    seed: &str,
    cwd: &Path,
) -> (
    Result<Vec<(String, String)>, String>,
    Result<Vec<(String, String)>, String>,
) {
    zrbvcce_standin_reads(standin, seed, cwd)
}

fn zrbvtce_verdict(
    standin: &Result<Vec<(String, String)>, String>,
    seed: &Result<Vec<(String, String)>, String>,
) -> Result<String, String> {
    zrbvcce_standin_verdict(
        standin,
        seed,
        RBVCEW_PALAESTRA.base_url,
        rbvcew_palaestra_seed_source(),
    )
}

/// A refusal carries the console sentence naming the stand-in, the six seed
/// lines in order, and the closing re-read after them.
fn zrbvtce_assert_steps(case: &str, refusal: &str) {
    let console = format!(
        "At the GitHub console, by hand, delete the stand-in {} at the foot of its settings page:",
        ZRBVTCE_STANDIN_SLUG, //
    );
    assert!(
        refusal.contains(&console),
        "{}: the refusal lacks the console sentence:\n{}",
        case,
        refusal, //
    );
    zrbvtcd_assert_console_lines(
        case,
        refusal,
        &console,
        ZRBVTCE_STANDIN_SETTINGS,
        ZRBVTCE_STANDIN_NEW, //
    );
    for line in refusal.lines() {
        if line.starts_with(' ') || line.ends_with('\\') {
            zrbvtcd_assert_narrow(line);
        }
    }
    let read_back: Vec<String> = refusal
        .replace("\\\n", "")
        .lines()
        .map(zrbvtcd_unsplit)
        .collect();
    let lines: Vec<&str> = read_back.iter().map(|l| l.as_str()).collect();
    let mut at = 0;
    for expected in ZRBVTCE_SEED_LINES.iter().chain([ZRBVTCE_REREAD].iter()) {
        let found = lines[at..].iter().position(|l| l == expected);
        assert!(
            found.is_some(),
            "{}: the refusal lacks '{}' in order:\n{}",
            case,
            expected,
            refusal, //
        );
        at += found.unwrap() + 1;
    }
}

/// No printed step moves the terminal, and every git line after the clone
/// names it: the last step deletes that clone, and a terminal left standing in
/// it can run no later git command.
#[test]
fn rbvtce_no_seed_step_moves_the_terminal() {
    let steps = zrbvcce_standin_steps(
        "git@github.com:bhyslop/recipebottle-grandstand-practice.git",
        "git@github.com:scaleinv/recipebottle.git", //
    );
    let joined = steps.replace("\\\n", "");
    let moved = joined
        .lines()
        .any(|line| line.split_whitespace().next() == Some("cd"));
    assert!(!moved, "a step moves the terminal:\n{}", steps);
    let named = joined
        .lines()
        .filter(|line| line.trim_start().starts_with("git -C \"${FRESH_CLONE}\""))
        .count();
    assert_eq!(named, 3, "the git lines after the clone:\n{}", steps);
}

/// Exactly main and the regulus branch at public main's commit passes, and
/// the verdict is that commit.
#[test]
fn rbvtce_standin_matching_public_main_passes() {
    let s = zrbvtce_scratch("pass");
    zrbvtce_plant(&s, &s.first, "refs/heads/main");
    zrbvtce_plant(
        &s,
        &s.first,
        &format!(
            "refs/heads/{}",
            RBVCEX_REGULUS_BRANCH, //
        ),
    );
    assert_eq!(
        zrbvtce_judge(&s, &s.standin),
        Ok(s.first.clone()),
        "a matching stand-in must pass", //
    );
    std::fs::remove_dir_all(&s.root).expect("scratch root must be removable");
}

/// An empty stand-in, a missing branch, a branch at another commit, a third
/// ref and an unreachable stand-in each refuse with the steps.
#[test]
fn rbvtce_standin_drift_refuses_with_the_steps() {
    let regulus_ref = format!(
        "refs/heads/{}",
        RBVCEX_REGULUS_BRANCH, //
    );

    let empty = zrbvtce_scratch("empty");
    zrbvtce_assert_steps(
        "empty",
        &zrbvtce_judge(&empty, &empty.standin).expect_err("an empty stand-in must refuse"),
    );
    std::fs::remove_dir_all(&empty.root).expect("scratch root must be removable");

    let missing = zrbvtce_scratch("missing");
    zrbvtce_plant(&missing, &missing.first, "refs/heads/main");
    zrbvtce_assert_steps(
        "missing branch",
        &zrbvtce_judge(&missing, &missing.standin).expect_err("a missing branch must refuse"),
    );
    std::fs::remove_dir_all(&missing.root).expect("scratch root must be removable");

    let moved = zrbvtce_scratch("moved");
    zrbvtce_plant(&moved, &moved.first, "refs/heads/main");
    zrbvtce_plant(&moved, &moved.second, &regulus_ref);
    zrbvtce_assert_steps(
        "branch at another commit",
        &zrbvtce_judge(&moved, &moved.standin).expect_err("a branch at another commit must refuse"),
    );
    std::fs::remove_dir_all(&moved.root).expect("scratch root must be removable");

    let tagged = zrbvtce_scratch("tagged");
    zrbvtce_plant(&tagged, &tagged.first, "refs/heads/main");
    zrbvtce_plant(&tagged, &tagged.first, &regulus_ref);
    zrbvtce_plant(&tagged, &tagged.first, "refs/tags/v1");
    zrbvtce_assert_steps(
        "third ref",
        &zrbvtce_judge(&tagged, &tagged.standin).expect_err("a third ref must refuse"),
    );
    std::fs::remove_dir_all(&tagged.root).expect("scratch root must be removable");

    let gone = zrbvtce_scratch("gone");
    let absent = gone.root.join("absent.git");
    let refusal = zrbvtce_judge(&gone, &absent).expect_err("an unreachable stand-in must refuse");
    zrbvtce_assert_steps("unreachable", &refusal);
    assert!(
        refusal.contains("cannot read the stand-in"),
        "the unreachable refusal names no failed read:\n{}",
        refusal, //
    );
    std::fs::remove_dir_all(&gone.root).expect("scratch root must be removable");
}

/// Real public main unreadable, or carrying no main, refuses naming the read
/// rather than demanding a stand-in reset no one could judge.
#[test]
fn rbvtce_public_main_unreadable_or_absent_refuses() {
    let s = zrbvtce_scratch("public");
    zrbvtce_plant(&s, &s.first, "refs/heads/main");
    let regulus_ref = format!(
        "refs/heads/{}",
        RBVCEX_REGULUS_BRANCH, //
    );
    zrbvtce_plant(&s, &s.first, &regulus_ref);

    let absent = s.root.join("absent.git");
    let (standin_read, seed_read) =
        zrbvtce_reads(&zrbvtce_str(&s.standin), &zrbvtce_str(&absent), &s.root);
    let unreadable = zrbvtce_verdict(&standin_read, &seed_read)
        .expect_err("an unreadable public main must refuse");
    assert!(
        unreadable.contains("cannot read real public main"),
        "the refusal does not name the failed read:\n{}",
        unreadable, //
    );

    let (standin_read, _) =
        zrbvtce_reads(&zrbvtce_str(&s.standin), &zrbvtce_str(&s.public), &s.root);
    let no_main: Result<Vec<(String, String)>, String> =
        Ok(vec![(s.first.clone(), "refs/heads/other".to_string())]);
    let absent_main = zrbvtce_verdict(&standin_read, &no_main)
        .expect_err("a public repository without main must refuse");
    assert!(
        absent_main.contains("real public main is absent"),
        "the refusal does not name the absent main:\n{}",
        absent_main, //
    );
    std::fs::remove_dir_all(&s.root).expect("scratch root must be removable");
}

fn zrbvtce_args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

/// A brief, a blank line and three to five bullets pass, a continuation line
/// and one trailing newline among them, and the text comes back as the commit
/// carries it.
#[test]
fn rbvtce_prepared_text_in_shape_passes() {
    let brief = "b".repeat(72);
    let three = format!(
        "{}\n\n- one\n  continued\n- two\n- three\n",
        brief, //
    );
    assert_eq!(
        rbvcex_text_verdict(&three),
        Ok(three.strip_suffix('\n').unwrap().to_string()),
    );
    let five = "Release two\n\n- a\n- b\n- c\n- d\n- e";
    assert_eq!(rbvcex_text_verdict(five), Ok(five.to_string()));
}

/// Every shape apart from the ruled one refuses, naming its fault.
#[test]
fn rbvtce_prepared_text_out_of_shape_refuses() {
    let wide_brief = format!(
        "{}\n\n- a\n- b\n- c",
        "b".repeat(73), //
    );
    let wide_bullet = format!(
        "Brief\n\n- a\n- {}\n- c",
        "w".repeat(71), //
    );
    let cases: Vec<(&str, String, &str)> = vec![
        ("empty brief", "\n\n- a\n- b\n- c".to_string(), "line 1"),
        ("wide brief", wide_brief, "line 1 is 73"),
        (
            "no blank line",
            "Brief\n- a\n- b\n- c".to_string(),
            "line 2",
        ),
        (
            "two bullets",
            "Brief\n\n- a\n- b".to_string(),
            "2 bullet(s)",
        ),
        (
            "six bullets",
            "Brief\n\n- a\n- b\n- c\n- d\n- e\n- f".to_string(),
            "6 bullet(s)",
        ),
        (
            "continuation first",
            "Brief\n\n  lead\n- a\n- b\n- c".to_string(),
            "line 3",
        ),
        (
            "stray line",
            "Brief\n\n- a\nstray\n- b\n- c".to_string(),
            "line 4",
        ),
        (
            "blank between bullets",
            "Brief\n\n- a\n\n- b\n- c".to_string(),
            "line 4",
        ),
        (
            "tab",
            "Brief\n\n- a\t\n- b\n- c".to_string(),
            "control character",
        ),
        (
            "trailing space",
            "Brief \n\n- a\n- b\n- c".to_string(),
            "ends in a space",
        ),
        ("wide bullet", wide_bullet, "line 4 is 73"),
        (
            "bare bullet",
            "Brief\n\n-\n- b\n- c\n- d".to_string(),
            "line 3",
        ),
    ];
    for (case, text, needle) in &cases {
        let faults = rbvcex_text_verdict(text).expect_err(case);
        assert!(
            faults.iter().any(|f| f.contains(needle)),
            "{}: no fault names '{}': {:?}",
            case,
            needle,
            faults, //
        );
    }
}

/// Essai elects the world, the prepared text's absolute path and the public
/// name, in that order, and refuses a missing or relative path, a missing name
/// or one out of shape, and an argument after it.
#[test]
fn rbvtce_essai_elects_the_world_the_text_and_the_name() {
    let command = crate::rbvgeb_breviary::RBVGEB_ESSAI_BASE;
    let palaestra = crate::rbvgeb_breviary::RBVGEB_PALAESTRA_BASE;
    let agora = crate::rbvgeb_breviary::RBVGEB_AGORA_BASE;
    assert_eq!(
        rbvcce_elect(
            command,
            &zrbvtce_args(&[palaestra, "/tmp/text.md", ZRBVTCE_NAME])
        ),
        Ok((
            rbvcew_World::Palaestra,
            PathBuf::from("/tmp/text.md"),
            ZRBVTCE_NAME.to_string()
        )),
    );
    assert_eq!(
        rbvcce_elect(
            command,
            &zrbvtce_args(&[agora, "/tmp/text.md", ZRBVTCE_NAME])
        ),
        Ok((
            rbvcew_World::Agora,
            PathBuf::from("/tmp/text.md"),
            ZRBVTCE_NAME.to_string()
        )),
    );
    for (case, words, needle) in [
        ("bare", vec![], "no world named"),
        ("no text", vec![palaestra], "no prepared text named"),
        ("relative text", vec![palaestra, "text.md"], "not absolute"),
        (
            "relative text ahead of a name",
            vec![palaestra, "text.md", ZRBVTCE_NAME],
            "not absolute",
        ),
        (
            "no name",
            vec![palaestra, "/tmp/text.md"],
            "no public name given",
        ),
        (
            "name out of shape",
            vec![palaestra, "/tmp/text.md", "more"],
            "'more' is not",
        ),
        (
            "extra",
            vec![palaestra, "/tmp/text.md", ZRBVTCE_NAME, "more"],
            "unexpected extra argument 'more'",
        ),
        (
            "unknown world",
            vec!["forum", "/tmp/text.md", ZRBVTCE_NAME],
            "unknown world 'forum'",
        ),
    ] {
        let refusal = rbvcce_elect(command, &zrbvtce_args(&words)).expect_err(case);
        assert!(
            refusal.contains(needle),
            "{}: the refusal lacks '{}': {}",
            case,
            needle,
            refusal, //
        );
    }
}

/// A public name no olympiad and no repository holds.
const ZRBVTCE_NAME: &str = "7.8.9";

/// The kit's one line holding the name, spelled here as the independent oracle.
fn zrbvtce_name_line(name: &str) -> String {
    format!(
        "readonly RBCC_olympiad_name=\"{}\"",
        name, //
    )
}

/// This repository's root, whose kit the cut would ship.
pub(crate) fn zrbvtce_kit_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the crate stands two directories below the repository root")
        .to_path_buf()
}

/// The kit's constants module as this repository carries it.
fn zrbvtce_kit_module() -> String {
    std::fs::read_to_string(zrbvtce_kit_root().join("Tools/rbk/rbc0/rbcc_constants.sh"))
        .expect("the kit's constants module must be readable")
}

/// Three numbers joined by dots pass, zero among them; a missing or a fourth
/// number, a number opening on a zero, a letter, a sign, a space, a digit of
/// another script and an empty name each refuse.
#[test]
fn rbvtce_public_name_shape() {
    for name in ["0.4.0", "1.0.0", "0.0.0", "10.20.30", ZRBVTCE_NAME] {
        assert_eq!(rbvcex_name_shape(name), Ok(()), "{} must pass", name);
    }
    for name in [
        "",
        "1",
        "1.2",
        "1.2.3.4",
        "01.2.3",
        "1.02.3",
        "1.2.00",
        "v1.2.3",
        "1.2.3-rc1",
        "1..3",
        ".1.2",
        "1.2.",
        "1.-2.3",
        "1.+2.3",
        " 1.2.3",
        "1.2.3 ",
        "1,2,3",
        "1.2.\u{0663}",
        "main",
    ] {
        let refusal = rbvcex_name_shape(name).expect_err(name);
        assert!(
            refusal.contains("three numbers joined by dots"),
            "the refusal of '{}' does not say the shape: {}",
            name,
            refusal, //
        );
    }
}

/// The refs of the scratch stand-in, read as the gate reads the base.
fn zrbvtce_base_refs(s: &zrbvtce_Scratch) -> Vec<(String, String)> {
    zrbvtce_reads(
        &zrbvtce_str(&s.standin),
        &zrbvtce_str(&s.public),
        &s.root, //
    )
    .0
    .expect("the scratch base must read")
}

/// The base holding the name as a tag or as a branch refuses it, at whatever
/// commit; a base holding neither, or only names the name is part of, passes.
#[test]
fn rbvtce_public_name_held_by_the_base_refuses() {
    let s = zrbvtce_scratch("held");
    zrbvtce_plant(&s, &s.first, "refs/heads/main");
    let judge = || {
        let refs = zrbvtce_base_refs(&s);
        rbvcex_name_free(&refs, ZRBVTCE_NAME, None, "scratch base")
    };
    assert_eq!(judge(), Ok(()), "a base holding no tag must pass");
    for near in [
        "refs/tags/17.8.9",
        "refs/tags/7.8.90",
        "refs/heads/7.8.9-next",
    ] {
        zrbvtce_plant(&s, &s.first, near);
        assert_eq!(judge(), Ok(()), "{} is another name", near);
    }
    let tag = format!(
        "refs/tags/{}",
        ZRBVTCE_NAME, //
    );
    zrbvtce_plant(&s, &s.second, &tag);
    let refusal = judge().expect_err("a held tag must refuse");
    assert!(
        refusal.contains("already holds 7.8.9 as a tag") && refusal.contains(&s.second),
        "the tag's refusal names neither it nor its commit: {}",
        refusal, //
    );
    std::fs::remove_dir_all(&s.root).expect("scratch root must be removable");

    let s = zrbvtce_scratch("held_branch");
    zrbvtce_plant(&s, &s.first, "refs/heads/main");
    zrbvtce_plant(&s, &s.first, "refs/heads/7.8.9");
    let refs = zrbvtce_base_refs(&s);
    for tip in [None, Some(s.first.as_str())] {
        let refusal = rbvcex_name_free(&refs, ZRBVTCE_NAME, tip, "scratch base")
            .expect_err("a held branch must refuse");
        assert!(
            refusal.contains("already holds 7.8.9 as a branch"),
            "the branch's refusal does not name it: {}",
            refusal, //
        );
    }
    std::fs::remove_dir_all(&s.root).expect("scratch root must be removable");
}

/// The cut writes the name on the kit's one line and changes no other byte, and
/// refuses a module carrying no such line or two.
#[test]
fn rbvtce_the_written_constant_carries_the_name() {
    let module = zrbvtce_kit_module();
    let written = zrbvcex_name_written(&module, ZRBVTCE_NAME).expect("the kit's module must take");
    assert_eq!(zrbvcex_name_read(&written), Ok(ZRBVTCE_NAME.to_string()));
    let changed: Vec<(&str, &str)> = module
        .lines()
        .zip(written.lines())
        .filter(|(was, is)| was != is)
        .collect();
    assert_eq!(changed.len(), 1, "one line must change: {:?}", changed);
    assert_eq!(changed[0].1, zrbvtce_name_line(ZRBVTCE_NAME));
    assert_eq!(module.lines().count(), written.lines().count());
    assert_eq!(
        module.ends_with('\n'),
        written.ends_with('\n'),
        "the module's last byte must stand",
    );

    let none = module.replace("readonly RBCC_olympiad_name=", "readonly RBCC_other=");
    let two = format!(
        "{}{}\n",
        module,
        zrbvtce_name_line("1.1.1"), //
    );
    for (text, count) in [(none, "0 line(s)"), (two, "2 line(s)")] {
        let refusal =
            zrbvcex_name_written(&text, ZRBVTCE_NAME).expect_err("not exactly one must refuse");
        assert!(
            refusal.contains(count),
            "the refusal lacks '{}': {}",
            count,
            refusal, //
        );
    }
}

/// The address the kit's own bash builds from the module the cut wrote names the
/// candidate's own public name, in the README's address and in a linked term,
/// which opens its own page beside that README.
#[test]
fn rbvtce_the_built_address_carries_the_name() {
    let (root, _, _) = zrbvtce_staged_scratch("address");
    let written = zrbvcex_name_written(&zrbvtce_kit_module(), ZRBVTCE_NAME)
        .expect("the kit's module must take");
    let module = root.join("rbcc_constants.sh");
    std::fs::write(&module, written).expect("scratch module must be writable");
    let kit = zrbvtce_kit_root();
    let script = "set -euo pipefail\n\
         unset BURD_BURD_FILE\n\
         source \"$1/Tools/buk/buc0/buc_command.sh\"\n\
         source \"$1/Tools/buk/buy0/buym_yelp.sh\"\n\
         source \"$2\"\n\
         source \"$1/Tools/rbk/rby0/rbyc_common.sh\"\n\
         buym_plain\n\
         RBRR_PUBLIC_DOCS_URL=''\n\
         zrbyc_kindle\n\
         printf '%s\\n' \"${RBYC_README_URL}\" \"${RBYC_DEPOT}\" \"${RBCG_RBSGI_DEPOT_MASCARON_PAGE}\" \"${RBCG_RBSGI_DEPOT_MASCARON_FRAGMENT}\"\n";
    let got = crate::rbvcer_run::rbvcer_capture(
        "bash",
        &[
            "-c",
            script,
            "bash",
            &zrbvtce_str(&kit),
            &zrbvtce_str(&module),
        ],
        &kit,
    );
    assert_eq!(got.code, 0, "the kit's bash failed: {}", got.stderr);
    let base = "https://github.com/scaleinv/recipebottle/blob/7.8.9/";
    let address = format!(
        "{}README.md",
        base, //
    );
    let lines: Vec<&str> = got.stdout.lines().collect();
    assert_eq!(lines.first().copied(), Some(address.as_str()));
    let page = lines.get(2).copied().unwrap_or_default();
    let fragment = lines.get(3).copied().unwrap_or_default();
    assert!(
        !page.is_empty() && !fragment.is_empty(),
        "the linked term's constants hold no page or no fragment: {:?}",
        lines
    );
    assert!(
        lines.get(1).is_some_and(|l| l.contains(&format!(
            "{}{}#{}",
            base,
            page,
            fragment, //
        ))),
        "the linked term does not open the candidate's own page: {:?}",
        lines, //
    );
    std::fs::remove_dir_all(&root).expect("scratch root must be removable");
}

/// The freshness re-cut's name is read off the standing regulus's commit: a
/// working file changed after the cut does not move it.
#[test]
fn rbvtce_the_standing_name_is_the_committed_one() {
    let (root, repo, global) = zrbvtce_staged_scratch("standing");
    let module = repo.join("Tools/rbk/rbc0/rbcc_constants.sh");
    std::fs::create_dir_all(module.parent().expect("the module has a directory"))
        .expect("scratch kit directory must be creatable");
    let write = |name: &str| {
        let text = zrbvcex_name_written(&zrbvtce_kit_module(), name).expect("the module must take");
        std::fs::write(&module, text).expect("scratch module must be writable");
    };
    write(ZRBVTCE_NAME);
    zrbvtce_git(&repo, &["add", "--all"], &global);
    zrbvtce_git(&repo, &["commit", "-q", "-m", "candidate"], &global);
    write("9.9.9");
    assert_eq!(rbvcex_standing_name(&repo, &root), ZRBVTCE_NAME);
    std::fs::remove_dir_all(&root).expect("scratch root must be removable");
}

/// The cut's own refusal where the candidate carries nothing, spelled here as
/// the independent oracle.
const ZRBVTCE_NO_CHANGE: &str = "the candidate carries no change against the base";

/// A scratch root under the crate's build directory, holding a scratch global
/// and one working repository on main with nothing in it.
pub(crate) fn zrbvtce_staged_scratch(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after the epoch")
        .as_nanos();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!(
            "rbvtce_staged_{}_{}_{}",
            tag,
            std::process::id(),
            nanos, //
        ));
    let repo = root.join("repo");
    std::fs::create_dir_all(&repo).expect("scratch repository must be creatable");
    let global = root.join("global.gitconfig");
    std::fs::write(
        &global,
        "[user]\n\tname = rbvtce\n\temail = rbvtce@example.invalid\n[init]\n\tdefaultBranch = main\n",
    )
    .expect("scratch global must be writable");
    zrbvtce_git(&repo, &["init", "-q", "-b", "main"], &global);
    (root, repo, global)
}

/// The staged reading over the scratch repository, judged.
fn zrbvtce_staged(root: &Path, repo: &Path) -> Result<(), String> {
    zrbvcex_staged_verdict(&zrbvcex_staged_reads(&zrbvtce_str(repo), root))
}

/// A candidate equal to its base refuses in the plain words ahead of the
/// commit; a staged change atop a commit passes, and so does a staged file
/// on an empty base, the unborn branch.
#[test]
fn rbvtce_cut_refuses_a_candidate_with_no_change() {
    let (root, repo, global) = zrbvtce_staged_scratch("based");
    std::fs::write(repo.join("README.md"), "first\n").expect("scratch file must be writable");
    zrbvtce_git(&repo, &["add", "README.md"], &global);
    zrbvtce_git(&repo, &["commit", "-q", "-m", "first"], &global);
    zrbvtce_git(&repo, &["add", "--all"], &global);
    let refusal = zrbvtce_staged(&root, &repo).expect_err("nothing staged must refuse");
    assert!(
        refusal.contains(ZRBVTCE_NO_CHANGE),
        "the refusal lacks '{}': {}",
        ZRBVTCE_NO_CHANGE,
        refusal, //
    );
    std::fs::write(repo.join("README.md"), "second\n").expect("scratch file must be writable");
    zrbvtce_git(&repo, &["add", "--all"], &global);
    assert_eq!(zrbvtce_staged(&root, &repo), Ok(()));
    std::fs::remove_dir_all(&root).expect("scratch root must be removable");

    let (root, repo, global) = zrbvtce_staged_scratch("unborn");
    std::fs::write(repo.join("README.md"), "first\n").expect("scratch file must be writable");
    zrbvtce_git(&repo, &["add", "--all"], &global);
    assert_eq!(zrbvtce_staged(&root, &repo), Ok(()));
    std::fs::remove_dir_all(&root).expect("scratch root must be removable");
}
