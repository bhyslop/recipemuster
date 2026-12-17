// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// Author: Brad Hyslop <bhyslop@scaleinvariant.org>
//
// RBVTEM — the perambulation's self-proofs, ported from the retired theurge
// fixture when the cut was absorbed (the 260718 re-ruling). They, not a green
// cohobation, are what prove the sweep — the 292-MiB catch: clean tip, leaking
// history.
//
//   TOTALITY  every tracked path is ruled ship or withhold, and every row
//             rules on something. Not that the ruling is right — that is the
//             operator's judgment, and no test can hold it — but that the
//             ruling EXISTS, for every path, before a regulus is cut.
//
//   SWEEP     the object-graph sweep catches a planted withheld path and
//             stays silent on a clean list. A sweep that cannot catch a
//             planted leak cannot be trusted to catch a real one, and a sweep
//             that reddens on a clean list would be worked around in a week.
//
//   PUNCTUATION  the withheld release procedure carries no em-dash, the
//             shipped renders' check standing in the pyx fixture.
//
// The tracked set is derived from git at test time, never from a list: the
// judgment is against what the repository actually carries at this commit.

use std::process::Command;

use crate::rbvcem_perambulation::{
    rbvcem_Disposition,
    rbvcem_dead_rows,
    rbvcem_judge,
    rbvcem_shipped,
    rbvcem_sweep,
    rbvcem_unjudged,
    rbvcem_validate,
    RBVCEM_ROWS, //
};

/// The maintainer repo root, from git, anchored on the crate directory (tests
/// run with an arbitrary cwd). Panics, not fatals — a fatal would exit the
/// whole test harness.
fn zrbvtem_root() -> String {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let out = Command::new("git")
        .args(["-C", manifest_dir, "rev-parse", "--show-toplevel"])
        .output()
        .expect("cannot launch git");
    assert!(
        out.status.success(),
        "git rev-parse --show-toplevel failed: {}",
        String::from_utf8_lossy(&out.stderr), //
    );
    let root = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert!(
        !root.is_empty(),
        "git returned an empty repository root", //
    );
    root
}

/// Every path the maintainer repo tracks at this commit, read from git.
fn zrbvtem_tracked() -> Vec<String> {
    let root = zrbvtem_root();

    let out = Command::new("git")
        .args(["-C", &root, "ls-files"])
        .output()
        .expect("cannot launch git");
    assert!(
        out.status.success(),
        "git ls-files failed: {}",
        String::from_utf8_lossy(&out.stderr), //
    );
    let tracked: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.to_string())
        .collect();
    assert!(
        !tracked.is_empty(),
        "no tracked paths — the perambulation has nothing to judge", //
    );
    tracked
}

// ── The withheld procedure's punctuation ────────────────────

/// The rendered release procedure carries no em-dash (U+2014). The shipped
/// pyx fixture holds the shipped renders to the same and never names a withheld
/// file, so this withheld one is held here, read from the root that every
/// judgment in this module reads.
#[test]
fn rbvtem_release_procedure_carries_no_em_dash() {
    let path = std::path::Path::new(&zrbvtem_root()).join("RELEASE.md");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "cannot read {}: {}",
            path.display(),
            e, //
        )
    });
    let dashed: Vec<String> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains('\u{2014}'))
        .map(|(index, _)| format!("RELEASE.md:{}", index + 1))
        .collect();
    assert!(
        dashed.is_empty(),
        "{} line(s) carry an em-dash (U+2014); rewrite each at its source and render again:\n{}",
        dashed.len(),
        dashed.join("\n"), //
    );
}

// ── The totality proof ──────────────────────────────────────

/// Every tracked path is judged, and every row judges something. The
/// completeness case: it does not ask whether the ruling is right, only that
/// it was made.
#[test]
fn rbvtem_totality() {
    rbvcem_validate(RBVCEM_ROWS).expect("the perambulation table is malformed");

    let tracked = zrbvtem_tracked();

    let unruled = rbvcem_unjudged(&tracked);
    assert!(
        unruled.is_empty(),
        "{} tracked path(s) unjudged — rule each ship or withhold in the perambulation table:\n{}",
        unruled.len(),
        unruled.join("\n"), //
    );

    let dead = rbvcem_dead_rows(&tracked);
    let dead_lines: Vec<String> = dead
        .iter()
        .map(|(prefix, disposition)| {
            format!(
                "{}|{}",
                prefix,
                disposition, //
            )
        })
        .collect();
    assert!(
        dead.is_empty(),
        "{} perambulation row(s) judge no tracked path — stale, or shadowed by a longer row:\n{}",
        dead.len(),
        dead_lines.join("\n"), //
    );

    // The judgment ships something and withholds something — a table that has
    // drifted into either extreme is lying about the tree.
    let ship_count = rbvcem_shipped(&tracked).len();
    assert!(
        ship_count > 0,
        "the perambulation ships nothing", //
    );
    assert!(
        ship_count < tracked.len(),
        "the perambulation withholds nothing", //
    );
}

