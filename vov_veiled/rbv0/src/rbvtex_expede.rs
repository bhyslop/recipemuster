// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// Author: Brad Hyslop <bhyslop@scaleinvariant.org>
//
// RBVTEX — the cut's two builds. What the parcel carries, read off the ship
// table; the refusal where no parcel engine stands; the removal of what an
// install lays that never ships; and the comparison that refuses two builds
// that are not one tree. The scratch repositories stand under the crate's own
// ignored build directory, every git call the hurdle makes scrubbed as the
// essai hurdles' own are.

use std::path::{
    Path,
    PathBuf, //
};

use brp::brprs_scrivener::brprs_program_write;

use crate::rbvcem_perambulation::{
    rbvcem_Disposition,
    RBVCEM_ROWS, //
};
use crate::rbvcex_expede::{
    zrbvcex_Index,
    zrbvcex_Kit,
    zrbvcex_base_inventory,
    zrbvcex_carried_kits,
    zrbvcex_engine_verdict,
    zrbvcex_index_reads,
    zrbvcex_is_carried,
    zrbvcex_one_tree_verdict,
    zrbvcex_remove_withheld,
    RBVCEX_ENGINE_HEEL,
    RBVCEX_ENGINE_PATH, //
};
use crate::rbvtce_essai::{
    zrbvtce_git,
    zrbvtce_kit_root,
    zrbvtce_staged_scratch,
    zrbvtce_str, //
};

/// Write a file beneath a scratch root, its directories made.
fn zrbvtex_plant(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().expect("a planted path has a directory"))
        .expect("scratch directory must be creatable");
    std::fs::write(path, body).expect("scratch file must be writable");
}

// ── What the parcel carries ─────────────────────────────────

/// The ship table's rows yield the three kits the public tree carries, each with
/// the prefix its name opens with, and no row reaching inside one is taken for
/// a kit.
#[test]
fn rbvtex_the_parcel_carries_the_three_shipping_kits() {
    let kit = |name: &str, prefix: &str| zrbvcex_Kit {
        name: name.to_string(),
        prefix: prefix.to_string(),
    };
    let kits = zrbvcex_carried_kits();
    let expected = [kit("buk", "bu"), kit("rbk", "rb"), kit("brk", "br")];
    assert_eq!(kits.len(), expected.len(), "{:?}", kits);
    for want in &expected {
        assert!(kits.contains(want), "{:?} lacks {:?}", kits, want);
    }

    for inside in ["Tools/buk/README.md", "Tools/rbk/rbz0/rbz_zipper.sh"] {
        assert!(zrbvcex_is_carried(inside, &kits), "{}", inside);
    }
    for outside in [
        "README.md",
        "Tools/bkk/bk0/bkw_workbench.sh",
        "Tools/buk",
        "Toolshed/buk/README.md",
        "tt/buw-SI.StationInit.sh",
    ] {
        assert!(!zrbvcex_is_carried(outside, &kits), "{}", outside);
    }
}

// ── The engine's standing ───────────────────────────────────

/// An absent engine refuses naming the door that builds it; a standing one
/// passes.
#[test]
fn rbvtex_an_absent_engine_refuses_naming_its_heel() {
    let (root, repo, _) = zrbvtce_staged_scratch("engine");
    let engine = repo.join(RBVCEX_ENGINE_PATH);
    let refusal = zrbvcex_engine_verdict(&engine).expect_err("an absent engine must refuse");
    assert!(
        refusal.contains("tt/bkw-h.Heel.sh bpen_app"),
        "the refusal names no heel: {}",
        refusal, //
    );
    zrbvtex_plant(&repo, RBVCEX_ENGINE_PATH, "engine");
    assert_eq!(zrbvcex_engine_verdict(&engine), Ok(()));
    std::fs::remove_dir_all(&root).expect("scratch root must be removable");
}

