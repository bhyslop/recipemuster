// Copyright 2026 Scale Invariant, Inc.
// SPDX-License-Identifier: Apache-2.0
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// Author: Brad Hyslop <bhyslop@scaleinvariant.org>
//
// RBTDRO — gauntlet onboarding-sequence fixture (§3 of release qualification)
//
// Each case walks the operator-facing onboarding handbook track for one
// vessel-construction mode, invoking the handbook's prescribed tabtargets
// in the prescribed order. Case order and per-case docs live with the
// functions below; the registered order is the source of truth (see the
// `RBTCGO_CASES_ONBOARDING_SEQUENCE` array).
//
// Disposition: StateProgressing. Build-only — no charge, no test. Cases stop
// when each handbook-prescribed hallmark lands in GAR. Per-case precondition
// probes enable a-la-carte single-case rerun.
//
// conclave_reliquary yokes the reliquary touchmark into vessel rbrv.env files
// and commits. Downstream cases verify it ran by reading RBRV_RELIQUARY from
// a stable yoked vessel's rbrv.env — no out-of-source-tree scratch state.

use std::io::{
    BufRead,
    BufReader, //
};
use std::path::{
    Path,
    PathBuf, //
};

use crate::rbtccc_crucible::rbtccc_with_ctx;
use crate::rbtccp_probe::{
    rbtccp_Probe,
    rbtccp_assert, //
};
use crate::rbtcee_case;
use crate::rbtcee_engine::{
    rbtcee_Case,
    rbtcee_Disposition,
    rbtcee_Fixture,
    rbtcee_Tariff,
    rbtcee_Verdict,
    rbtcee_commit_nameplates,
    rbtcee_commit_vessels,
    rbtcee_commit_vessels_all,
    rbtcee_config_set_field, //
};
use crate::rbtcei_invocation::{
    rbtcei_Context,
    rbtcei_gar_ref_categorical,
    rbtcei_gar_ref_fact,
    rbtcei_invoke_global,
    rbtcei_invoke_or_fail,
    rbtcei_ordain_capture,
    rbtcei_ordain_capture_full,
    rbtcei_read_burv_fact,
    RBTCEI_BURE_CONFIRM_KEY,
    RBTCEI_BURE_CONFIRM_SKIP, //
};
use crate::rbtcem_manifest::{
    RBTCEM_FIXTURE_KLUDGE_ORIGIN,
    RBTCEM_FIXTURE_KLUDGE_TADMOR,
    RBTCEM_FIXTURE_ONBOARDING_SEQUENCE, //
};
use crate::rbtcgp_patrol::{
    rbtcgp_docker_inspect,
    rbtcgp_docker_layers_capture,
    rbtcgp_docker_rmi,
    rbtcgp_rekon_basename_yes,
    RBTCGP_ARK_BASENAME_ABOUT,
    RBTCGP_ARK_BASENAME_ATTEST,
    RBTCGP_ARK_BASENAME_IMAGE,
    RBTCGP_ARK_BASENAME_POUCH,
    RBTCGP_ARK_BASENAME_VOUCH,
    RBTCGP_GAR_CATEGORY_HALLMARKS, //
};
use crate::rbtgeb_breviary::{
    RBTGEB_ARK_ABJURE_PEDIMENT,
    RBTGEB_ARK_KLUDGE_PEDIMENT,
    RBTGEB_ARK_PLUMB_COMPACT_PEDIMENT,
    RBTGEB_ARK_PLUMB_FULL_PEDIMENT,
    RBTGEB_ARK_SUMMON_PEDIMENT,
    RBTGEB_DIRECTOR_ANOINT_PEDIMENT,
    RBTGEB_DIRECTOR_FEOFF_PEDIMENT,
    RBTGEB_DIRECTOR_YOKE_PEDIMENT,
    RBTGEB_IMAGE_DELETE_HALLMARK_PEDIMENT,
    RBTGEB_IMAGE_REKON_PEDIMENT,
    RBTGEB_IMAGE_RETRIEVE_HALLMARK_PEDIMENT,
    RBTGEB_LODE_CONCLAVE_PEDIMENT,
    RBTGEB_LODE_ENSCONCE_PEDIMENT,
    RBTGEB_NAMEPLATE_MITRE_PEDIMENT,
    RBTGEB_RBOB_KLUDGE_BOTTLE_PEDIMENT,
    RBTGEB_RBOB_KLUDGE_SENTRY_PEDIMENT, //
};
use crate::rbtgec_consts::{
    RBTGEC_CONTAINER_BOTTLE,
    RBTGEC_CONTAINER_SENTRY,
    RBTGEC_RBRV_FILE,
    RBTGEC_VERB_ANOINT,
    RBTGEC_VERB_KLUDGE,
    RBTGEC_VERB_MITRE,
    RBTGEC_VERB_YOKE, //
};

// ── Vessel directories ────────────────────────────────────────

// Vessel dirs composed from the crate-canonical vessels dir (single source).
const RBTCGO_VESSEL_DIR_SENTRY_TETHER: &str = concat!(
    crate::rbtcee_vessels_dir!(),
    "/rbev_sentry_deb_tether", //
);
const RBTCGO_VESSEL_DIR_AIRGAP_FORGE: &str = concat!(
    crate::rbtcee_vessels_dir!(),
    "/rbev_bottle_ifrit_forge", //
);
const RBTCGO_VESSEL_DIR_AIRGAP_BOTTLE: &str = concat!(
    crate::rbtcee_vessels_dir!(),
    "/rbev_bottle_ifrit_airgap", //
);
const RBTCGO_VESSEL_DIR_PLANTUML: &str = concat!(
    crate::rbtcee_vessels_dir!(),
    "/rbev_bottle_plantuml", //
);
const RBTCGO_VESSEL_DIR_JUPYTER: &str = concat!(
    crate::rbtcee_vessels_dir!(),
    "/rbev_bottle_anthropic_jupyter", //
);
const RBTCGO_VESSEL_DIR_GRAFT: &str = concat!(
    crate::rbtcee_vessels_dir!(),
    "/rbev_graft_demo", //
);
const RBTCGO_VESSEL_DIR_BUSYBOX: &str = concat!(
    crate::rbtcee_vessels_dir!(),
    "/rbev_busybox", //
);

// ── Nameplate monikers ────────────────────────────────────────

const RBTCGO_NAMEPLATE_TADMOR: &str = "tadmor";
const RBTCGO_NAMEPLATE_CCYOLO: &str = "ccyolo";
const RBTCGO_NAMEPLATE_MORIAH: &str = "moriah";
const RBTCGO_NAMEPLATE_SRJCL: &str = "srjcl";
const RBTCGO_NAMEPLATE_PLUML: &str = "pluml";

// ── Consumer arrays ───────────────────────────────────────────

/// Nameplates that receive the sentry-tether hallmark from ordain-conjure.
const RBTCGO_CONSUMERS_SENTRY_TETHER: &[&str] = &[
    RBTCGO_NAMEPLATE_MORIAH,
    RBTCGO_NAMEPLATE_SRJCL,
    RBTCGO_NAMEPLATE_PLUML, //
];

/// Nameplates that receive the airgap-bottle hallmark from ordain-airgap.
const RBTCGO_CONSUMERS_AIRGAP_BOTTLE: &[&str] = &[RBTCGO_NAMEPLATE_MORIAH];

/// Nameplates that receive the plantuml-bottle hallmark from ordain-annex.
const RBTCGO_CONSUMERS_PLANTUML_BOTTLE: &[&str] = &[RBTCGO_NAMEPLATE_PLUML];

/// Nameplates that receive the jupyter-bottle hallmark from conjure-srjcl.
const RBTCGO_CONSUMERS_JUPYTER_BOTTLE: &[&str] = &[RBTCGO_NAMEPLATE_SRJCL];

// ── Hallmark-base locator construction ───────────────────────
//
// Used to compose the airgap-bottle's RBRV_IMAGE_1_ANCHOR after the forge
// hallmark is captured. Orchestration writes a hallmark-namespace locator
// directly into the consumer vessel's rbrv.env; conjure resolves the locator
// at airgap-bottle build time. The forge hallmark's existence in GAR is
// established by ordain-forge's success — no separate base-capture validation
// step on the consumer.

/// Slot 1 of the airgap-bottle vessel — the only base-image slot the airgap
/// supply chain populates from a hallmark.
const RBTCGO_AIRGAP_BASE_ANCHOR_VAR: &str = "RBRV_IMAGE_1_ANCHOR";

// ── Bole feoff election witness ───────────────────────
//
// Every vessel a fixture builds in the cloud is conjure mode with exactly one
// populated ORIGIN slot (RBRV_IMAGE_1_ORIGIN), so the ensconce->feoff chain's
// election rewrites RBRV_IMAGE_1_ANCHOR to the captured Lode locator. These
// mirror rbgc_constants.sh (RBGC_GAR_CATEGORY_LODES / RBGC_LODE_TAG_BOLE) and
// rbflf_feoff.sh's `${RBGL_LODES_ROOT}/${touchmark}:${tag}`
// locator shape, so the fixture can assert feoff fired against a fresh
// touchmark rather than leaving the prior committed anchor in place.

