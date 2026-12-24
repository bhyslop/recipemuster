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
// RBTDRS — regime-poison fixture: in-universe negative validation.
//
// Each case drives the REAL validate verb against a real regime (in-tree
// tracked baseline, or a staged synthetic one for operator-local regimes) with
// exactly one field corrupted via the regime-poison tweak — zbuv_poison_apply,
// the single BUK regime-load membrane crossed at every regime kindle — and
// asserts the SPECIFIC band code of the gate that rejects:
//
//   RBTGEB_BUSX_REGIME_DENTIL (100)  a regime module's own enforce rule fired
//                             (cross-field, format regex, existence)
//   RBTGEB_BUSX_ENROLL_DENTIL (101)  the buv enrollment pipeline rejected
//                             (buv_vet type/format/enum/range/presence, or
//                              buv_scope_sentinel on an unexpected variable)
//
// Two cases drive ordain in place of a validate verb and carry no poison: each
// meets a conjure vessel's blank base anchor, one over an upstream base and one
// over another vessel's image, and asserts the refusal's directive and that it
// lands before the director signs in (see their section for why no poison).
//
// Asserting the band — not bare nonzero — closes the wrong-layer hole: a
// harness breakage (unbound variable, missing file, refactor typo) exits with
// some other code and fails the case loud, where a bare-nonzero assertion would
// pass on it.
//
// NOT credless, so it cannot ride reveille (whose single tweak slot belongs to
// the credless guard). The per-case poison occupies that slot, so the fixture
// enrolls in picket/bivouac/echelon — see RBTCEA_SUITES.

use std::path::Path;

use crate::rbtcee_case;
use crate::rbtcee_engine::{
    rbtcee_Case,
    rbtcee_Disposition,
    rbtcee_Fixture,
    rbtcee_Tariff,
    rbtcee_Verdict, //
    rbtcee_commit_vessels,
    rbtcee_config_set_field,
};
use crate::rbtcei_invocation::{
    rbtcei_find_tabtarget_global,
    rbtcei_rooted_tabtarget_command,
    RBTCEI_BURE_TWEAK_NAME_KEY,
    RBTCEI_BURE_TWEAK_VALUE_KEY, //
};
use crate::rbtcem_manifest::RBTCEM_FIXTURE_REGIME_POISON;
use crate::rbtgeb_breviary::{
    RBTGEB_ARK_ORDAIN_PEDIMENT,
    RBTGEB_BURC_CONFIG_VALIDATE_PEDIMENT,
    RBTGEB_BURS_STATION_VALIDATE_PEDIMENT,
    RBTGEB_BUSX_ENROLL_DENTIL,
    RBTGEB_BUSX_REGIME_DENTIL,
    RBTGEB_DIRECTOR_FEOFF_PEDIMENT,
    RBTGEB_LODE_ENSCONCE_PEDIMENT,
    RBTGEB_RBRD_VALIDATE_PEDIMENT,
    RBTGEB_RBRN_VALIDATE_PEDIMENT,
    RBTGEB_RBRO_VALIDATE_PEDIMENT,
    RBTGEB_RBRP_VALIDATE_PEDIMENT,
    RBTGEB_RBRR_VALIDATE_PEDIMENT,
    RBTGEB_RBRV_VALIDATE_PEDIMENT, //
};
use crate::rbtgec_consts::{
    RBTGEC_RBRV_FILE,
    RBTGEC_TWEAK_REGIME_POISON, //
};

// Regime variable names referenced by 2+ poison specs — single definition so a
// typo cannot silently poison a different field than intended.
const RBTCHS_VAR_RBRR_RUNTIME_PREFIX: &str = "RBRR_RUNTIME_PREFIX";
const RBTCHS_VAR_RBRD_CLOUD_PREFIX: &str = "RBRD_CLOUD_PREFIX";
const RBTCHS_VAR_RBRD_DEPOT_MONIKER: &str = "RBRD_DEPOT_MONIKER";

// Folio monikers referenced by 2+ cases — a known-good entry-enabled nameplate
// and known-good conjure vessels, all in-tree. Removing any fails the cases loud
// (the verb cannot locate the regime), not silently.
const RBTCHS_NAMEPLATE_TADMOR: &str = "tadmor";
const RBTCHS_VESSEL_BUSYBOX: &str = "rbev_busybox";
const RBTCHS_VESSEL_PLANTUML: &str = "rbev_bottle_plantuml";

// ── Poison harness ──────────────────────────────────────────