/// The path the cut runs is the residence and byname the weaned collar
/// declares, and the door the refusal names is one this tree carries, handed
/// that collar.
#[test]
fn rbvtex_the_engine_stands_where_its_collar_says() {
    let kit = zrbvtce_kit_root();
    let (door, collar) = RBVCEX_ENGINE_HEEL
        .split_once(' ')
        .expect("the heel is a door and a collar");
    assert!(kit.join(door).is_file(), "no door stands at {}", door);
    let declared = std::fs::read_to_string(
        kit.join("rbmm_moorings/bkd_weaned")
            .join(collar)
            .join("bkrr.env"),
    )
    .expect("the weaned collar must be readable");
    let value = |field: &str| {
        let open = format!(
            "{}=\"",
            field, //
        );
        declared
            .lines()
            .find_map(|line| line.strip_prefix(&open)?.strip_suffix('"'))
            .unwrap_or_else(|| panic!("the collar declares no {}", field))
    };
    assert_eq!(
        RBVCEX_ENGINE_PATH,
        format!(
            "{}/{}",
            value("BKRR_RESIDENCE"),
            value("BKRR_BYNAME"), //
        ),
    );
}

// ── What the public history already holds ────────────────────

/// A withheld path the public history stores in three versions is inventoried
/// once, a second withheld path beside it once, and a shipped path never.
#[test]
fn rbvtex_the_inventory_counts_a_path_once() {
    let graph: Vec<String> = [
        "podman-gateway-proposal.md",
        "README.md",
        "podman-gateway-proposal.md",
        "RELEASE.md",
        "README.md",
        "podman-gateway-proposal.md",
    ]
    .iter()
    .map(|path| path.to_string())
    .collect();
    assert_eq!(
        zrbvcex_base_inventory(&graph),
        ["podman-gateway-proposal.md", "RELEASE.md"], //
    );
}

// ── What leaves the clone ───────────────────────────────────

/// Each file the table withholds from inside a carried kit, beside a sibling in
/// the same directory that ships.
const ZRBVTEX_WITHHELD_IN_KITS: [(&str, &str); 3] = [
    (
        "Tools/buk/buai0/buais_oikoumene.md",
        "Tools/buk/buai0/buais_buk.md",
    ),
    ("Tools/brk/bpe0/src/main.rs", "Tools/brk/brp0/src/lib.rs"),
    (
        "Tools/brk/bkd_brood/bpen_app/bkrr.env",
        "Tools/brk/bkd_brood/brpn_suite/bkrr.env",
    ),
];

/// What an install lays that never ships is gone after the removal, its emptied
/// directories with it, while each shipped sibling stands byte for byte and
/// the repository's own directory is never entered.
#[test]
fn rbvtex_nothing_withheld_outlives_the_removal() {
    let kits = zrbvcex_carried_kits();
    for (row, disposition) in RBVCEM_ROWS {
        if *disposition == rbvcem_Disposition::Withhold && zrbvcex_is_carried(row, &kits) {
            assert!(
                ZRBVTEX_WITHHELD_IN_KITS
                    .iter()
                    .any(|(withheld, _)| withheld.starts_with(row)),
                "no withheld file is planted for the row {}",
                row, //
            );
        }
    }

    let (root, repo, global) = zrbvtce_staged_scratch("removal");
    for (withheld, shipped) in ZRBVTEX_WITHHELD_IN_KITS {
        zrbvtex_plant(&repo, withheld, "withheld");
        zrbvtex_plant(&repo, shipped, "shipped");
    }
    zrbvtex_plant(&repo, ".vvm/vvmt_tamga.json", "{}");
    std::fs::create_dir_all(repo.join(".claude/commands")).expect("directory must be creatable");
    zrbvtex_plant(&repo, ".git/planted/withheld", "the repository's own");

    let gone = zrbvcex_remove_withheld(&repo).expect("every planted path is judged");
    let mut expected: Vec<String> = ZRBVTEX_WITHHELD_IN_KITS
        .iter()
        .map(|(withheld, _)| withheld.to_string())
        .collect();
    expected.push(".vvm/vvmt_tamga.json".to_string());
    expected.sort();
    assert_eq!(gone, expected);
    for (withheld, shipped) in ZRBVTEX_WITHHELD_IN_KITS {
        assert!(!repo.join(withheld).exists(), "{} still stands", withheld);
        assert_eq!(
            std::fs::read_to_string(repo.join(shipped)).ok().as_deref(),
            Some("shipped"),
            "{} did not stand",
            shipped, //
        );
    }
    for dir in [".vvm", ".claude", "Tools/brk/bpe0"] {
        assert!(!repo.join(dir).exists(), "{} still stands", dir);
    }
    assert!(repo.join(".git/planted/withheld").is_file());

    // Staged, the clone holds the shipped siblings and nothing else.
    zrbvtce_git(&repo, &["add", "--all"], &global);
    let staged = zrbvtce_git(&repo, &["ls-files"], &global);
    let mut siblings: Vec<&str> = ZRBVTEX_WITHHELD_IN_KITS.iter().map(|(_, s)| *s).collect();
    siblings.sort();
    assert_eq!(staged.lines().collect::<Vec<&str>>(), siblings);
    std::fs::remove_dir_all(&root).expect("scratch root must be removable");
}