/// Slot feoff rewrites in an elected vessel (its single ORIGIN slot).
const RBTCGO_ELECT_ANCHOR_VAR: &str = "RBRV_IMAGE_1_ANCHOR";

/// Bole touchmark chaining fact ensconce writes to current/. Mirrors
/// rbgc_constants.sh RBF_FACT_LODE_TOUCHMARK.
const RBTCGO_FACT_LODE_TOUCHMARK: &str = "rbgc_fact_lode_touchmark";

/// GAR Lode namespace root in an elected anchor locator. Mirrors
/// rbgc_constants.sh RBGC_GAR_CATEGORY_LODES.
const RBTCGO_LODE_ROOT: &str = "rbi_ld";

/// Bole member tag in an elected anchor locator. Mirrors rbgc_constants.sh
/// RBGC_LODE_TAG_BOLE.
const RBTCGO_LODE_TAG_BOLE: &str = "rbi_bole";

// ── Reliquary touchmark witness ──────────────────────────────────

/// Field name yoked by case 1 in each vessel rbrv.env. Presence (non-empty)
/// is the cross-case witness that case 1 ran.
const RBTCGO_FIELD_RBRV_RELIQUARY: &str = "RBRV_RELIQUARY";

/// Stable vessel chosen for the case-1 witness probe. Yoke is wildcard-
/// fan-out across every vessel under ${RBRR_VESSEL_DIR}; sentry-tether is a
/// guaranteed-present member of that set, so its rbrv.env always carries
/// the touchmark after case 1.
const RBTCGO_WITNESS_VESSEL_DIR: &str = RBTCGO_VESSEL_DIR_SENTRY_TETHER;

// ── Graft anoint witness ─────────────────────────────────────

/// Field the ccyolo kludge case's anoint chain writes into the graft vessel's
/// rbrv.env; the ordain-graft case reads the committed value back as its
/// image source. Presence of a tagged ref is the cross-case witness.
const RBTCGO_FIELD_RBRV_GRAFT_IMAGE: &str = "RBRV_GRAFT_IMAGE";

// ── Probes ───────────────────────────────────────────────────
//
// Probes are pure `fn() -> Result<(), String>` per the rbtccp_Probe shape and
// have no context, so they read the project root from current_dir() — theurge
// always launches from the project root.

fn rbtcgo_probe_root() -> Result<PathBuf, String> {
    std::env::current_dir().map_err(|e| {
        format!(
            "cannot resolve project root: {}",
            e, //
        )
    })
}

/// Read an env-file value or None if absent. Mirrors the helpers in rbtdrk
/// and rbtdrp — kept local to avoid cross-module coupling.
fn rbtcgo_read_env_value(path: &Path, key: &str) -> Option<String> {
    let content = std::fs::read_to_string(path).ok()?;
    let prefix = format!(
        "{}=",
        key, //
    );
    for line in content.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix(&prefix) {
            return Some(rest.to_string());
        }
    }
    None
}

/// Cases 3-7 probe: reliquary touchmark yoked into the witness vessel's rbrv.env.
/// Case 1's yoke fan-out writes RBRV_RELIQUARY into every ordain-path vessel
/// and commits; reading the witness vessel's committed value is the cross-case
/// evidence that case 1 ran. No out-of-source-tree scratch state.
/// Kludge is local-only (no GCP), so governor avowal is not a load-bearing
/// precondition for kludge; the witness presence confirms case 1 completed.
fn rbtcgo_probe_reliquary_touchmark() -> Result<(), String> {
    let root = rbtcgo_probe_root()?;
    let rbrv = root.join(RBTCGO_WITNESS_VESSEL_DIR).join(RBTGEC_RBRV_FILE);
    let value = rbtcgo_read_env_value(&rbrv, RBTCGO_FIELD_RBRV_RELIQUARY).ok_or_else(|| {
        format!(
            "{} missing from {}",
            RBTCGO_FIELD_RBRV_RELIQUARY,
            rbrv.display(), //
        )
    })?;
    if value.trim().is_empty() {
        return Err(format!(
            "{} is empty in {}",
            RBTCGO_FIELD_RBRV_RELIQUARY,
            rbrv.display(), //
        ));
    }
    Ok(())
}

/// Assert the reliquary-touchmark precondition shared by every reliquary-
/// consuming onboarding case: case 1's conclave yoked RBRV_RELIQUARY into the
/// witness vessel. One home for the probe the cases formerly inlined byte-for-
/// byte; on Err the case returns the verdict immediately, as the inline form did.
fn rbtcgo_assert_reliquary_touchmark() -> Result<(), rbtcee_Verdict> {
    let probe = rbtccp_Probe {
        name: "reliquary touchmark captured",
        check: rbtcgo_probe_reliquary_touchmark,
        remediation: "rerun rbtcgo_conclave_reliquary before this case",
    };
    rbtccp_assert(&probe)
}

/// Graft case probe: RBRV_GRAFT_IMAGE anointed into the graft vessel's
/// committed rbrv.env by the ccyolo kludge case's anoint chain. A tagged ref
/// is the cross-case witness; local docker presence is asserted in the case
/// body where the failure message can carry the ref.
fn rbtcgo_probe_graft_anointed() -> Result<(), String> {
    let root = rbtcgo_probe_root()?;
    let rbrv = root.join(RBTCGO_VESSEL_DIR_GRAFT).join(RBTGEC_RBRV_FILE);
    let value = rbtcgo_read_env_value(&rbrv, RBTCGO_FIELD_RBRV_GRAFT_IMAGE).ok_or_else(|| {
        format!(
            "{} missing from {}",
            RBTCGO_FIELD_RBRV_GRAFT_IMAGE,
            rbrv.display(), //
        )
    })?;
    if !value.contains(':') {
        return Err(format!(
            "{} in {} is not a tagged image ref (unanointed?): {}",
            RBTCGO_FIELD_RBRV_GRAFT_IMAGE,
            rbrv.display(),
            value, //
        ));
    }
    Ok(())
}

// ── Helpers ──────────────────────────────────────────────────

/// Yoke the reliquary touchmark into every vessel's rbrv.env. The yoke tabtarget
/// validates the touchmark once against GAR, then wildcard-iterates every vessel
/// under ${RBRR_VESSEL_DIR}. The orchestrator commits the resulting rbrv.env
/// changes after this primitive returns.
fn rbtcgo_yoke(
    ctx: &mut rbtcei_Context,
    dir: &Path,
    touchmark: &str,
    label: &str,
) -> Result<(), rbtcee_Verdict> {
    rbtcei_invoke_or_fail(
        ctx,
        RBTGEC_VERB_YOKE,
        "",
        RBTGEB_DIRECTOR_YOKE_PEDIMENT,
        &[touchmark],
        &[],
        dir,
        label,
    )?;
    Ok(())
}

/// Ensconce one vessel's upstream base into a bole Lode (rbw-lE). Capture-pure:
/// it emits the touchmark chaining fact but writes no vessel config. The
/// subsequent feoff reads that fact and populates the vessel's
/// RBRV_IMAGE_n_ANCHOR, so ensconce must immediately precede feoff.
fn rbtcgo_ensconce(
    ctx: &mut rbtcei_Context,
    dir: &Path,
    vessel_sigil: &str,
    label: &str,
) -> Result<String, rbtcee_Verdict> {
    let result = rbtcei_invoke_or_fail(
        ctx,
        crate::rbtgeb_breviary::RBTGEB_LODE_ENSCONCE_BASE,
        vessel_sigil,
        RBTGEB_LODE_ENSCONCE_PEDIMENT,
        &[vessel_sigil],
        &[],
        dir,
        label,
    )?;
    // Capture-pure ensconce hands the touchmark forward as a chaining fact in
    // current/. Read it now, before the chained feoff runs: that feoff's
    // dispatch promotes this current/ into its previous/ (where feoff reads the
    // fact), moving it out of current/ where this read looks.
    let touchmark = rbtcei_read_burv_fact(&result, RBTCGO_FACT_LODE_TOUCHMARK).map_err(|e| {
        rbtcee_Verdict::Fail(format!(
            "read touchmark fact after {} {}: {}",
            crate::rbtgeb_breviary::RBTGEB_LODE_ENSCONCE_BASE,
            vessel_sigil,
            e, //
        ))
    })?;
    let _ = std::fs::write(
        dir.join(format!(
            "{}-touchmark.txt",
            label, //
        )),
        &touchmark,
    );
    Ok(touchmark)
}

/// Feoff one vessel's base anchor from the chained bole touchmark (rbw-rvf).
/// The chain LINK extracted out of conjure: it reads the touchmark the preceding
/// ensconce handed forward and rewrites RBRV_IMAGE_n_ANCHOR. Must be chained off
/// that ensconce (chain_next_invoke before it) so the touchmark fact lands in
/// feoff's previous/. Leaves conjure a pure head — ordain reads no fact.
fn rbtcgo_feoff(
    ctx: &mut rbtcei_Context,
    dir: &Path,
    vessel_sigil: &str,
    label: &str,
) -> Result<(), rbtcee_Verdict> {
    rbtcei_invoke_or_fail(
        ctx,
        crate::rbtgeb_breviary::RBTGEB_DIRECTOR_FEOFF_BASE,
        vessel_sigil,
        RBTGEB_DIRECTOR_FEOFF_PEDIMENT,
        &[vessel_sigil],
        &[],
        dir,
        label,
    )?;
    Ok(())
}