/// Launch `colophon` with `folio`, under the regime-poison tweak where `poison`
/// is given, writing its stdout and stderr into the case directory under
/// `label`. `poison` is the BURE_TWEAK_VALUE: "VAR=value" to corrupt a field,
/// bare "VAR" to unset a required one. The corrupted VAR must carry the regime's
/// enroll scope prefix, or the seam rides inert (zbuv_poison_apply's scope
/// guard). The poison rides BURE_TWEAK_NAME + BURE_TWEAK_VALUE as extra env on
/// the one tabtarget-launch constructor; this fixture is not credless, so the
/// slot is free (the rbtcei_invoke conflict gate fires only under the credless
/// guard). Returns the exit code, stdout and stderr, or the failing verdict.
fn rbtchs_poison_drive(
    dir: &Path,
    colophon: &str,
    folio: &[&str],
    poison: Option<&str>,
    label: &str,
) -> Result<(i32, String, String), rbtcee_Verdict> {
    let root = std::env::current_dir().map_err(|e| {
        rbtcee_Verdict::Fail(format!(
            "cannot get cwd: {}",
            e, //
        ))
    })?;
    let tt = rbtcei_find_tabtarget_global(&root, colophon).map_err(rbtcee_Verdict::Fail)?;
    let mut cmd = rbtcei_rooted_tabtarget_command(&tt, dir).map_err(rbtcee_Verdict::Fail)?;
    cmd.args(folio).current_dir(&root);
    if let Some(value) = poison {
        cmd.env(RBTCEI_BURE_TWEAK_NAME_KEY, RBTGEC_TWEAK_REGIME_POISON)
            .env(RBTCEI_BURE_TWEAK_VALUE_KEY, value);
    }
    let output = cmd.output().map_err(|e| {
        rbtcee_Verdict::Fail(format!(
            "{}: failed to run {}: {}",
            label,
            tt.display(),
            e, //
        ))
    })?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let code = output.status.code().unwrap_or(-1);
    let _ = std::fs::write(
        dir.join(format!(
            "{}-stdout.txt",
            label, //
        )),
        &stdout,
    );
    let _ = std::fs::write(
        dir.join(format!(
            "{}-stderr.txt",
            label, //
        )),
        &stderr,
    );
    Ok((code, stdout, stderr))
}

/// Drive a validate tabtarget under the regime-poison tweak, asserting the exit
/// equals `expected_band`. `folio` is the verb's positional args (empty for
/// repo/depot/payor; the nameplate/vessel moniker otherwise).
fn rbtchs_poison(
    dir: &Path,
    validate_colophon: &str,
    folio: &[&str],
    poison: &str,
    expected_band: i32,
    label: &str,
) -> rbtcee_Verdict {
    let (code, stdout, stderr) =
        match rbtchs_poison_drive(dir, validate_colophon, folio, Some(poison), label) {
            Ok(r) => r,
            Err(v) => return v,
        };
    if code != expected_band {
        return rbtcee_Verdict::Fail(format!(
            "{}: {} under poison '{}' exited {} — expected band {}\nstdout:\n{}\n\nstderr:\n{}",
            label,
            validate_colophon,
            poison,
            code,
            expected_band,
            stdout,
            stderr, //
        ));
    }
    rbtcee_Verdict::Pass
}

// ── RBRR (repo) — verb rbw-rrv against the tracked rbrr.env ──

fn rbtchs_rbrr_bad_timeout(dir: &Path) -> rbtcee_Verdict {
    // RBRR_GCB_TIMEOUT enrolls as a plain string; the NNNs format is a
    // zrbrr_enforce regex, so a non-NNNs value rejects in the module → regime.
    rbtchs_poison(
        dir,
        RBTGEB_RBRR_VALIDATE_PEDIMENT,
        &[],
        "RBRR_GCB_TIMEOUT=1200",
        RBTGEB_BUSX_REGIME_DENTIL,
        "rbrr-bad-timeout",
    )
}

fn rbtchs_rbrr_unexpected_var(dir: &Path) -> rbtcee_Verdict {
    // An unenrolled RBRR_* variable trips buv_scope_sentinel → enroll.
    rbtchs_poison(
        dir,
        RBTGEB_RBRR_VALIDATE_PEDIMENT,
        &[],
        "RBRR_BOGUS=foo",
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbrr-unexpected-var",
    )
}

fn rbtchs_rbrr_bad_vessel_dir(dir: &Path) -> rbtcee_Verdict {
    // A nonexistent directory fails the zrbrr_enforce existence check → regime.
    rbtchs_poison(
        dir,
        RBTGEB_RBRR_VALIDATE_PEDIMENT,
        &[],
        concat!(
            "RBRR_VESSEL_DIR=/tmp/nonexistent-rbtdrs-",
            crate::rbtgeb_breviary::rbtgeb_vessel_base!(),
            "-dir", //
        ),
        RBTGEB_BUSX_REGIME_DENTIL,
        concat!(
            "rbrr-bad-",
            crate::rbtgeb_breviary::rbtgeb_vessel_base!(),
            "-dir", //
        ),
    )
}