// ── The planted-leak sweep proof ────────────────────────────

/// The planted paths, and the clean ones. Both are ordinary repo paths named
/// structurally — a veiled spec, an operator study, the operator's own kit, a
/// withheld tabtarget — against a delivered face that must pass untouched. The
/// veiled-spec datum carries a SYNTHETIC basename: what it exercises is the
/// tree row at the root, which is a property of the directory and not of any
/// document sitting in it. The utilities kit's estate-geography text below is
/// the longest-wins override in this list — a withheld file inside a shipping
/// directory. The study datum pairs with the root README below: same
/// basename, opposite verdict, so the directory grain is what is being read
/// and not the filename.
const ZRBVTEM_SWEEP_PLANTED: &[&str] = &[
    "vov_veiled/planted-spec.adoc",
    "Study/study-model-prompt-tuning/README.md",
    "Tools/vslk/vslw_workbench.sh",
    "tt/rbw-MZ.MarshalZeroes.sh",
    "Tools/buk/buai0/buais_oikoumene.md", //
];
const ZRBVTEM_SWEEP_CLEAN: &[&str] = &[
    "README.md",
    "LICENSE",
    "Tools/rbk/rba0/rbau_auth.sh",
    "Tools/buk/buc_command.sh",
    "tt/rbw-cC.Zarnell.tadmor.sh",
    "tt/rbw-mR.PayorRazesManor.sh",
    "rbmm_moorings/rben_fdkyclk/fdkyclk-asserter-key.pem", //
];

#[test]
fn rbvtem_sweep_catches_planted_leaks() {
    let dirty: Vec<String> = ZRBVTEM_SWEEP_PLANTED
        .iter()
        .chain(ZRBVTEM_SWEEP_CLEAN.iter())
        .map(|p| p.to_string())
        .collect();
    let leaks = rbvcem_sweep(&dirty);

    for planted in ZRBVTEM_SWEEP_PLANTED {
        assert!(
            leaks.iter().any(|leak| leak == planted),
            "the sweep did not catch planted withheld path {} — it would ride a {}",
            planted,
            crate::rbvgeb_breviary::RBVGEB_REGULUS_BASE, //
        );
    }
    for clean in ZRBVTEM_SWEEP_CLEAN {
        assert!(
            !leaks.iter().any(|leak| leak == clean),
            "the sweep reddened on shipped path {} — a sweep that cries wolf gets disabled",
            clean, //
        );
    }
}

#[test]
fn rbvtem_sweep_silent_on_clean_list() {
    let clean: Vec<String> = ZRBVTEM_SWEEP_CLEAN.iter().map(|p| p.to_string()).collect();
    let leaks = rbvcem_sweep(&clean);
    assert!(
        leaks.is_empty(),
        "the sweep reddened on a clean list: {}",
        leaks.join(", "), //
    );
}

// ── The matcher's own grains ────────────────────────────────