/// Capture one conjure vessel's base, elect it as the vessel's anchor and commit
/// the election, ahead of that vessel's cloud build, so the build takes its base
/// from the depot's own copy. Ensconce, then feoff chained off it, then a read-back
/// witness that the anchor names the Lode just captured (a broken chain leaves the
/// prior committed anchor, a different touchmark), then the commit. Returns the
/// elected locator. The ordain that follows is a pure head and is never chained.
/// Every fixture that ordains a conjure vessel over an upstream base calls this.
pub(crate) fn rbtcgo_elect_bole_anchor(
    ctx: &mut rbtcei_Context,
    dir: &Path,
    vessel_dir: &str,
    label: &str,
) -> Result<String, rbtcee_Verdict> {
    let root = ctx.rbtcei_project_root().to_path_buf();
    let sigil = vessel_dir.rsplit('/').next().unwrap_or(vessel_dir);

    let touchmark = rbtcgo_ensconce(
        ctx,
        dir,
        sigil,
        &format!(
            "{}-{}",
            label,
            crate::rbtgeb_breviary::RBTGEB_LODE_ENSCONCE_BASE, //
        ),
    )?;

    // Theurge isolates each invoke in its own BURV root; chaining makes feoff
    // reuse the ensconce's root, so the touchmark fact lands in feoff's previous/.
    ctx.rbtcei_chain_next_invoke();
    rbtcgo_feoff(
        ctx,
        dir,
        sigil,
        &format!(
            "{}-{}",
            label,
            crate::rbtgeb_breviary::RBTGEB_DIRECTOR_FEOFF_BASE, //
        ),
    )?;

    let expected_anchor = format!(
        "{}/{}:{}",
        RBTCGO_LODE_ROOT,
        touchmark,
        RBTCGO_LODE_TAG_BOLE, //
    );
    match rbtcgo_read_vessel_env(&root, vessel_dir, RBTCGO_ELECT_ANCHOR_VAR) {
        Ok(actual) if actual == expected_anchor => {
            let _ = std::fs::write(
                dir.join(format!(
                    "{}-elected-anchor.txt",
                    label, //
                )),
                &actual,
            );
        }
        Ok(actual) => {
            return Err(rbtcee_Verdict::Fail(format!(
                "{} did not fire: {} {} is '{}', expected '{}' \
                 (the {}->{} chain did not carry the touchmark to {})",
                crate::rbtgeb_breviary::RBTGEB_DIRECTOR_FEOFF_BASE,
                sigil,
                RBTCGO_ELECT_ANCHOR_VAR,
                actual,
                expected_anchor,
                crate::rbtgeb_breviary::RBTGEB_LODE_ENSCONCE_BASE,
                crate::rbtgeb_breviary::RBTGEB_DIRECTOR_FEOFF_BASE,
                crate::rbtgeb_breviary::RBTGEB_DIRECTOR_FEOFF_BASE, //
            )));
        }
        Err(e) => {
            return Err(rbtcee_Verdict::Fail(format!(
                "read {} base anchor: {}",
                sigil,
                e, //
            )));
        }
    }

    // Feoff is operator-committed, and ordain gates on a clean tree.
    rbtcee_commit_vessels(
        &root,
        &[vessel_dir],
        &format!(
            "{}: {} bole {} into {} {}",
            label,
            crate::rbtgeb_breviary::RBTGEB_DIRECTOR_FEOFF_BASE,
            touchmark,
            sigil,
            RBTCGO_ELECT_ANCHOR_VAR, //
        ),
    )
    .map_err(rbtcee_Verdict::Fail)?;

    Ok(expected_anchor)
}

/// Write a value into a vessel's rbrv.env. Delegates to the engine's validated
/// config-field seam (rbtcee_config_set_field) — the generalization of this
/// embryo — so the find-or-err + atomic-rename pattern lives in one home.
/// Returns Err if the variable line is not found.
fn rbtcgo_write_vessel_env(
    root: &Path,
    vessel_dir: &str,
    var_name: &str,
    value: &str,
) -> Result<(), String> {
    let rbrv_path = root.join(vessel_dir).join(RBTGEC_RBRV_FILE);
    rbtcee_config_set_field(&rbrv_path, var_name, value)
}

/// Read a single `VAR=value` line's value from a vessel's rbrv.env. The
/// read-side complement of `rbtcgo_write_vessel_env`; used to witness feoff's
/// anchor write before the ordain. Errs if the variable is absent.
fn rbtcgo_read_vessel_env(root: &Path, vessel_dir: &str, var_name: &str) -> Result<String, String> {
    let rbrv_path = root.join(vessel_dir).join(RBTGEC_RBRV_FILE);
    let file = std::fs::File::open(&rbrv_path).map_err(|e| {
        format!(
            "open rbrv.env for {}: {}",
            vessel_dir,
            e, //
        )
    })?;
    let prefix = format!(
        "{}=",
        var_name, //
    );
    for line in BufReader::new(file).lines() {
        let line = line.map_err(|e| {
            format!(
                "read rbrv.env for {}: {}",
                vessel_dir,
                e, //
            )
        })?;
        if let Some(value) = line.strip_prefix(&prefix) {
            return Ok(value.to_string());
        }
    }
    Err(format!(
        "variable {} not found in {}/rbrv.env",
        var_name,
        vessel_dir, //
    ))
}

/// Mitre a freshly-built hallmark into a nameplate's RBRN_{BOTTLE,SENTRY}_HALLMARK
/// by invoking the real rbw-nm mitre tabtarget — the unified mitre link — with the
/// hallmark passed EXPRESS (`field` is the two-value selector `bottle`|`sentry`).
/// The onboarding harness exercises the same operator verb the cloud path ships,
/// never an in-process reimplementation, so the durable-config discipline
/// (relay-then-read, band-reject) lives in ONE bash home.
/// The mitre does not commit; callers commit via rbtcee_commit_nameplates.
fn rbtcgo_mitre_nameplate(
    ctx: &mut rbtcei_Context,
    dir: &Path,
    nameplate: &str,
    field: &str,
    hallmark: &str,
) -> Result<(), rbtcee_Verdict> {
    rbtcei_invoke_or_fail(
        ctx,
        &format!(
            "{} {}",
            RBTGEC_VERB_MITRE,
            field, //
        ),
        nameplate,
        RBTGEB_NAMEPLATE_MITRE_PEDIMENT,
        &[nameplate, field, hallmark],
        &[],
        dir,
        &format!(
            "{}-{}-{}",
            RBTGEC_VERB_MITRE,
            field,
            nameplate, //
        ),
    )?;
    Ok(())
}

/// Kludge helper: build sentry and bottle locally for a nameplate. Both steps
/// are local docker builds with no GCP dependency. The kludge tabtargets mitre
/// hallmarks directly into the nameplate's rbrn.env via the rbrn_mitre link
/// they compose. rbw-cKS and rbw-cKB are global (param1-channel) tabtargets — no
/// imprint suffix, nameplate passed as a positional argument.
fn rbtcgo_kludge_nameplate(
    ctx: &mut rbtcei_Context,
    dir: &Path,
    nameplate: &str,
) -> Result<(), rbtcee_Verdict> {
    let root = ctx.rbtcei_project_root().to_path_buf();

    rbtcei_invoke_or_fail(
        ctx,
        &format!(
            "{} {}",
            RBTGEC_VERB_KLUDGE,
            RBTGEC_CONTAINER_SENTRY, //
        ),
        nameplate,
        RBTGEB_RBOB_KLUDGE_SENTRY_PEDIMENT,
        &[nameplate],
        &[],
        dir,
        &format!(
            "{}-{}-{}",
            RBTGEC_VERB_KLUDGE,
            RBTGEC_CONTAINER_SENTRY,
            nameplate, //
        ),
    )?;

    // Commit sentry hallmark before bottle kludge — kludge asserts clean tree.
    rbtcee_commit_nameplates(
        &root,
        &[nameplate],
        &format!(
            "{}-{}: {} {}",
            RBTGEC_VERB_KLUDGE,
            nameplate,
            RBTGEC_CONTAINER_SENTRY,
            crate::rbtgeb_breviary::RBTGEB_HALLMARK_BASE, //
        ),
    )
    .map_err(rbtcee_Verdict::Fail)?;

    rbtcei_invoke_or_fail(
        ctx,
        &format!(
            "{} {}",
            RBTGEC_VERB_KLUDGE,
            RBTGEC_CONTAINER_BOTTLE, //
        ),
        nameplate,
        RBTGEB_RBOB_KLUDGE_BOTTLE_PEDIMENT,
        &[nameplate],
        &[],
        dir,
        &format!(
            "{}-{}-{}",
            RBTGEC_VERB_KLUDGE,
            RBTGEC_CONTAINER_BOTTLE,
            nameplate, //
        ),
    )?;

    rbtcee_commit_nameplates(
        &root,
        &[nameplate],
        &format!(
            "{}-{}: {} {}",
            RBTGEC_VERB_KLUDGE,
            nameplate,
            RBTGEC_CONTAINER_BOTTLE,
            crate::rbtgeb_breviary::RBTGEB_HALLMARK_BASE, //
        ),
    )
    .map_err(rbtcee_Verdict::Fail)?;
    Ok(())
}