fn rbtchs_rbrr_bad_secrets_dir(dir: &Path) -> rbtcee_Verdict {
    rbtchs_poison(
        dir,
        RBTGEB_RBRR_VALIDATE_PEDIMENT,
        &[],
        "RBRR_SECRETS_DIR=/tmp/nonexistent-rbtdrs-secrets-dir",
        RBTGEB_BUSX_REGIME_DENTIL,
        "rbrr-bad-secrets-dir",
    )
}

fn rbtchs_rbrr_bad_runtime_prefix_uppercase(dir: &Path) -> rbtcee_Verdict {
    // Valid length, so it clears the buv enroll; uppercase fails the
    // zrbrr_enforce format regex → regime.
    rbtchs_poison(
        dir,
        RBTGEB_RBRR_VALIDATE_PEDIMENT,
        &[],
        &format!(
            "{}=BAD-",
            RBTCHS_VAR_RBRR_RUNTIME_PREFIX, //
        ),
        RBTGEB_BUSX_REGIME_DENTIL,
        "rbrr-bad-runtime-prefix-uppercase",
    )
}

fn rbtchs_rbrr_bad_runtime_prefix_no_trailing_hyphen(dir: &Path) -> rbtcee_Verdict {
    rbtchs_poison(
        dir,
        RBTGEB_RBRR_VALIDATE_PEDIMENT,
        &[],
        &format!(
            "{}=acme",
            RBTCHS_VAR_RBRR_RUNTIME_PREFIX, //
        ),
        RBTGEB_BUSX_REGIME_DENTIL,
        "rbrr-bad-runtime-prefix-no-trailing-hyphen",
    )
}

fn rbtchs_rbrr_bad_runtime_prefix_too_long(dir: &Path) -> rbtcee_Verdict {
    // 12 chars exceeds the buv_string_enroll max (11) → enroll.
    rbtchs_poison(
        dir,
        RBTGEB_RBRR_VALIDATE_PEDIMENT,
        &[],
        &format!(
            "{}=twelvechars-",
            RBTCHS_VAR_RBRR_RUNTIME_PREFIX, //
        ),
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbrr-bad-runtime-prefix-too-long",
    )
}

fn rbtchs_rbrr_bad_substrate_reliquary(dir: &Path) -> rbtcee_Verdict {
    // Legal-empty, so any non-empty value runs the zrbrr_enforce format check;
    // a non-touchmark shape (not r + 12 digits) clears the buv enroll (≤14 chars)
    // but fails the format regex → regime.
    rbtchs_poison(
        dir,
        RBTGEB_RBRR_VALIDATE_PEDIMENT,
        &[],
        "RBRR_SUBSTRATE_RELIQUARY=not-a-relic",
        RBTGEB_BUSX_REGIME_DENTIL,
        "rbrr-bad-substrate-reliquary",
    )
}

// ── RBRD (depot) — verb rbw-rdv against the tracked rbrd.env ─

fn rbtchs_rbrd_missing_moniker(dir: &Path) -> rbtcee_Verdict {
    // Unset a required field → buv presence check → enroll.
    rbtchs_poison(
        dir,
        RBTGEB_RBRD_VALIDATE_PEDIMENT,
        &[],
        RBTCHS_VAR_RBRD_DEPOT_MONIKER,
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbrd-missing-moniker",
    )
}

fn rbtchs_rbrd_bad_moniker(dir: &Path) -> rbtcee_Verdict {
    // Uppercase + hyphen fails the zrbrd_enforce moniker regex → regime.
    rbtchs_poison(
        dir,
        RBTGEB_RBRD_VALIDATE_PEDIMENT,
        &[],
        &format!(
            "{}=BAD-MONIKER",
            RBTCHS_VAR_RBRD_DEPOT_MONIKER, //
        ),
        RBTGEB_BUSX_REGIME_DENTIL,
        "rbrd-bad-moniker",
    )
}

fn rbtchs_rbrd_bad_cloud_prefix_uppercase(dir: &Path) -> rbtcee_Verdict {
    rbtchs_poison(
        dir,
        RBTGEB_RBRD_VALIDATE_PEDIMENT,
        &[],
        &format!(
            "{}=BAD-",
            RBTCHS_VAR_RBRD_CLOUD_PREFIX, //
        ),
        RBTGEB_BUSX_REGIME_DENTIL,
        "rbrd-bad-cloud-prefix-uppercase",
    )
}

fn rbtchs_rbrd_bad_cloud_prefix_no_trailing_hyphen(dir: &Path) -> rbtcee_Verdict {
    rbtchs_poison(
        dir,
        RBTGEB_RBRD_VALIDATE_PEDIMENT,
        &[],
        &format!(
            "{}=acme",
            RBTCHS_VAR_RBRD_CLOUD_PREFIX, //
        ),
        RBTGEB_BUSX_REGIME_DENTIL,
        "rbrd-bad-cloud-prefix-no-trailing-hyphen",
    )
}