/// A laid file no row judges is neither kept nor removed in silence: the
/// removal refuses, naming it.
#[test]
fn rbvtex_an_unjudged_laid_path_refuses() {
    let (root, repo, _) = zrbvtce_staged_scratch("unjudged");
    zrbvtex_plant(&repo, "unruled/file.txt", "laid");
    let refusal = zrbvcex_remove_withheld(&repo).expect_err("an unjudged path must refuse");
    assert!(refusal.contains("unruled/file.txt"), "{}", refusal);
    std::fs::remove_dir_all(&root).expect("scratch root must be removable");
}

// ── The two builds are one tree ─────────────────────────────

/// A scratch build: three files, one of them executable, staged on an empty
/// base, after `change` has had its way with the working tree.
fn zrbvtex_build(tag: &str, change: impl Fn(&Path)) -> (PathBuf, zrbvcex_Index) {
    let (root, repo, global) = zrbvtce_staged_scratch(tag);
    for name in ["content.txt", "presence with a space.txt"] {
        zrbvtex_plant(&repo, name, name);
    }
    brprs_program_write(&repo.join("mode.sh"), ZRBVTEX_MODE_BODY.as_bytes())
        .expect("scratch program must be writable");
    change(&repo);
    zrbvtce_git(&repo, &["add", "--all"], &global);
    let index =
        zrbvcex_index_reads(&zrbvtce_str(&repo), &root).expect("a staged index must be readable");
    (root, index)
}

/// The scratch program's body, alike in every build, so its mode alone can part
/// two of them.
const ZRBVTEX_MODE_BODY: &str = "#!/bin/bash\n";

/// Lay the scratch program again as a plain file, its bytes the same.
fn zrbvtex_disarm(repo: &Path) {
    let path = repo.join("mode.sh");
    std::fs::remove_file(&path).expect("scratch program must go");
    std::fs::write(&path, ZRBVTEX_MODE_BODY).expect("scratch file must be writable");
}

/// Two builds alike pass, and a difference of content, of mode and of presence
/// on either side each refuses naming its own path and how it differs, and no
/// path that agrees.
#[test]
fn rbvtex_two_builds_that_differ_refuse_naming_each_path() {
    let (first, by_parcel) = zrbvtex_build("one", |_| {});
    let (second, alike) = zrbvtex_build("alike", |_| {});
    assert_eq!(by_parcel, alike);
    assert_eq!(zrbvcex_one_tree_verdict(&by_parcel, &alike), Ok(()));

    let (third, differing) = zrbvtex_build("differing", |repo| {
        std::fs::write(repo.join("content.txt"), "other").expect("file must be writable");
        zrbvtex_disarm(repo);
        std::fs::remove_file(repo.join("presence with a space.txt")).expect("file must go");
        std::fs::write(repo.join("added.txt"), "added").expect("file must be writable");
    });
    let refusal = zrbvcex_one_tree_verdict(&by_parcel, &differing)
        .expect_err("two trees that differ must refuse");
    for line in [
        "content.txt: differs in content",
        "mode.sh: differs in mode, 100755 by parcel and 100644 by the copier",
        "presence with a space.txt: stands in the parcel's build alone",
        "added.txt: stands in the copier's build alone",
        "4 path(s) differ",
        by_parcel.tree.as_str(),
        differing.tree.as_str(),
    ] {
        assert!(
            refusal.contains(line),
            "the refusal lacks '{}': {}",
            line,
            refusal, //
        );
    }

    let (fourth, one) = zrbvtex_build("one-path", zrbvtex_disarm);
    let refusal = zrbvcex_one_tree_verdict(&by_parcel, &one).expect_err("a mode alone must refuse");
    assert!(refusal.contains("1 path(s) differ"), "{}", refusal);
    assert!(!refusal.contains("content.txt"), "{}", refusal);

    for root in [first, second, third, fourth] {
        std::fs::remove_dir_all(&root).expect("scratch root must be removable");
    }
}