/// Conclave the depot-wide reliquary toolchain. Captures the reliquary
/// touchmark from BURV fact, persists it to the fixture scratch file, then
/// yokes the touchmark into all ordain-side vessels in one pass and auto-commits.
fn rbtcgo_conclave_reliquary(dir: &Path) -> rbtcee_Verdict {
    rbtccc_with_ctx(|ctx| zrbtcgo_conclave_reliquary_impl(ctx, dir))
}

fn zrbtcgo_conclave_reliquary_impl(ctx: &mut rbtcei_Context, dir: &Path) -> rbtcee_Verdict {
    let root = ctx.rbtcei_project_root().to_path_buf();
    let result = match rbtcei_invoke_or_fail(
        ctx,
        crate::rbtgeb_breviary::RBTGEB_LODE_CONCLAVE_BASE,
        "",
        RBTGEB_LODE_CONCLAVE_PEDIMENT,
        &[],
        &[],
        dir,
        crate::rbtgeb_breviary::RBTGEB_LODE_CONCLAVE_BASE,
    ) {
        Ok(r) => r,
        Err(v) => return v,
    };

    let touchmark = match rbtcei_read_burv_fact(&result, RBTCGO_FACT_LODE_TOUCHMARK) {
        Ok(s) => s,
        Err(e) => {
            return rbtcee_Verdict::Fail(format!(
                "read reliquary fact: {}",
                e, //
            ));
        }
    };
    let _ = std::fs::write(dir.join("reliquary-touchmark.txt"), &touchmark);

    // Wildcard-yoke: single invocation writes RBRV_RELIQUARY into every
    // vessel under ${RBRR_VESSEL_DIR}.
    if let Err(v) = rbtcgo_yoke(ctx, dir, &touchmark, RBTGEC_VERB_YOKE) {
        return v;
    }

    // Commit the rbrv.env changes for all yoked vessels — the wildcard yoke
    // rewrites every vessel's rbrv.env, so the vessel-class verb stages that
    // whole enumerated set and nothing else.
    if let Err(e) = rbtcee_commit_vessels_all(
        &root,
        &format!(
            "{}-reliquary: {} touchmark across all {}",
            crate::rbtgeb_breviary::RBTGEB_LODE_CONCLAVE_BASE,
            RBTGEC_VERB_YOKE,
            crate::rbtgeb_breviary::RBTGEB_VESSEL_PLURAL, //
        ),
    ) {
        return rbtcee_Verdict::Fail(e);
    }

    rbtcee_Verdict::Pass
}

/// Build tadmor sentry and bottle locally. Kludge is local docker — no GCP.
/// Probe: reliquary scratch present (confirms case 1 completed).
fn rbtcgo_kludge_tadmor_onboarding(dir: &Path) -> rbtcee_Verdict {
    if let Err(v) = rbtcgo_assert_reliquary_touchmark() {
        return v;
    }
    rbtccc_with_ctx(|ctx| zrbtcgo_kludge_tadmor_onboarding_impl(ctx, dir))
}

fn zrbtcgo_kludge_tadmor_onboarding_impl(ctx: &mut rbtcei_Context, dir: &Path) -> rbtcee_Verdict {
    match rbtcgo_kludge_nameplate(ctx, dir, RBTCGO_NAMEPLATE_TADMOR) {
        Ok(()) => rbtcee_Verdict::Pass,
        Err(v) => v,
    }
}

/// Standalone tadmor kludge for the self-contained build+run path (rbw-ts.TestSuite.tadmor).
/// Same build+commit of both vessels as the onboarding case, but WITHOUT the
/// reliquary-touchmark probe: that probe is an onboarding-sequence sequencing
/// witness, not a local-kludge dependency (kludge is local docker, no GCP, no
/// reliquary). Mitres + commits the sentry and bottle hallmarks so the tadmor
/// crucible fixture that follows charges against a clean nameplate.
fn rbtcgo_kludge_tadmor_standalone(dir: &Path) -> rbtcee_Verdict {
    rbtccc_with_ctx(|ctx| zrbtcgo_kludge_tadmor_onboarding_impl(ctx, dir))
}

pub static RBTCGO_CASES_KLUDGE_TADMOR: &[rbtcee_Case] =
    &[rbtcee_case!(rbtcgo_kludge_tadmor_standalone)];

pub static RBTCGO_FIXTURE_KLUDGE_TADMOR: rbtcee_Fixture = rbtcee_Fixture {
    name: RBTCEM_FIXTURE_KLUDGE_TADMOR,
    disposition: rbtcee_Disposition::StateProgressing,
    setup: None,
    teardown: None,
    cases: RBTCGO_CASES_KLUDGE_TADMOR,
    credless: false,
    tariff: rbtcee_Tariff {
        min_secs: None,
        max_secs: Some(600),
        invocations: None,
    },
};

// ── Kludge origin: a local build takes its base from the origin ──
//
// A local build never reads the depot's registry: each slot's base is the
// origin its vessel declares, whatever the anchor holds, and a vessel whose
// origin names another vessel has no local build. One case holds the pass over
// a filled anchor, one the refusal.

/// Slot-1 anchor field the pass case fills and restores to the value it held.
const RBTCGO_KLUDGE_ORIGIN_ANCHOR_VAR: &str = "RBRV_IMAGE_1_ANCHOR";

/// A well-formed bole locator naming an image captured nowhere: the touchmark
/// is dated to a day no capture ever ran. Shape mirrors rbflf_feoff.sh's
/// `${RBGL_LODES_ROOT}/${touchmark}:${tag}`.
const RBTCGO_KLUDGE_ORIGIN_UNCAPTURED_LOCATOR: &str = concat!(
    "rbi_ld",
    "/b000101000000:",
    "rbi_bole", //
);

/// The door's anchor line, as rbfk_kludge.sh prints it for a filled anchor:
/// the field named filled, and the public origin the build takes instead.
const RBTCGO_KLUDGE_ORIGIN_ANCHOR_FILLED: &str = "RBRV_IMAGE_1_ANCHOR is filled";
const RBTCGO_KLUDGE_ORIGIN_PUBLIC_ORIGIN: &str = "builds from the public origin";

/// rbfk_kludge.sh's refusal of a vessel built from another vessel's image.
const RBTCGO_KLUDGE_ORIGIN_REFUSAL: &str = "has no local build";

/// rbfk_kludge.sh's pull line and build step; neither may stand in a capture
/// the refusal ended.
const RBTCGO_KLUDGE_ORIGIN_PULL_LINE: &str = "pulling from upstream";
const RBTCGO_KLUDGE_ORIGIN_BUILD_STEP: &str = "Building image locally";

/// Write one drive's stdout and stderr into the case directory.
fn zrbtcgo_kludge_origin_keep(
    dir: &Path,
    label: &str,
    result: &crate::rbtcei_invocation::rbtcei_InvokeResult,
) {
    let _ = std::fs::write(
        dir.join(format!(
            "{}-stdout.txt",
            label, //
        )),
        &result.stdout,
    );
    let _ = std::fs::write(
        dir.join(format!(
            "{}-stderr.txt",
            label, //
        )),
        &result.stderr,
    );
}

/// Put back the busybox slot-1 anchor the fill displaced and commit; a no-op where
/// it already reads that value. The value is put back and never zeroed: a cloud
/// fixture keeps busybox's elected anchor committed, and a blank would discard it.
fn zrbtcgo_kludge_origin_restore(root: &Path, prior: &str) -> Result<(), String> {
    let rbrv = root.join(RBTCGO_VESSEL_DIR_BUSYBOX).join(RBTGEC_RBRV_FILE);
    rbtcee_config_set_field(&rbrv, RBTCGO_KLUDGE_ORIGIN_ANCHOR_VAR, prior)?;
    rbtcee_commit_vessels(
        root,
        &[RBTCGO_VESSEL_DIR_BUSYBOX],
        &format!(
            "{}: restore {} to '{}'",
            RBTCEM_FIXTURE_KLUDGE_ORIGIN,
            RBTCGO_KLUDGE_ORIGIN_ANCHOR_VAR,
            prior, //
        ),
    )
}

/// Fill busybox's slot-1 anchor with a locator naming an image captured
/// nowhere, commit it, and drive the local build of busybox: it passes, taking
/// its base from the public origin, and says the anchor is the cloud build's.
/// The anchor is put back as it stood and committed again whatever the drive
/// returned.
fn rbtcgo_kludge_origin_over_anchor(dir: &Path) -> rbtcee_Verdict {
    rbtccc_with_ctx(|ctx| zrbtcgo_kludge_origin_over_anchor_impl(ctx, dir))
}