fn rbtchs_rbrd_bad_cloud_prefix_too_long(dir: &Path) -> rbtcee_Verdict {
    // 12 chars exceeds the buv_string_enroll max (11) → enroll, before the
    // joint-length enforce ever runs.
    rbtchs_poison(
        dir,
        RBTGEB_RBRD_VALIDATE_PEDIMENT,
        &[],
        &format!(
            "{}=twelvechars-",
            RBTCHS_VAR_RBRD_CLOUD_PREFIX, //
        ),
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbrd-bad-cloud-prefix-too-long",
    )
}

// ── RBRP (payor) — verb rbw-rpv against the tracked rbrp.env ─

fn rbtchs_rbrp_bad_payor_project(dir: &Path) -> rbtcee_Verdict {
    // Valid length, so it clears the buv enroll; fails the zrbrp_enforce
    // payor-project regex → regime.
    rbtchs_poison(
        dir,
        RBTGEB_RBRP_VALIDATE_PEDIMENT,
        &[],
        concat!(
            "RBRP_PAYOR_PROJECT_ID=not-a-",
            crate::rbtgeb_breviary::rbtgeb_payor_base!(),
            "-project", //
        ),
        RBTGEB_BUSX_REGIME_DENTIL,
        concat!(
            "rbrp-bad-",
            crate::rbtgeb_breviary::rbtgeb_payor_base!(),
            "-project", //
        ),
    )
}

// ── BURC (config) — verb buw-rcv against the tracked burc.env ─

fn rbtchs_burc_missing_station_file(dir: &Path) -> rbtcee_Verdict {
    // Unset a required field → buv presence check → enroll.
    rbtchs_poison(
        dir,
        RBTGEB_BURC_CONFIG_VALIDATE_PEDIMENT,
        &[],
        "BURC_STATION_FILE",
        RBTGEB_BUSX_ENROLL_DENTIL,
        "burc-missing-station-file",
    )
}

// ── RBRN (nameplate) — verb rbw-rnv against a real nameplate ─
//
// Folio is an entry-enabled nameplate; all eight cases poison one field of its
// real regime. Seven reject in the buv pipeline (enum, ipv4, presence,
// sentinel); port-conflict is the lone module-enforce case.

fn rbtchs_rbrn_missing_moniker(dir: &Path) -> rbtcee_Verdict {
    // Unset a required field → buv presence check → enroll.
    rbtchs_poison(
        dir,
        RBTGEB_RBRN_VALIDATE_PEDIMENT,
        &[RBTCHS_NAMEPLATE_TADMOR],
        "RBRN_MONIKER",
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbrn-missing-moniker",
    )
}

fn rbtchs_rbrn_invalid_runtime(dir: &Path) -> rbtcee_Verdict {
    // Off-enum value fails the buv_enum_enroll check → enroll.
    rbtchs_poison(
        dir,
        RBTGEB_RBRN_VALIDATE_PEDIMENT,
        &[RBTCHS_NAMEPLATE_TADMOR],
        "RBRN_RUNTIME=invalid",
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbrn-invalid-runtime",
    )
}

fn rbtchs_rbrn_invalid_entry_mode(dir: &Path) -> rbtcee_Verdict {
    rbtchs_poison(
        dir,
        RBTGEB_RBRN_VALIDATE_PEDIMENT,
        &[RBTCHS_NAMEPLATE_TADMOR],
        "RBRN_ENTRY_MODE=bogus",
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbrn-invalid-entry-mode",
    )
}

fn rbtchs_rbrn_invalid_dns_mode(dir: &Path) -> rbtcee_Verdict {
    rbtchs_poison(
        dir,
        RBTGEB_RBRN_VALIDATE_PEDIMENT,
        &[RBTCHS_NAMEPLATE_TADMOR],
        "RBRN_UPLINK_DNS_MODE=bogus",
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbrn-invalid-dns-mode",
    )
}

fn rbtchs_rbrn_invalid_access_mode(dir: &Path) -> rbtcee_Verdict {
    rbtchs_poison(
        dir,
        RBTGEB_RBRN_VALIDATE_PEDIMENT,
        &[RBTCHS_NAMEPLATE_TADMOR],
        "RBRN_UPLINK_ACCESS_MODE=bogus",
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbrn-invalid-access-mode",
    )
}

fn rbtchs_rbrn_invalid_entry_access_mode(dir: &Path) -> rbtcee_Verdict {
    rbtchs_poison(
        dir,
        RBTGEB_RBRN_VALIDATE_PEDIMENT,
        &[RBTCHS_NAMEPLATE_TADMOR],
        "RBRN_ENTRY_ACCESS_MODE=bogus",
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbrn-invalid-entry-access-mode",
    )
}

fn rbtchs_rbrn_bad_ip(dir: &Path) -> rbtcee_Verdict {
    // Malformed address fails the buv_ipv4_enroll check → enroll.
    rbtchs_poison(
        dir,
        RBTGEB_RBRN_VALIDATE_PEDIMENT,
        &[RBTCHS_NAMEPLATE_TADMOR],
        "RBRN_ENCLAVE_BASE_IP=not-an-ip",
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbrn-bad-ip",
    )
}