/// Longest-wins across the three grains: the withheld harbinger outranks its
/// shipping kit, the marshal stem outranks the shipped tabtarget family, and
/// an unjudged root is None — never a default in either direction. The veiled
/// tree probes the root tree row itself, which outranks nothing: standing
/// outside every kit is exactly what the relocation bought.
#[test]
fn rbvtem_matcher_longest_wins() {
    let veiled = rbvcem_judge("vov_veiled/anything.rs");
    assert!(
        matches!(veiled, Some((rbvcem_Disposition::Withhold, _))),
        "the veiled tree is withheld", //
    );

    let harbinger = rbvcem_judge("Tools/rbk/rbl0/rblm_harbinger.sh");
    assert!(
        matches!(harbinger, Some((rbvcem_Disposition::Withhold, _))),
        "the {} must outrank the shipping kit",
        crate::rbvgeb_breviary::RBVGEB_HARBINGER_BASE, //
    );

    let shipped_code = rbvcem_judge("Tools/rbk/rba0/rbau_auth.sh");
    assert!(
        matches!(shipped_code, Some((rbvcem_Disposition::Ship, _))),
        "the delivered kit ships", //
    );

    let marshal_tt = rbvcem_judge("tt/rbw-MZ.MarshalZeroes.sh");
    assert!(
        matches!(marshal_tt, Some((rbvcem_Disposition::Withhold, _))),
        "the marshal stem must outrank tt/rbw-", //
    );

    let hierophant_tt = rbvcem_judge("tt/rbvw-e.Vornick.sh");
    assert!(
        matches!(hierophant_tt, Some((rbvcem_Disposition::Withhold, _))),
        "the {} stem is withheld",
        crate::rbvgeb_breviary::RBVGEB_HIEROPHANT_BASE, //
    );

    let shipped_tt = rbvcem_judge("tt/rbw-cC.Zarnell.tadmor.sh");
    assert!(
        matches!(shipped_tt, Some((rbvcem_Disposition::Ship, _))),
        "the shipped tabtarget family ships", //
    );

    let raze_tt = rbvcem_judge("tt/rbw-mR.PayorRazesManor.sh");
    assert!(
        matches!(raze_tt, Some((rbvcem_Disposition::Ship, _))),
        "the door that deletes the manor's workforce pool ships", //
    );

    let floor_crate = rbvcem_judge("Tools/brk/brp0/src/lib.rs");
    assert!(
        matches!(floor_crate, Some((rbvcem_Disposition::Ship, _))),
        "the bash Rust kit ships its floor crate while the kennel is withheld", //
    );

    let parcel_engine = rbvcem_judge("Tools/brk/bpe/src/main.rs");
    assert!(
        matches!(parcel_engine, Some((rbvcem_Disposition::Withhold, _))),
        "the bash Rust kit withholds the parcel engine", //
    );

    let engine_collar = rbvcem_judge("Tools/brk/bkd_brood/bpen_suite/bkrr.env");
    assert!(
        matches!(engine_collar, Some((rbvcem_Disposition::Withhold, _))),
        "the bash Rust kit withholds the parcel engine's collars", //
    );

    let kennel = rbvcem_judge("Tools/bkk/bk0/bkw_workbench.sh");
    assert!(
        matches!(kennel, Some((rbvcem_Disposition::Withhold, _))),
        "the kennel kit is withheld", //
    );

    let parcel_kit = rbvcem_judge("Tools/bpk/bpi_install.sh");
    assert!(
        matches!(parcel_kit, Some((rbvcem_Disposition::Withhold, _))),
        "the parcel kit is withheld", //
    );

    let kennel_tt = rbvcem_judge("tt/bkw-w.Whistle.sh");
    assert!(
        matches!(kennel_tt, Some((rbvcem_Disposition::Withhold, _))),
        "the kennel's doors are withheld", //
    );

    assert!(
        rbvcem_judge("no-such-root/file.txt").is_none(),
        "an unjudged path must be None, not a default", //
    );
}

/// The utilities kit's estate-geography agent text is withheld at file grain, and
/// its sibling agent text beside it still ships. Totality stays green with the
/// row in the table, which proves the row wins for a tracked path.
#[test]
fn rbvtem_estate_geography_text_is_withheld() {
    let geography = rbvcem_judge("Tools/buk/buai0/buais_oikoumene.md");
    assert!(
        matches!(geography, Some((rbvcem_Disposition::Withhold, _))),
        "the estate-geography text must be withheld", //
    );
    let sibling = rbvcem_judge("Tools/buk/buai0/buais_buk.md");
    assert!(
        matches!(sibling, Some((rbvcem_Disposition::Ship, _))),
        "the kit's other agent text must still ship", //
    );
}

// ── The table's structural invariants ───────────────────────

/// The enrollment-time checks the bash table ran, held as validation: an
/// empty prefix would match every path; a duplicate prefix would tie-break by
/// table order — the shadowing the longest-wins rule exists to abolish.
#[test]
fn rbvtem_validate_refuses_malformed_tables() {
    use rbvcem_Disposition::{
        Ship,
        Withhold, //
    };

    rbvcem_validate(&[]).expect("an empty table is structurally valid");
    rbvcem_validate(&[("a/", Ship), ("b/", Withhold)]).expect("a well-formed table validates");

    assert!(
        rbvcem_validate(&[("", Ship)]).is_err(),
        "an empty prefix must refuse", //
    );
    assert!(
        rbvcem_validate(&[("a/", Ship), ("a/", Withhold)]).is_err(),
        "a duplicate prefix must refuse", //
    );
}