fn zrbtcgo_kludge_origin_over_anchor_impl(ctx: &mut rbtcei_Context, dir: &Path) -> rbtcee_Verdict {
    let root = ctx.rbtcei_project_root().to_path_buf();
    let rbrv = root.join(RBTCGO_VESSEL_DIR_BUSYBOX).join(RBTGEC_RBRV_FILE);

    let prior = match rbtcgo_read_vessel_env(
        &root,
        RBTCGO_VESSEL_DIR_BUSYBOX,
        RBTCGO_KLUDGE_ORIGIN_ANCHOR_VAR,
    ) {
        Ok(v) => v,
        Err(e) => {
            return rbtcee_Verdict::Fail(format!(
                "read {} before the fill: {}",
                RBTCGO_KLUDGE_ORIGIN_ANCHOR_VAR,
                e, //
            ));
        }
    };

    let filled = rbtcee_config_set_field(
        &rbrv,
        RBTCGO_KLUDGE_ORIGIN_ANCHOR_VAR,
        RBTCGO_KLUDGE_ORIGIN_UNCAPTURED_LOCATOR,
    )
    .and_then(|()| {
        rbtcee_commit_vessels(
            &root,
            &[RBTCGO_VESSEL_DIR_BUSYBOX],
            &format!(
                "{}: fill {} with a locator captured nowhere",
                RBTCEM_FIXTURE_KLUDGE_ORIGIN,
                RBTCGO_KLUDGE_ORIGIN_ANCHOR_VAR, //
            ),
        )
    });
    if let Err(e) = filled {
        let restored = zrbtcgo_kludge_origin_restore(&root, &prior);
        return rbtcee_Verdict::Fail(format!(
            "fill {}: {} (restore: {:?})",
            RBTCGO_KLUDGE_ORIGIN_ANCHOR_VAR,
            e,
            restored, //
        ));
    }

    let drive = rbtcei_invoke_global(
        ctx,
        RBTGEB_ARK_KLUDGE_PEDIMENT,
        &[RBTCGO_VESSEL_DIR_BUSYBOX],
        &[], //
    );
    let restored = zrbtcgo_kludge_origin_restore(&root, &prior);

    let result = match drive {
        Ok(r) => r,
        Err(e) => {
            return rbtcee_Verdict::Fail(format!(
                "{} {} invocation: {}",
                RBTGEB_ARK_KLUDGE_PEDIMENT,
                RBTCGO_VESSEL_DIR_BUSYBOX,
                e, //
            ));
        }
    };
    zrbtcgo_kludge_origin_keep(dir, "over-anchor", &result);

    if let Err(e) = restored {
        return rbtcee_Verdict::Fail(format!(
            "restore {}: {}",
            RBTCGO_KLUDGE_ORIGIN_ANCHOR_VAR,
            e, //
        ));
    }
    if result.exit_code != 0 {
        return rbtcee_Verdict::Fail(format!(
            "{} {} over a filled anchor exit {}\n{}",
            RBTGEB_ARK_KLUDGE_PEDIMENT,
            RBTCGO_VESSEL_DIR_BUSYBOX,
            result.exit_code,
            result.stderr, //
        ));
    }
    let capture = format!(
        "{}{}",
        result.stdout,
        result.stderr, //
    );
    if !capture.contains(RBTCGO_KLUDGE_ORIGIN_ANCHOR_FILLED)
        || !capture.contains(RBTCGO_KLUDGE_ORIGIN_PUBLIC_ORIGIN)
    {
        return rbtcee_Verdict::Fail(format!(
            "no anchor line ('{}' ... '{}') in the capture:\n{}",
            RBTCGO_KLUDGE_ORIGIN_ANCHOR_FILLED,
            RBTCGO_KLUDGE_ORIGIN_PUBLIC_ORIGIN,
            capture, //
        ));
    }
    rbtcee_Verdict::Pass
}

/// Drive the local build of the airgap bottle, whose origin names the forge
/// vessel: it refuses, naming that the vessel has no local build, before any
/// pull and before any build step.
fn rbtcgo_kludge_origin_vessel_base_refused(dir: &Path) -> rbtcee_Verdict {
    rbtccc_with_ctx(|ctx| zrbtcgo_kludge_origin_vessel_base_refused_impl(ctx, dir))
}

fn zrbtcgo_kludge_origin_vessel_base_refused_impl(
    ctx: &mut rbtcei_Context,
    dir: &Path,
) -> rbtcee_Verdict {
    let result = match rbtcei_invoke_global(
        ctx,
        RBTGEB_ARK_KLUDGE_PEDIMENT,
        &[RBTCGO_VESSEL_DIR_AIRGAP_BOTTLE],
        &[], //
    ) {
        Ok(r) => r,
        Err(e) => {
            return rbtcee_Verdict::Fail(format!(
                "{} {} invocation: {}",
                RBTGEB_ARK_KLUDGE_PEDIMENT,
                RBTCGO_VESSEL_DIR_AIRGAP_BOTTLE,
                e, //
            ));
        }
    };
    zrbtcgo_kludge_origin_keep(
        dir,
        concat!(
            crate::rbtgeb_breviary::rbtgeb_vessel_base!(),
            "-base", //
        ),
        &result,
    );

    let capture = format!(
        "{}{}",
        result.stdout,
        result.stderr, //
    );
    if result.exit_code == 0 {
        return rbtcee_Verdict::Fail(format!(
            "{} {} exit 0, expected a refusal:\n{}",
            RBTGEB_ARK_KLUDGE_PEDIMENT,
            RBTCGO_VESSEL_DIR_AIRGAP_BOTTLE,
            capture, //
        ));
    }
    if !capture.contains(RBTCGO_KLUDGE_ORIGIN_REFUSAL) {
        return rbtcee_Verdict::Fail(format!(
            "exit {} without the refusal line ('{}'):\n{}",
            result.exit_code,
            RBTCGO_KLUDGE_ORIGIN_REFUSAL,
            capture, //
        ));
    }
    for absent in [
        RBTCGO_KLUDGE_ORIGIN_PULL_LINE,
        RBTCGO_KLUDGE_ORIGIN_BUILD_STEP, //
    ] {
        if capture.contains(absent) {
            return rbtcee_Verdict::Fail(format!(
                "the refusal came after '{}' stood in the capture:\n{}",
                absent,
                capture, //
            ));
        }
    }
    rbtcee_Verdict::Pass
}

pub static RBTCGO_CASES_KLUDGE_ORIGIN: &[rbtcee_Case] = &[
    rbtcee_case!(rbtcgo_kludge_origin_over_anchor),
    rbtcee_case!(rbtcgo_kludge_origin_vessel_base_refused),
];

pub static RBTCGO_FIXTURE_KLUDGE_ORIGIN: rbtcee_Fixture = rbtcee_Fixture {
    name: RBTCEM_FIXTURE_KLUDGE_ORIGIN,
    disposition: rbtcee_Disposition::StateProgressing,
    setup: None,
    teardown: None,
    cases: RBTCGO_CASES_KLUDGE_ORIGIN,
    credless: false,
    tariff: rbtcee_Tariff {
        min_secs: None,
        max_secs: Some(600),
        invocations: None,
    },
};

/// Build ccyolo sentry and bottle locally, then anoint graft-demo off the
/// bottle kludge's chained facts. Kludge and anoint are local — no GCP.
/// Probe: reliquary scratch present (confirms case 1 completed).
fn rbtcgo_kludge_ccyolo(dir: &Path) -> rbtcee_Verdict {
    if let Err(v) = rbtcgo_assert_reliquary_touchmark() {
        return v;
    }
    rbtccc_with_ctx(|ctx| zrbtcgo_kludge_ccyolo_impl(ctx, dir))
}

fn zrbtcgo_kludge_ccyolo_impl(ctx: &mut rbtcei_Context, dir: &Path) -> rbtcee_Verdict {
    let root = ctx.rbtcei_project_root().to_path_buf();

    if let Err(v) = rbtcgo_kludge_nameplate(ctx, dir, RBTCGO_NAMEPLATE_CCYOLO) {
        return v;
    }

    // Chain anoint off the bottle kludge above: theurge isolates each invoke
    // in its own BURV root, so without this the kludge's hallmark fact never
    // lands in anoint's previous/ and the chain read dies on the broken chain
    // (band 105). This makes anoint reuse the bottle kludge's root, so bud
    // promotes the hallmark into anoint's previous/ — the operator's shared
    // ../output-buk depth-1 flow, restored for just this pair. The intervening
    // hallmark commit is not a dispatch, so the depth-1 invoke chain holds.
    ctx.rbtcei_chain_next_invoke();

    // Anoint graft-demo off the bottle kludge that just ran: the anoint
    // dispatch reads the kludge's chained build facts (previous-dir baton)
    // and rewrites the graft vessel's RBRV_GRAFT_IMAGE. Must follow the
    // kludge immediately — any intervening dispatch breaks the depth-1
    // chain. The ordain-graft case consumes the committed value.
    if let Err(v) = rbtcei_invoke_or_fail(
        ctx,
        RBTGEC_VERB_ANOINT,
        RBTCGO_VESSEL_DIR_GRAFT,
        RBTGEB_DIRECTOR_ANOINT_PEDIMENT,
        &[RBTCGO_VESSEL_DIR_GRAFT],
        &[],
        dir,
        concat!(
            crate::rbtgeb_breviary::rbtgeb_director_anoint_base!(),
            "-",
            crate::rbtgeb_breviary::rbtgeb_ark_graft_base!(),
            "-demo", //
        ),
    ) {
        return v;
    }

    // Commit the anointed slot — anoint is operator-committed by design, and
    // downstream cases gate on a clean tree.
    if let Err(e) = rbtcee_commit_vessels(
        &root,
        &[RBTCGO_VESSEL_DIR_GRAFT],
        &format!(
            "{}: {}-demo image from ccyolo {}",
            RBTGEC_VERB_ANOINT,
            crate::rbtgeb_breviary::RBTGEB_ARK_GRAFT_BASE,
            RBTGEC_VERB_KLUDGE, //
        ),
    ) {
        return rbtcee_Verdict::Fail(e);
    }

    rbtcee_Verdict::Pass
}