fn rbtchs_rbrn_unexpected_var(dir: &Path) -> rbtcee_Verdict {
    rbtchs_poison(
        dir,
        RBTGEB_RBRN_VALIDATE_PEDIMENT,
        &[RBTCHS_NAMEPLATE_TADMOR],
        "RBRN_BOGUS=foo",
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbrn-unexpected-var",
    )
}

fn rbtchs_rbrn_port_conflict(dir: &Path) -> rbtcee_Verdict {
    // A workstation port at/above the uplink minimum (a valid port number, so it
    // clears the buv enroll) trips the zrbrn_enforce cross-port check → regime.
    rbtchs_poison(
        dir,
        RBTGEB_RBRN_VALIDATE_PEDIMENT,
        &[RBTCHS_NAMEPLATE_TADMOR],
        "RBRN_ENTRY_PORT_WORKSTATION=10001",
        RBTGEB_BUSX_REGIME_DENTIL,
        "rbrn-port-conflict",
    )
}

// ── RBRV (vessel) — verb rbw-rvv against a real vessel ───────
//
// Mode-specific: the conjure cases use a conjure vessel, the annex case an annex
// vessel, so the gated field being poisoned is active. Folio is the vessel
// moniker (= RBRV_SIGIL).

fn rbtchs_rbrv_missing_sigil(dir: &Path) -> rbtcee_Verdict {
    // Unset a required field → buv presence check → enroll.
    rbtchs_poison(
        dir,
        RBTGEB_RBRV_VALIDATE_PEDIMENT,
        &[RBTCHS_VESSEL_BUSYBOX],
        "RBRV_SIGIL",
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbrv-missing-sigil",
    )
}

fn rbtchs_rbrv_unexpected_var(dir: &Path) -> rbtcee_Verdict {
    rbtchs_poison(
        dir,
        RBTGEB_RBRV_VALIDATE_PEDIMENT,
        &[RBTCHS_VESSEL_BUSYBOX],
        "RBRV_BOGUS=foo",
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbrv-unexpected-var",
    )
}

fn rbtchs_rbrv_partial_conjure(dir: &Path) -> rbtcee_Verdict {
    // Unset a conjure-gated required field on a conjure vessel → enroll.
    rbtchs_poison(
        dir,
        RBTGEB_RBRV_VALIDATE_PEDIMENT,
        &[RBTCHS_VESSEL_BUSYBOX],
        "RBRV_CONJURE_PLATFORMS",
        RBTGEB_BUSX_ENROLL_DENTIL,
        concat!(
            "rbrv-partial-",
            crate::rbtgeb_breviary::rbtgeb_ark_conjure_base!(), //
        ),
    )
}

fn rbtchs_rbrv_no_annex_image(dir: &Path) -> rbtcee_Verdict {
    // Unset the annex-gated required field on an annex vessel → enroll.
    rbtchs_poison(
        dir,
        RBTGEB_RBRV_VALIDATE_PEDIMENT,
        &[RBTCHS_VESSEL_PLANTUML],
        "RBRV_ANNEX_IMAGE",
        RBTGEB_BUSX_ENROLL_DENTIL,
        concat!(
            "rbrv-no-",
            crate::rbtgeb_breviary::rbtgeb_vessel_mode_annex_base!(),
            "-image", //
        ),
    )
}

fn rbtchs_rbrv_annex_image_tag_only(dir: &Path) -> rbtcee_Verdict {
    // A tag-pinned FQIN clears the buv_fqin enroll but lacks the @sha256:<64-hex>
    // digest, tripping the zrbrv_enforce annex-digest check → regime.
    rbtchs_poison(
        dir,
        RBTGEB_RBRV_VALIDATE_PEDIMENT,
        &[RBTCHS_VESSEL_PLANTUML],
        "RBRV_ANNEX_IMAGE=docker.io/plantuml/plantuml-server:1.2024.7",
        RBTGEB_BUSX_REGIME_DENTIL,
        concat!(
            "rbrv-",
            crate::rbtgeb_breviary::rbtgeb_vessel_mode_annex_base!(),
            "-image-tag-only", //
        ),
    )
}

// ── Blank base anchor — ordain refuses on either pool ──
//
// A cloud build takes every base from the depot, on either pool: an ordain of a
// conjure vessel whose populated base slot stands without an anchor refuses
// before the director signs in. The regime-poison tweak cannot carry the blank:
// ordain's vessel load sources the vessel's settings and kindles no regime, so
// the tweak never reaches it. The tether case drives a vessel the tree already
// holds blank, changing nothing. No airgap vessel stands blank, so the airgap
// case blanks the airgap bottle's anchor and commits, drives, then puts the
// prior anchor back and commits again: two commits each run.