/// Ordain rbev_sentry_deb_tether (conjure mode) from the base it first captures,
/// elects and commits. Case 1 yoked the reliquary touchmark into the vessel.
/// Propagates the resulting hallmark to all sentry-tether consumers (moriah,
/// srjcl, pluml) via RBRN_SENTRY_HALLMARK.
fn rbtcgo_ordain_conjure_sentry(dir: &Path) -> rbtcee_Verdict {
    if let Err(v) = rbtcgo_assert_reliquary_touchmark() {
        return v;
    }
    rbtccc_with_ctx(|ctx| zrbtcgo_ordain_conjure_sentry_impl(ctx, dir))
}

fn zrbtcgo_ordain_conjure_sentry_impl(ctx: &mut rbtcei_Context, dir: &Path) -> rbtcee_Verdict {
    let root = ctx.rbtcei_project_root().to_path_buf();

    if let Err(v) = rbtcgo_elect_bole_anchor(ctx, dir, RBTCGO_VESSEL_DIR_SENTRY_TETHER, "elect-deb")
    {
        return v;
    }

    let (hallmark, gar_root, ark_stem) = match rbtcei_ordain_capture_full(
        ctx,
        dir,
        RBTCGO_VESSEL_DIR_SENTRY_TETHER,
        &[],
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_ordain_base!(),
            "-",
            crate::rbtgeb_breviary::rbtgeb_ark_conjure_base!(), //
        ),
    ) {
        Ok(facts) => facts,
        Err(v) => return v,
    };

    // Verification tail: wrest, summon, plumb_full, rekon — exercises the
    // hallmark supply chain end-to-end. Abjure is omitted because downstream
    // crucible fixtures consume this hallmark.
    let wrest_locator = rbtcei_gar_ref_categorical(
        RBTCGP_GAR_CATEGORY_HALLMARKS,
        RBTCGP_ARK_BASENAME_IMAGE,
        &hallmark,
    );
    if let Err(v) = rbtcei_invoke_or_fail(
        ctx,
        "wrest",
        &wrest_locator,
        RBTGEB_IMAGE_RETRIEVE_HALLMARK_PEDIMENT,
        &[&wrest_locator],
        &[],
        dir,
        concat!(
            "wrest-",
            crate::rbtgeb_breviary::rbtgeb_ark_conjure_base!(), //
        ),
    ) {
        return v;
    }

    let image_ref = rbtcei_gar_ref_fact(&gar_root, &ark_stem, RBTCGP_ARK_BASENAME_IMAGE, &hallmark);
    let about_ref = rbtcei_gar_ref_fact(&gar_root, &ark_stem, RBTCGP_ARK_BASENAME_ABOUT, &hallmark);
    let vouch_ref = rbtcei_gar_ref_fact(&gar_root, &ark_stem, RBTCGP_ARK_BASENAME_VOUCH, &hallmark);

    if let Err(v) = rbtcei_invoke_or_fail(
        ctx,
        crate::rbtgeb_breviary::RBTGEB_ARK_SUMMON_BASE,
        &hallmark,
        RBTGEB_ARK_SUMMON_PEDIMENT,
        &[&hallmark],
        &[],
        dir,
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_summon_base!(),
            "-",
            crate::rbtgeb_breviary::rbtgeb_ark_conjure_base!(), //
        ),
    ) {
        return v;
    }
    for ark_ref in [&image_ref, &about_ref, &vouch_ref] {
        if !rbtcgp_docker_inspect(ark_ref) {
            return rbtcee_Verdict::Fail(format!(
                "{}: {} not local after pull: {}",
                crate::rbtgeb_breviary::RBTGEB_ARK_SUMMON_BASE,
                crate::rbtgeb_breviary::RBTGEB_ARK_BASE,
                ark_ref, //
            ));
        }
    }

    let plumb_full = match rbtcei_invoke_or_fail(
        ctx,
        "plumb_full",
        &hallmark,
        RBTGEB_ARK_PLUMB_FULL_PEDIMENT,
        &[&hallmark],
        &[],
        dir,
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_plumb_base!(),
            "-full-",
            crate::rbtgeb_breviary::rbtgeb_ark_conjure_base!(), //
        ),
    ) {
        Ok(r) => r,
        Err(v) => return v,
    };
    for marker in ["SLSA", "SBOM", "Dockerfile"] {
        if !plumb_full.stdout.contains(marker) {
            return rbtcee_Verdict::Fail(format!(
                "plumb_full: marker '{}' not in stdout",
                marker, //
            ));
        }
    }

    let rekon = match rbtcei_invoke_or_fail(
        ctx,
        crate::rbtgeb_breviary::RBTGEB_IMAGE_REKON_BASE,
        &hallmark,
        RBTGEB_IMAGE_REKON_PEDIMENT,
        &[&hallmark],
        &[],
        dir,
        concat!(
            crate::rbtgeb_breviary::rbtgeb_image_rekon_base!(),
            "-",
            crate::rbtgeb_breviary::rbtgeb_ark_conjure_base!(), //
        ),
    ) {
        Ok(r) => r,
        Err(v) => return v,
    };
    for basename in [
        RBTCGP_ARK_BASENAME_IMAGE,
        RBTCGP_ARK_BASENAME_ABOUT,
        RBTCGP_ARK_BASENAME_VOUCH,
        RBTCGP_ARK_BASENAME_ATTEST,
    ] {
        if !rbtcgp_rekon_basename_yes(&rekon.stdout, basename) {
            return rbtcee_Verdict::Fail(format!(
                "{}: basename '{}' not marked yes\nstdout:\n{}",
                crate::rbtgeb_breviary::RBTGEB_IMAGE_REKON_BASE,
                basename,
                rekon.stdout, //
            ));
        }
    }

    for nameplate in RBTCGO_CONSUMERS_SENTRY_TETHER {
        if let Err(v) =
            rbtcgo_mitre_nameplate(ctx, dir, nameplate, RBTGEC_CONTAINER_SENTRY, &hallmark)
        {
            return v;
        }
    }

    if let Err(e) = rbtcee_commit_nameplates(
        &root,
        RBTCGO_CONSUMERS_SENTRY_TETHER,
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_ordain_base!(),
            "-",
            crate::rbtgeb_breviary::rbtgeb_ark_conjure_base!(),
            ": ",
            crate::rbtgeb_breviary::rbtgeb_sentry_base!(),
            "-tether ",
            crate::rbtgeb_breviary::rbtgeb_hallmark_base!(),
            " + propagate to consumers", //
        ),
    ) {
        return rbtcee_Verdict::Fail(e);
    }

    rbtcee_Verdict::Pass
}

/// Ordain rbev_bottle_anthropic_jupyter (conjure mode) from the base it first
/// captures, elects and commits. Propagates the resulting hallmark to srjcl via
/// RBRN_BOTTLE_HALLMARK.
fn rbtcgo_ordain_conjure_jupyter(dir: &Path) -> rbtcee_Verdict {
    if let Err(v) = rbtcgo_assert_reliquary_touchmark() {
        return v;
    }
    rbtccc_with_ctx(|ctx| zrbtcgo_ordain_conjure_jupyter_impl(ctx, dir))
}

fn zrbtcgo_ordain_conjure_jupyter_impl(ctx: &mut rbtcei_Context, dir: &Path) -> rbtcee_Verdict {
    let root = ctx.rbtcei_project_root().to_path_buf();

    if let Err(v) = rbtcgo_elect_bole_anchor(ctx, dir, RBTCGO_VESSEL_DIR_JUPYTER, "elect-jupyter") {
        return v;
    }

    let hallmark = match rbtcei_ordain_capture(
        ctx,
        dir,
        RBTCGO_VESSEL_DIR_JUPYTER,
        &[],
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_ordain_base!(),
            "-jupyter", //
        ),
    ) {
        Ok(h) => h,
        Err(v) => return v,
    };

    for nameplate in RBTCGO_CONSUMERS_JUPYTER_BOTTLE {
        if let Err(v) =
            rbtcgo_mitre_nameplate(ctx, dir, nameplate, RBTGEC_CONTAINER_BOTTLE, &hallmark)
        {
            return v;
        }
    }

    if let Err(e) = rbtcee_commit_nameplates(
        &root,
        RBTCGO_CONSUMERS_JUPYTER_BOTTLE,
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_conjure_base!(),
            "-srjcl: jupyter-",
            crate::rbtgeb_breviary::rbtgeb_bottle_base!(),
            " ",
            crate::rbtgeb_breviary::rbtgeb_hallmark_base!(),
            " + propagate to srjcl", //
        ),
    ) {
        return rbtcee_Verdict::Fail(e);
    }

    rbtcee_Verdict::Pass
}

/// Walk the airgap supply chain: ensconce upstream rust base into forge,
/// conjure the forge tethered, write the forge-hallmark locator into the
/// airgap vessel's base anchor (no copy — orchestration writes the locator
/// directly), conjure the airgap bottle.
/// Case 1 yoked the reliquary touchmark into both forge and airgap vessels.
/// Propagates airgap-bottle hallmark to moriah via RBRN_BOTTLE_HALLMARK.
fn rbtcgo_ordain_airgap_chain(dir: &Path) -> rbtcee_Verdict {
    if let Err(v) = rbtcgo_assert_reliquary_touchmark() {
        return v;
    }
    rbtccc_with_ctx(|ctx| zrbtcgo_ordain_airgap_chain_impl(ctx, dir))
}

fn zrbtcgo_ordain_airgap_chain_impl(ctx: &mut rbtcei_Context, dir: &Path) -> rbtcee_Verdict {
    let root = ctx.rbtcei_project_root().to_path_buf();

    // Capture the forge vessel's upstream rust base, elect it and commit it; the
    // ceremony is ensconce -> feoff -> commit -> ordain, conjure then building from
    // the committed anchor as a pure head.
    if let Err(v) = rbtcgo_elect_bole_anchor(ctx, dir, RBTCGO_VESSEL_DIR_AIRGAP_FORGE, "forge") {
        return v;
    }

    // Ordain the forge vessel — now a pure head: it reads no chain and builds from
    // the committed anchor feoff elected above. The forge hallmark becomes the
    // airgap-bottle's base via a hallmark-namespace locator (mechanism (c)).
    let forge_hallmark = match rbtcei_ordain_capture(
        ctx,
        dir,
        RBTCGO_VESSEL_DIR_AIRGAP_FORGE,
        &[],
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_ordain_base!(),
            "-forge", //
        ),
    ) {
        Ok(h) => h,
        Err(v) => return v,
    };

    // Write the hallmark-base locator into airgap-bottle's rbrv.env. The slot
    // points at the forge image inside its hallmark subtree; conjure resolves
    // this locator to a full GAR ref at airgap-bottle build time.
    let airgap_anchor = rbtcei_gar_ref_categorical(
        RBTCGP_GAR_CATEGORY_HALLMARKS,
        RBTCGP_ARK_BASENAME_IMAGE,
        forge_hallmark.trim(),
    );
    if let Err(e) = rbtcgo_write_vessel_env(
        &root,
        RBTCGO_VESSEL_DIR_AIRGAP_BOTTLE,
        RBTCGO_AIRGAP_BASE_ANCHOR_VAR,
        &airgap_anchor,
    ) {
        return rbtcee_Verdict::Fail(format!(
            "write airgap-{} anchor: {}",
            crate::rbtgeb_breviary::RBTGEB_BOTTLE_BASE,
            e, //
        ));
    }
    let _ = std::fs::write(dir.join("airgap-anchor.txt"), &airgap_anchor);

    // Commit the locator write before ordain-airgap: ordain has clean-tree
    // precondition. The forge hallmark's existence in GAR is established by
    // ordain-forge's success above — no separate base-capture validation step.
    if let Err(e) = rbtcee_commit_vessels(
        &root,
        &[RBTCGO_VESSEL_DIR_AIRGAP_BOTTLE],
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_ordain_base!(),
            "-airgap: write forge-",
            crate::rbtgeb_breviary::rbtgeb_hallmark_base!(),
            " locator into airgap-",
            crate::rbtgeb_breviary::rbtgeb_bottle_base!(),
            " base anchor", //
        ),
    ) {
        return rbtcee_Verdict::Fail(e);
    }

    let airgap_hallmark = match rbtcei_ordain_capture(
        ctx,
        dir,
        RBTCGO_VESSEL_DIR_AIRGAP_BOTTLE,
        &[],
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_ordain_base!(),
            "-airgap", //
        ),
    ) {
        Ok(h) => h,
        Err(v) => return v,
    };

    for nameplate in RBTCGO_CONSUMERS_AIRGAP_BOTTLE {
        if let Err(v) = rbtcgo_mitre_nameplate(
            ctx,
            dir,
            nameplate,
            RBTGEC_CONTAINER_BOTTLE,
            &airgap_hallmark,
        ) {
            return v;
        }
    }

    if let Err(e) = rbtcee_commit_nameplates(
        &root,
        RBTCGO_CONSUMERS_AIRGAP_BOTTLE,
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_ordain_base!(),
            "-airgap: airgap-",
            crate::rbtgeb_breviary::rbtgeb_bottle_base!(),
            " ",
            crate::rbtgeb_breviary::rbtgeb_hallmark_base!(),
            " + propagate to moriah", //
        ),
    ) {
        return rbtcee_Verdict::Fail(e);
    }

    rbtcee_Verdict::Pass
}

/// Pin upstream PlantUML by digest. Annex mode reads RBRV_ANNEX_IMAGE from
/// rbev_bottle_plantuml/rbrv.env and mirrors the digest into GAR via Cloud
/// Build (gcrane from reliquary + about/vouch metadata). Propagates plantuml
/// hallmark to pluml via RBRN_BOTTLE_HALLMARK.
fn rbtcgo_ordain_annex_plantuml(dir: &Path) -> rbtcee_Verdict {
    if let Err(v) = rbtcgo_assert_reliquary_touchmark() {
        return v;
    }
    rbtccc_with_ctx(|ctx| zrbtcgo_ordain_annex_plantuml_impl(ctx, dir))
}

fn zrbtcgo_ordain_annex_plantuml_impl(ctx: &mut rbtcei_Context, dir: &Path) -> rbtcee_Verdict {
    let root = ctx.rbtcei_project_root().to_path_buf();

    let hallmark = match rbtcei_ordain_capture(
        ctx,
        dir,
        RBTCGO_VESSEL_DIR_PLANTUML,
        &[],
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_ordain_base!(),
            "-",
            crate::rbtgeb_breviary::rbtgeb_vessel_mode_annex_base!(), //
        ),
    ) {
        Ok(h) => h,
        Err(v) => return v,
    };

    // Verification tail: wrest, plumb_compact, surgical pouch jettison.
    // Pouch jettison + post-rekon proves selective ark deletion preserves
    // image (load-bearing for downstream pluml, which needs only the image).
    // Abjure is omitted because pluml consumes this hallmark.
    let wrest_locator = rbtcei_gar_ref_categorical(
        RBTCGP_GAR_CATEGORY_HALLMARKS,
        RBTCGP_ARK_BASENAME_IMAGE,
        &hallmark,
    );
    if let Err(v) = rbtcei_invoke_or_fail(
        ctx,
        "wrest",
        &wrest_locator,
        RBTGEB_IMAGE_RETRIEVE_HALLMARK_PEDIMENT,
        &[&wrest_locator],
        &[],
        dir,
        concat!(
            "wrest-",
            crate::rbtgeb_breviary::rbtgeb_vessel_mode_annex_base!(), //
        ),
    ) {
        return v;
    }

    let plumb_compact = match rbtcei_invoke_or_fail(
        ctx,
        "plumb_compact",
        &hallmark,
        RBTGEB_ARK_PLUMB_COMPACT_PEDIMENT,
        &[&hallmark],
        &[],
        dir,
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_plumb_base!(),
            "-compact-",
            crate::rbtgeb_breviary::rbtgeb_vessel_mode_annex_base!(), //
        ),
    ) {
        Ok(r) => r,
        Err(v) => return v,
    };
    if !plumb_compact.stdout.contains(&hallmark) {
        return rbtcee_Verdict::Fail(format!(
            "plumb_compact: {} '{}' not in stdout",
            crate::rbtgeb_breviary::RBTGEB_HALLMARK_BASE,
            hallmark, //
        ));
    }
    if !plumb_compact.stdout.contains(concat!(
        crate::rbtgeb_breviary::rbtgeb_hallmark_base_versal!(),
        " ",
        crate::rbtgeb_breviary::rbtgeb_ark_plumb_base_versal!(),
        ":", //
    )) {
        return rbtcee_Verdict::Fail(
            concat!(
                "plumb_compact: expected '",
                crate::rbtgeb_breviary::rbtgeb_hallmark_base_versal!(),
                " ",
                crate::rbtgeb_breviary::rbtgeb_ark_plumb_base_versal!(),
                ":' marker in stdout", //
            )
            .to_string(),
        );
    }

    let jettison_locator = rbtcei_gar_ref_categorical(
        RBTCGP_GAR_CATEGORY_HALLMARKS,
        RBTCGP_ARK_BASENAME_POUCH,
        &hallmark,
    );
    if let Err(v) = rbtcei_invoke_or_fail(
        ctx,
        "jettison",
        &jettison_locator,
        RBTGEB_IMAGE_DELETE_HALLMARK_PEDIMENT,
        &[&jettison_locator],
        &[(RBTCEI_BURE_CONFIRM_KEY, RBTCEI_BURE_CONFIRM_SKIP)],
        dir,
        concat!(
            "jettison-pouch-",
            crate::rbtgeb_breviary::rbtgeb_vessel_mode_annex_base!(), //
        ),
    ) {
        return v;
    }

    let rekon_after = match rbtcei_invoke_or_fail(
        ctx,
        crate::rbtgeb_breviary::RBTGEB_IMAGE_REKON_BASE,
        &hallmark,
        RBTGEB_IMAGE_REKON_PEDIMENT,
        &[&hallmark],
        &[],
        dir,
        concat!(
            crate::rbtgeb_breviary::rbtgeb_image_rekon_base!(),
            "-after-jettison-",
            crate::rbtgeb_breviary::rbtgeb_vessel_mode_annex_base!(), //
        ),
    ) {
        Ok(r) => r,
        Err(v) => return v,
    };
    if rbtcgp_rekon_basename_yes(&rekon_after.stdout, RBTCGP_ARK_BASENAME_POUCH) {
        return rbtcee_Verdict::Fail(format!(
            "{}: pouch still present after jettison\nstdout:\n{}",
            crate::rbtgeb_breviary::RBTGEB_IMAGE_REKON_BASE,
            rekon_after.stdout, //
        ));
    }
    if !rbtcgp_rekon_basename_yes(&rekon_after.stdout, RBTCGP_ARK_BASENAME_IMAGE) {
        return rbtcee_Verdict::Fail(format!(
            "{}: image disappeared after pouch jettison (collateral damage)\nstdout:\n{}",
            crate::rbtgeb_breviary::RBTGEB_IMAGE_REKON_BASE,
            rekon_after.stdout, //
        ));
    }

    for nameplate in RBTCGO_CONSUMERS_PLANTUML_BOTTLE {
        if let Err(v) =
            rbtcgo_mitre_nameplate(ctx, dir, nameplate, RBTGEC_CONTAINER_BOTTLE, &hallmark)
        {
            return v;
        }
    }

    if let Err(e) = rbtcee_commit_nameplates(
        &root,
        RBTCGO_CONSUMERS_PLANTUML_BOTTLE,
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_ordain_base!(),
            "-",
            crate::rbtgeb_breviary::rbtgeb_vessel_mode_annex_base!(),
            ": plantuml-",
            crate::rbtgeb_breviary::rbtgeb_bottle_base!(),
            " ",
            crate::rbtgeb_breviary::rbtgeb_hallmark_base!(),
            " + propagate to pluml", //
        ),
    ) {
        return rbtcee_Verdict::Fail(e);
    }

    rbtcee_Verdict::Pass
}