/// A tether vessel over an upstream base whose anchor the tree holds blank, and
/// the airgap bottle whose base is the forge vessel's image; ordain takes each
/// by its directory.
const RBTCHS_VESSEL_DIR_CCYOLO: &str = concat!(
    crate::rbtcee_vessels_dir!(),
    "/rbev_bottle_ccyolo", //
);
const RBTCHS_VESSEL_DIR_AIRGAP_BOTTLE: &str = concat!(
    crate::rbtcee_vessels_dir!(),
    "/rbev_bottle_ifrit_airgap", //
);
const RBTCHS_VESSEL_DIR_AIRGAP_FORGE: &str = concat!(
    crate::rbtcee_vessels_dir!(),
    "/rbev_bottle_ifrit_forge", //
);

/// The slot-1 anchor field the airgap case blanks and puts back.
const RBTCHS_ANCHOR_VAR: &str = "RBRV_IMAGE_1_ANCHOR";

/// The director's sign-in step as rbfdb_build announces it; a refusal ahead of
/// authentication leaves it out of the capture.
const RBTCHS_DIRECTOR_AUTH_STEP: &str = concat!(
    "Authenticating as ",
    crate::rbtgeb_breviary::rbtgeb_director_base_lettrine!(), //
);

/// Whether the capture holds a directive line naming `colophon`'s tabtarget
/// with `folio` as its argument, as buc_tabtarget prints one.
fn rbtchs_directive_named(capture: &str, colophon: &str, folio: &str) -> bool {
    let tabtarget = format!(
        "/{}.",
        colophon, //
    );
    let argument = format!(
        " {}",
        folio, //
    );
    capture
        .lines()
        .any(|line| line.contains(&tabtarget) && line.trim_end().ends_with(&argument))
}

/// Judge an ordain of `vessel_dir` that met a blank anchor: a nonzero exit,
/// each `(colophon, folio)` directive line in the capture, and no director
/// sign-in step.
fn rbtchs_blank_anchor_judged(
    vessel_dir: &str,
    directives: &[(&str, &str)],
    label: &str,
    code: i32,
    capture: &str,
) -> rbtcee_Verdict {
    if code == 0 {
        return rbtcee_Verdict::Fail(format!(
            "{}: {} {} over a blank anchor exit 0, expected a refusal:\n{}",
            label,
            RBTGEB_ARK_ORDAIN_PEDIMENT,
            vessel_dir,
            capture, //
        ));
    }
    for (colophon, folio) in directives {
        if !rbtchs_directive_named(capture, colophon, folio) {
            return rbtcee_Verdict::Fail(format!(
                "{}: exit {} without the directive line '{} {}':\n{}",
                label,
                code,
                colophon,
                folio,
                capture, //
            ));
        }
    }
    if capture.contains(RBTCHS_DIRECTOR_AUTH_STEP) {
        return rbtcee_Verdict::Fail(format!(
            "{}: the refusal came after '{}' stood in the capture:\n{}",
            label,
            RBTCHS_DIRECTOR_AUTH_STEP,
            capture, //
        ));
    }
    rbtcee_Verdict::Pass
}

/// Read one field's value from a vessel's rbrv.env; a field the file does not
/// carry reads as an error.
fn rbtchs_vessel_field(root: &Path, vessel_dir: &str, field: &str) -> Result<String, String> {
    let path = root.join(vessel_dir).join(RBTGEC_RBRV_FILE);
    let body = std::fs::read_to_string(&path).map_err(|e| {
        format!(
            "read {}: {}",
            path.display(),
            e, //
        )
    })?;
    let lead = format!(
        "{}=",
        field, //
    );
    body.lines()
        .find_map(|line| line.strip_prefix(&lead))
        .map(|v| v.to_string())
        .ok_or_else(|| {
            format!(
                "{} carries no {}",
                path.display(),
                field, //
            )
        })
}

/// Set the airgap bottle's slot-1 anchor to `value` and commit it.
fn rbtchs_airgap_anchor_commit(root: &Path, value: &str, why: &str) -> Result<(), String> {
    let rbrv = root
        .join(RBTCHS_VESSEL_DIR_AIRGAP_BOTTLE)
        .join(RBTGEC_RBRV_FILE);
    rbtcee_config_set_field(&rbrv, RBTCHS_ANCHOR_VAR, value)?;
    rbtcee_commit_vessels(
        root,
        &[RBTCHS_VESSEL_DIR_AIRGAP_BOTTLE],
        &format!(
            "{}: {} {}",
            RBTCEM_FIXTURE_REGIME_POISON,
            why,
            RBTCHS_ANCHOR_VAR, //
        ),
    )
}

fn rbtchs_rbrv_blank_anchor_upstream_refused(dir: &Path) -> rbtcee_Verdict {
    // Tether vessel held blank in the tree, upstream origin: the directive names
    // ensconce, then feoff. Nothing is edited or committed.
    let label = "rbrv-blank-anchor-upstream-refused";
    let (code, stdout, stderr) = match rbtchs_poison_drive(
        dir,
        RBTGEB_ARK_ORDAIN_PEDIMENT,
        &[RBTCHS_VESSEL_DIR_CCYOLO],
        None,
        label,
    ) {
        Ok(r) => r,
        Err(v) => return v,
    };
    rbtchs_blank_anchor_judged(
        RBTCHS_VESSEL_DIR_CCYOLO,
        &[
            (RBTGEB_LODE_ENSCONCE_PEDIMENT, RBTCHS_VESSEL_DIR_CCYOLO),
            (RBTGEB_DIRECTOR_FEOFF_PEDIMENT, RBTCHS_VESSEL_DIR_CCYOLO), //
        ],
        label,
        code,
        &format!(
            "{}{}",
            stdout,
            stderr, //
        ),
    )
}

fn rbtchs_rbrv_blank_anchor_producer_refused(dir: &Path) -> rbtcee_Verdict {
    // Airgap bottle, producer-vessel origin: blank its anchor and commit, drive,
    // then put the prior anchor back and commit whatever the drive returned. The
    // directive names the forge's ordain.
    let label = "rbrv-blank-anchor-producer-refused";
    let root = match std::env::current_dir() {
        Ok(r) => r,
        Err(e) => {
            return rbtcee_Verdict::Fail(format!(
                "cannot get cwd: {}",
                e, //
            ));
        }
    };
    let prior = match rbtchs_vessel_field(&root, RBTCHS_VESSEL_DIR_AIRGAP_BOTTLE, RBTCHS_ANCHOR_VAR)
    {
        Ok(v) => v,
        Err(e) => return rbtcee_Verdict::Fail(format!("{}: {}", label, e)),
    };
    if let Err(e) = rbtchs_airgap_anchor_commit(&root, "", "blank") {
        let restored = rbtchs_airgap_anchor_commit(&root, &prior, "restore");
        return rbtcee_Verdict::Fail(format!(
            "{}: blank {}: {} (restore: {:?})",
            label,
            RBTCHS_ANCHOR_VAR,
            e,
            restored, //
        ));
    }
    let drive = rbtchs_poison_drive(
        dir,
        RBTGEB_ARK_ORDAIN_PEDIMENT,
        &[RBTCHS_VESSEL_DIR_AIRGAP_BOTTLE],
        None,
        label,
    );
    let restored = rbtchs_airgap_anchor_commit(&root, &prior, "restore");
    let (code, stdout, stderr) = match drive {
        Ok(r) => r,
        Err(v) => return v,
    };
    if let Err(e) = restored {
        return rbtcee_Verdict::Fail(format!(
            "{}: restore {} to '{}': {}",
            label,
            RBTCHS_ANCHOR_VAR,
            prior,
            e, //
        ));
    }
    rbtchs_blank_anchor_judged(
        RBTCHS_VESSEL_DIR_AIRGAP_BOTTLE,
        &[(RBTGEB_ARK_ORDAIN_PEDIMENT, RBTCHS_VESSEL_DIR_AIRGAP_FORGE)],
        label,
        code,
        &format!(
            "{}{}",
            stdout,
            stderr, //
        ),
    )
}

// ── Operator-local regimes — station, oauth, auth ──
//
// These regimes have no in-tree baseline: their files live in the operator's
// station tree, present only on a configured workstation. Each case probes the
// baseline verb un-poisoned first — if it is not green the regime is not
// configured here and the case self-skips (the regime-smoke station precedent);
// when green, the baseline run also proves the poison is the only variable, then
// the poisoned run asserts the band. The poison corrupts an in-memory variable
// in the validate subshell after the file is sourced — it never modifies the
// operator's regime file, so even secret-bearing oauth/auth config is untouched.

/// Operator-local variant of rbtchs_poison: self-skip when the baseline verb is
/// not green (regime absent on this machine), else assert the poisoned band.
fn rbtchs_optional(
    dir: &Path,
    validate_colophon: &str,
    folio: &[&str],
    poison: &str,
    expected_band: i32,
    label: &str,
) -> rbtcee_Verdict {
    let root = match std::env::current_dir() {
        Ok(r) => r,
        Err(e) => {
            return rbtcee_Verdict::Fail(format!(
                "cannot get cwd: {}",
                e, //
            ));
        }
    };
    let tt = match rbtcei_find_tabtarget_global(&root, validate_colophon) {
        Ok(p) => p,
        Err(e) => return rbtcee_Verdict::Fail(e),
    };
    let mut baseline_cmd = match rbtcei_rooted_tabtarget_command(&tt, dir) {
        Ok(c) => c,
        Err(e) => return rbtcee_Verdict::Fail(e),
    };
    let baseline = match baseline_cmd.args(folio).current_dir(&root).output() {
        Ok(o) => o,
        Err(e) => {
            return rbtcee_Verdict::Fail(format!(
                "{}: failed to run {}: {}",
                label,
                tt.display(),
                e, //
            ));
        }
    };
    let base_code = baseline.status.code().unwrap_or(-1);
    let _ = std::fs::write(
        dir.join(format!(
            "{}-baseline-stdout.txt",
            label, //
        )),
        &baseline.stdout,
    );
    let _ = std::fs::write(
        dir.join(format!(
            "{}-baseline-stderr.txt",
            label, //
        )),
        &baseline.stderr,
    );
    if base_code != 0 {
        return rbtcee_Verdict::Skip(format!(
            "{}: {} baseline not green (exit {}) — operator-local regime not configured here",
            label,
            validate_colophon,
            base_code, //
        ));
    }
    rbtchs_poison(dir, validate_colophon, folio, poison, expected_band, label)
}