/// Ordain rbev_graft_demo from its committed RBRV_GRAFT_IMAGE — anointed by
/// the ccyolo kludge case's chain, consumed here as any operator-set regime
/// value, no injection. No consumers — graft-demo is terminal.
fn rbtcgo_ordain_graft_demo(dir: &Path) -> rbtcee_Verdict {
    if let Err(v) = rbtcgo_assert_reliquary_touchmark() {
        return v;
    }
    let probe = rbtccp_Probe {
        name: concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_graft_base!(),
            "-demo ",
            crate::rbtgeb_breviary::rbtgeb_director_anoint_past!(), //
        ),
        check: rbtcgo_probe_graft_anointed,
        remediation: concat!(
            "rerun rbtcgo_kludge_ccyolo (its ",
            crate::rbtgeb_breviary::rbtgeb_director_anoint_base!(),
            " chain writes RBRV_GRAFT_IMAGE) before this case", //
        ),
    };
    if let Err(v) = rbtccp_assert(&probe) {
        return v;
    }
    rbtccc_with_ctx(|ctx| zrbtcgo_ordain_graft_demo_impl(ctx, dir))
}

fn zrbtcgo_ordain_graft_demo_impl(ctx: &mut rbtcei_Context, dir: &Path) -> rbtcee_Verdict {
    // Read the anointed graft image from the committed vessel regime.
    let rbrv = ctx
        .rbtcei_project_root()
        .join(RBTCGO_VESSEL_DIR_GRAFT)
        .join(RBTGEC_RBRV_FILE);
    let graft_image = match rbtcgo_read_env_value(&rbrv, RBTCGO_FIELD_RBRV_GRAFT_IMAGE) {
        Some(v) if !v.trim().is_empty() => v,
        _ => {
            return rbtcee_Verdict::Fail(format!(
                "{} absent from {}",
                RBTCGO_FIELD_RBRV_GRAFT_IMAGE,
                rbrv.display(), //
            ));
        }
    };

    // Capture source layer DiffIDs before ordain — graft pushes bytes through
    // GAR's manifest-envelope normalization; round-trip identity proves the
    // bytes survived unchanged. Doubles as the local-presence gate: the
    // anointed image must still sit in the docker cache from its kludge.
    let source_layers = match rbtcgp_docker_layers_capture(&graft_image) {
        Ok(v) => v,
        Err(e) => {
            return rbtcee_Verdict::Fail(format!(
                "{} image {} inspect: {}",
                crate::rbtgeb_breviary::RBTGEB_DIRECTOR_ANOINT_PAST,
                graft_image,
                e, //
            ));
        }
    };
    let _ = std::fs::write(dir.join("source-layers.txt"), &source_layers);

    let (hallmark, gar_root, ark_stem) = match rbtcei_ordain_capture_full(
        ctx,
        dir,
        RBTCGO_VESSEL_DIR_GRAFT,
        &[],
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_ordain_base!(),
            "-",
            crate::rbtgeb_breviary::rbtgeb_ark_graft_base!(), //
        ),
    ) {
        Ok(facts) => facts,
        Err(v) => return v,
    };

    // Verification tail: wrest, layer-DiffID round-trip, abjure. graft-demo
    // is terminal (no consumers), so abjure is safe.
    let wrest_locator = rbtcei_gar_ref_categorical(
        RBTCGP_GAR_CATEGORY_HALLMARKS,
        RBTCGP_ARK_BASENAME_IMAGE,
        &hallmark,
    );
    if let Err(v) = rbtcei_invoke_or_fail(
        ctx,
        "wrest",
        &wrest_locator,
        RBTGEB_IMAGE_RETRIEVE_HALLMARK_PEDIMENT,
        &[&wrest_locator],
        &[],
        dir,
        concat!(
            "wrest-",
            crate::rbtgeb_breviary::rbtgeb_ark_graft_base!(), //
        ),
    ) {
        return v;
    }

    let image_ref = rbtcei_gar_ref_fact(&gar_root, &ark_stem, RBTCGP_ARK_BASENAME_IMAGE, &hallmark);
    let wrested_layers = match rbtcgp_docker_layers_capture(&image_ref) {
        Ok(v) => v,
        Err(e) => {
            return rbtcee_Verdict::Fail(format!(
                "wrested image inspect: {}",
                e, //
            ));
        }
    };
    let _ = std::fs::write(dir.join("wrested-layers.txt"), &wrested_layers);
    if source_layers != wrested_layers {
        return rbtcee_Verdict::Fail(format!(
            "{} round-trip layer mismatch:\n  source:  {}\n  wrested: {}",
            crate::rbtgeb_breviary::RBTGEB_ARK_GRAFT_BASE,
            source_layers,
            wrested_layers, //
        ));
    }

    if let Err(e) = rbtcgp_docker_rmi(&[&image_ref]) {
        return rbtcee_Verdict::Fail(format!(
            "rmi: {}",
            e, //
        ));
    }

    if let Err(v) = rbtcei_invoke_or_fail(
        ctx,
        crate::rbtgeb_breviary::RBTGEB_ARK_ABJURE_BASE,
        &hallmark,
        RBTGEB_ARK_ABJURE_PEDIMENT,
        &[&hallmark],
        &[(RBTCEI_BURE_CONFIRM_KEY, RBTCEI_BURE_CONFIRM_SKIP)],
        dir,
        concat!(
            crate::rbtgeb_breviary::rbtgeb_ark_abjure_base!(),
            "-",
            crate::rbtgeb_breviary::rbtgeb_ark_graft_base!(), //
        ),
    ) {
        return v;
    }

    rbtcee_Verdict::Pass
}

// ── Case registry ────────────────────────────────────────────

pub static RBTCGO_CASES_ONBOARDING_SEQUENCE: &[rbtcee_Case] = &[
    rbtcee_case!(rbtcgo_conclave_reliquary),
    rbtcee_case!(rbtcgo_kludge_tadmor_onboarding),
    rbtcee_case!(rbtcgo_kludge_ccyolo),
    rbtcee_case!(rbtcgo_ordain_conjure_sentry),
    rbtcee_case!(rbtcgo_ordain_conjure_jupyter),
    rbtcee_case!(rbtcgo_ordain_airgap_chain),
    rbtcee_case!(rbtcgo_ordain_annex_plantuml),
    rbtcee_case!(rbtcgo_ordain_graft_demo), //
];

pub static RBTCGO_FIXTURE_ONBOARDING_SEQUENCE: rbtcee_Fixture = rbtcee_Fixture {
    name: RBTCEM_FIXTURE_ONBOARDING_SEQUENCE,
    disposition: rbtcee_Disposition::StateProgressing,
    setup: None,
    teardown: None,
    cases: RBTCGO_CASES_ONBOARDING_SEQUENCE,
    credless: false,
    tariff: rbtcee_Tariff {
        min_secs: Some(60),
        max_secs: None,
        invocations: None,
    },
};
const _: () = assert!(RBTCGO_FIXTURE_ONBOARDING_SEQUENCE.cases.len() == 8);