fn rbtchs_rbro_missing_refresh_token(dir: &Path) -> rbtcee_Verdict {
    rbtchs_optional(
        dir,
        RBTGEB_RBRO_VALIDATE_PEDIMENT,
        &[],
        "RBRO_zSECRET_REFRESH_TOKEN",
        RBTGEB_BUSX_ENROLL_DENTIL,
        "rbro-missing-refresh-token",
    )
}

fn rbtchs_burs_bad_tincture(dir: &Path) -> rbtcee_Verdict {
    // Uppercase clears the length enroll but fails the zburs_enforce regex → regime.
    rbtchs_optional(
        dir,
        RBTGEB_BURS_STATION_VALIDATE_PEDIMENT,
        &[],
        "BURS_TINCTURE=A1",
        RBTGEB_BUSX_REGIME_DENTIL,
        "burs-bad-tincture",
    )
}

// ── Fixture ─────────────────────────────────────────────────

pub static RBTCHS_CASES_REGIME_POISON: &[rbtcee_Case] = &[
    rbtcee_case!(rbtchs_rbrr_bad_timeout),
    rbtcee_case!(rbtchs_rbrr_unexpected_var),
    rbtcee_case!(rbtchs_rbrr_bad_vessel_dir),
    rbtcee_case!(rbtchs_rbrr_bad_secrets_dir),
    rbtcee_case!(rbtchs_rbrr_bad_runtime_prefix_uppercase),
    rbtcee_case!(rbtchs_rbrr_bad_runtime_prefix_no_trailing_hyphen),
    rbtcee_case!(rbtchs_rbrr_bad_runtime_prefix_too_long),
    rbtcee_case!(rbtchs_rbrr_bad_substrate_reliquary),
    rbtcee_case!(rbtchs_rbrd_missing_moniker),
    rbtcee_case!(rbtchs_rbrd_bad_moniker),
    rbtcee_case!(rbtchs_rbrd_bad_cloud_prefix_uppercase),
    rbtcee_case!(rbtchs_rbrd_bad_cloud_prefix_no_trailing_hyphen),
    rbtcee_case!(rbtchs_rbrd_bad_cloud_prefix_too_long),
    rbtcee_case!(rbtchs_rbrp_bad_payor_project),
    rbtcee_case!(rbtchs_burc_missing_station_file),
    rbtcee_case!(rbtchs_rbrn_missing_moniker),
    rbtcee_case!(rbtchs_rbrn_invalid_runtime),
    rbtcee_case!(rbtchs_rbrn_invalid_entry_mode),
    rbtcee_case!(rbtchs_rbrn_invalid_dns_mode),
    rbtcee_case!(rbtchs_rbrn_invalid_access_mode),
    rbtcee_case!(rbtchs_rbrn_invalid_entry_access_mode),
    rbtcee_case!(rbtchs_rbrn_bad_ip),
    rbtcee_case!(rbtchs_rbrn_unexpected_var),
    rbtcee_case!(rbtchs_rbrn_port_conflict),
    rbtcee_case!(rbtchs_rbrv_missing_sigil),
    rbtcee_case!(rbtchs_rbrv_unexpected_var),
    rbtcee_case!(rbtchs_rbrv_partial_conjure),
    rbtcee_case!(rbtchs_rbrv_no_annex_image),
    rbtcee_case!(rbtchs_rbrv_annex_image_tag_only),
    rbtcee_case!(rbtchs_rbrv_blank_anchor_upstream_refused),
    rbtcee_case!(rbtchs_rbrv_blank_anchor_producer_refused),
    rbtcee_case!(rbtchs_rbro_missing_refresh_token),
    rbtcee_case!(rbtchs_burs_bad_tincture), //
];

pub static RBTCHS_FIXTURE_REGIME_POISON: rbtcee_Fixture = rbtcee_Fixture {
    name: RBTCEM_FIXTURE_REGIME_POISON,
    disposition: rbtcee_Disposition::Independent,
    setup: None,
    teardown: None,
    cases: RBTCHS_CASES_REGIME_POISON,
    credless: false,
    tariff: rbtcee_Tariff::RBTCEE_UNCHECKED,
};
