#!/bin/bash
#
# Copyright 2026 Scale Invariant, Inc.
# SPDX-License-Identifier: Apache-2.0
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.
#
# Author: Brad Hyslop <bhyslop@scaleinvariant.org>
#
# Recipe Bottle Common Vocabulary — handbook-facing constants
#
# Kindled after regime loads (needs RBRR_PUBLIC_DOCS_URL, which may be blank,
# and RBCC_olympiad_name).  Sources rb's generated constants itself, which give
# every link its page and fragment, and kindles nothing — the consuming _cli.sh
# is responsible for sourcing buym_yelp.sh, rbcc_constants.sh and this file,
# then calling zrbyc_kindle.
#
# Contents organized by kind:
#
#   0. The address every printed link opens, built here and nowhere else:
#      RBYC_DOCS_BASE, the directory the pages stand in, and
#      RBYC_README_URL, the README page joined after it.
#
#   1. Linked-term yelp fragments (RBYC_DEPOT, RBYC_VESSEL, ...) —
#      diastema-marked yelp fragments for interpolation into buh_line:
#          buh_line "A ${RBYC_DEPOT} is where images live."
#      Variant forms (_S plural, _P possessive) use alternate display text.
#
#   2. Probe markers (RBYC_PROBE_YES / RBYC_PROBE_NO) — pass/warn yawp
#      captures for handbook status indicators.
#
#   3. Handbook env var metadata (RBYC_HANDBOOK_*_NAME / _REF) — bare
#      strings naming the learner-facing env vars that handbooks teach
#      learners to export and consume. _NAME for export-teaching lines,
#      _REF for command-arg interpolation.

set -euo pipefail

# Multiple inclusion detection
test -z "${ZRBYC_SOURCED:-}" || buc_die_now "Module rbyc multiply sourced - check sourcing hierarchy"
ZRBYC_SOURCED=1

# The surface forms of the governed words this module speaks. The sourced file
# carries its own inclusion guard, so a sibling sourcing it costs nothing.
source "${BASH_SOURCE[0]%/*}/../../buk/bub0/bubg_breviary.sh" || buc_die_now "Failed to source bubg_breviary.sh"

# rb's generated constants: the page and the fragment every link opens. The
# sourced file carries its own inclusion guard, so a sibling sourcing it costs
# nothing.
source "${BASH_SOURCE[0]%/*}/../rbc0/rbcg_breviary.sh" || buc_die_now "Failed to source rbcg_breviary.sh"

######################################################################
# Module kindle

zrbyc_kindle() {
  test -z "${ZRBYC_KINDLED:-}" || buc_die_now "Module rbyc already kindled"

  zbuym_sentinel

  # --- The address every link opens ---
  #
  # Blank, the setting leaves the pages of the olympiad this kit was released as.
  # Filled, it is the address of a README.md to open instead, and its directory
  # is kept, so the pages beside that README open from the same place.
  local z_base="https://github.com/scaleinv/recipebottle/blob/${RBCC_olympiad_name}"
  test -z "${RBRR_PUBLIC_DOCS_URL}" || z_base="${RBRR_PUBLIC_DOCS_URL%/*}"
  readonly RBYC_DOCS_BASE="${z_base}"
  readonly RBYC_README_PAGE="README.md"
  readonly RBYC_README_URL="${RBYC_DOCS_BASE}/${RBYC_README_PAGE}"

  # --- Paddock anchor inventory ---

  # Operations
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGO_ARK_ORDAIN_PROSOPON_PAGE}" "${RBCG_RBSGO_ARK_ORDAIN_PROSOPON_FRAGMENT}" "${RBCG_RBSGO_ARK_ORDAIN_PROSOPON}"; local -r z_ordain="${z_buym_yelp}"; readonly RBYC_ORDAIN="${z_ordain}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBRV_VESSEL_MODE_CONJURE_PROSOPON_PAGE}" "${RBCG_RBRV_VESSEL_MODE_CONJURE_PROSOPON_FRAGMENT}" "${RBCG_RBRV_VESSEL_MODE_CONJURE_PROSOPON}"; local -r z_conjure="${z_buym_yelp}"; readonly RBYC_CONJURE="${z_conjure}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBRV_VESSEL_MODE_ANNEX_PROSOPON_PAGE}" "${RBCG_RBRV_VESSEL_MODE_ANNEX_PROSOPON_FRAGMENT}" "${RBCG_RBRV_VESSEL_MODE_ANNEX_PROSOPON}"; local -r z_annex="${z_buym_yelp}"; readonly RBYC_ANNEX="${z_annex}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBRV_VESSEL_MODE_GRAFT_PROSOPON_PAGE}" "${RBCG_RBRV_VESSEL_MODE_GRAFT_PROSOPON_FRAGMENT}" "${RBCG_RBRV_VESSEL_MODE_GRAFT_PROSOPON}"; local -r z_graft="${z_buym_yelp}"; readonly RBYC_GRAFT="${z_graft}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGO_ARK_KLUDGE_PROSOPON_PAGE}" "${RBCG_RBSGO_ARK_KLUDGE_PROSOPON_FRAGMENT}" "${RBCG_RBSGO_ARK_KLUDGE_PROSOPON}"; local -r z_kludge="${z_buym_yelp}"; readonly RBYC_KLUDGE="${z_kludge}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGO_ARK_KLUDGE_PROSOPON_PAGE}" "${RBCG_RBSGO_ARK_KLUDGE_PROSOPON_FRAGMENT}" "${RBCG_ARK_KLUDGE_PAST_LETTRINE}"; local -r z_kludge_d="${z_buym_yelp}"; readonly RBYC_KLUDGE_D="${z_kludge_d}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGO_ARK_SUMMON_PROSOPON_PAGE}" "${RBCG_RBSGO_ARK_SUMMON_PROSOPON_FRAGMENT}" "${RBCG_RBSGO_ARK_SUMMON_PROSOPON}"; local -r z_summon="${z_buym_yelp}"; readonly RBYC_SUMMON="${z_summon}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGO_ARK_PLUMB_PROSOPON_PAGE}" "${RBCG_RBSGO_ARK_PLUMB_PROSOPON_FRAGMENT}" "${RBCG_RBSGO_ARK_PLUMB_PROSOPON}"; local -r z_plumb="${z_buym_yelp}"; readonly RBYC_PLUMB="${z_plumb}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGO_HALLMARK_TALLY_PROSOPON_PAGE}" "${RBCG_RBSGO_HALLMARK_TALLY_PROSOPON_FRAGMENT}" "${RBCG_RBSGO_HALLMARK_TALLY_PROSOPON}"; local -r z_tally="${z_buym_yelp}"; readonly RBYC_TALLY="${z_tally}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGO_ARK_VOUCH_PROSOPON_PAGE}" "${RBCG_RBSGO_ARK_VOUCH_PROSOPON_FRAGMENT}" "${RBCG_RBSGO_ARK_VOUCH_PROSOPON}"; local -r z_vouch="${z_buym_yelp}"; readonly RBYC_VOUCH="${z_vouch}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGO_DEPOT_LEVY_PROSOPON_PAGE}" "${RBCG_RBSGO_DEPOT_LEVY_PROSOPON_FRAGMENT}" "${RBCG_RBSGO_DEPOT_LEVY_PROSOPON}"; local -r z_levy="${z_buym_yelp}"; readonly RBYC_LEVY="${z_levy}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSCC_CHARGE_PROSOPON_PAGE}" "${RBCG_RBSCC_CHARGE_PROSOPON_FRAGMENT}" "${RBCG_RBSCC_CHARGE_PROSOPON}"; local -r z_charge="${z_buym_yelp}"; readonly RBYC_CHARGE="${z_charge}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSCC_CHARGE_PROSOPON_PAGE}" "${RBCG_RBSCC_CHARGE_PROSOPON_FRAGMENT}" "${RBCG_CHARGE_PAST_LETTRINE}"; local -r z_charge_d="${z_buym_yelp}"; readonly RBYC_CHARGE_D="${z_charge_d}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSCC_QUENCH_PROSOPON_PAGE}" "${RBCG_RBSCC_QUENCH_PROSOPON_FRAGMENT}" "${RBCG_RBSCC_QUENCH_PROSOPON}"; local -r z_quench="${z_buym_yelp}"; readonly RBYC_QUENCH="${z_quench}"

  # Artifacts and infrastructure
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGA_VESSEL_PROSOPON_PAGE}" "${RBCG_RBSGA_VESSEL_PROSOPON_FRAGMENT}" "${RBCG_RBSGA_VESSEL_PROSOPON}"; local -r z_vessel="${z_buym_yelp}"; readonly RBYC_VESSEL="${z_vessel}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGA_HALLMARK_PROSOPON_PAGE}" "${RBCG_RBSGA_HALLMARK_PROSOPON_FRAGMENT}" "${RBCG_RBSGA_HALLMARK_PROSOPON}"; local -r z_hallmark="${z_buym_yelp}"; readonly RBYC_HALLMARK="${z_hallmark}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGI_DEPOT_PROSOPON_PAGE}" "${RBCG_RBSGI_DEPOT_PROSOPON_FRAGMENT}" "${RBCG_RBSGI_DEPOT_PROSOPON}"; local -r z_depot="${z_buym_yelp}"; readonly RBYC_DEPOT="${z_depot}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSOR_RELIQUARY_PROSOPON_PAGE}" "${RBCG_RBSOR_RELIQUARY_PROSOPON_FRAGMENT}" "${RBCG_RBSOR_RELIQUARY_PROSOPON}"; local -r z_reliquary="${z_buym_yelp}"; readonly RBYC_RELIQUARY="${z_reliquary}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGA_ARK_POUCH_PROSOPON_PAGE}" "${RBCG_RBSGA_ARK_POUCH_PROSOPON_FRAGMENT}" "${RBCG_RBSGA_ARK_POUCH_PROSOPON}"; local -r z_pouch="${z_buym_yelp}"; readonly RBYC_POUCH="${z_pouch}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSAT_NAMEPLATE_PROSOPON_PAGE}" "${RBCG_RBSAT_NAMEPLATE_PROSOPON_FRAGMENT}" "${RBCG_RBSAT_NAMEPLATE_PROSOPON}"; local -r z_nameplate="${z_buym_yelp}"; readonly RBYC_NAMEPLATE="${z_nameplate}"

  # Egress modes
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGI_TETHERED_PROSOPON_PAGE}" "${RBCG_RBSGI_TETHERED_PROSOPON_FRAGMENT}" "${RBCG_RBSGI_TETHERED_PROSOPON}"; local -r z_tethered="${z_buym_yelp}"; readonly RBYC_TETHERED="${z_tethered}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGI_AIRGAP_PROSOPON_PAGE}" "${RBCG_RBSGI_AIRGAP_PROSOPON_FRAGMENT}" "${RBCG_RBSGI_AIRGAP_PROSOPON}"; local -r z_airgap="${z_buym_yelp}"; readonly RBYC_AIRGAP="${z_airgap}"

  # Crucible components
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSCC_CRUCIBLE_PROSOPON_PAGE}" "${RBCG_RBSCC_CRUCIBLE_PROSOPON_FRAGMENT}" "${RBCG_RBSCC_CRUCIBLE_PROSOPON}"; local -r z_crucible="${z_buym_yelp}"; readonly RBYC_CRUCIBLE="${z_crucible}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSAT_ENCLAVE_NETWORK_PROSOPON_PAGE}" "${RBCG_RBSAT_ENCLAVE_NETWORK_PROSOPON_FRAGMENT}" "${RBCG_RBSAT_ENCLAVE_NETWORK_PROSOPON}"; local -r z_enclave="${z_buym_yelp}"; readonly RBYC_ENCLAVE="${z_enclave}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSAT_SENTRY_CONTAINER_PROSOPON_PAGE}" "${RBCG_RBSAT_SENTRY_CONTAINER_PROSOPON_FRAGMENT}" "${RBCG_RBSAT_SENTRY_CONTAINER_PROSOPON}"; local -r z_sentry="${z_buym_yelp}"; readonly RBYC_SENTRY="${z_sentry}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSAT_SENTRY_CONTAINER_PROSOPON_PAGE}" "${RBCG_RBSAT_SENTRY_CONTAINER_PROSOPON_FRAGMENT}" "${RBCG_SENTRY_PLURAL_LETTRINE}"; local -r z_sentry_s="${z_buym_yelp}"; readonly RBYC_SENTRY_S="${z_sentry_s}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSAT_SENTRY_CONTAINER_PROSOPON_PAGE}" "${RBCG_RBSAT_SENTRY_CONTAINER_PROSOPON_FRAGMENT}" "${RBCG_SENTRY_POSSESSIVE_LETTRINE}"; local -r z_sentry_p="${z_buym_yelp}"; readonly RBYC_SENTRY_P="${z_sentry_p}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSAT_PENTACLE_CONTAINER_PROSOPON_PAGE}" "${RBCG_RBSAT_PENTACLE_CONTAINER_PROSOPON_FRAGMENT}" "${RBCG_RBSAT_PENTACLE_CONTAINER_PROSOPON}"; local -r z_pentacle="${z_buym_yelp}"; readonly RBYC_PENTACLE="${z_pentacle}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSAT_BOTTLE_CONTAINER_PROSOPON_PAGE}" "${RBCG_RBSAT_BOTTLE_CONTAINER_PROSOPON_FRAGMENT}" "${RBCG_RBSAT_BOTTLE_CONTAINER_PROSOPON}"; local -r z_bottle="${z_buym_yelp}"; readonly RBYC_BOTTLE="${z_bottle}"

  # Roles
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSFR_PAYOR_PROSOPON_PAGE}" "${RBCG_RBSFR_PAYOR_PROSOPON_FRAGMENT}" "${RBCG_RBSFR_PAYOR_PROSOPON}"; local -r z_payor="${z_buym_yelp}"; readonly RBYC_PAYOR="${z_payor}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSFR_GOVERNOR_PROSOPON_PAGE}" "${RBCG_RBSFR_GOVERNOR_PROSOPON_FRAGMENT}" "${RBCG_RBSFR_GOVERNOR_PROSOPON}"; local -r z_governor="${z_buym_yelp}"; readonly RBYC_GOVERNOR="${z_governor}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSFR_DIRECTOR_PROSOPON_PAGE}" "${RBCG_RBSFR_DIRECTOR_PROSOPON_FRAGMENT}" "${RBCG_RBSFR_DIRECTOR_PROSOPON}"; local -r z_director="${z_buym_yelp}"; readonly RBYC_DIRECTOR="${z_director}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSFR_RETRIEVER_PROSOPON_PAGE}" "${RBCG_RBSFR_RETRIEVER_PROSOPON_FRAGMENT}" "${RBCG_RBSFR_RETRIEVER_PROSOPON}"; local -r z_retriever="${z_buym_yelp}"; readonly RBYC_RETRIEVER="${z_retriever}"

  # Infrastructure concepts
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSUW_TABTARGET_PROSOPON_PAGE}" "${RBCG_RBSUW_TABTARGET_PROSOPON_FRAGMENT}" "${RBCG_RBSUW_TABTARGET_PROSOPON}"; local -r z_tabtarget="${z_buym_yelp}"; readonly RBYC_TABTARGET="${z_tabtarget}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSUW_REGIME_PROSOPON_PAGE}" "${RBCG_RBSUW_REGIME_PROSOPON_FRAGMENT}" "${RBCG_RBSUW_REGIME_PROSOPON}"; local -r z_regime="${z_buym_yelp}"; readonly RBYC_REGIME="${z_regime}"

  # Regime file types
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBRP_REGIME_PROSOPON_PAGE}" "${RBCG_RBRP_REGIME_PROSOPON_FRAGMENT}" "${RBCG_RBRP_REGIME_PROSOPON}"; local -r z_rbrp="${z_buym_yelp}"; readonly RBYC_RBRP="${z_rbrp}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBRR_REGIME_PROSOPON_PAGE}" "${RBCG_RBRR_REGIME_PROSOPON_FRAGMENT}" "${RBCG_RBRR_REGIME_PROSOPON}"; local -r z_rbrr="${z_buym_yelp}"; readonly RBYC_RBRR="${z_rbrr}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBRD_REGIME_PROSOPON_PAGE}" "${RBCG_RBRD_REGIME_PROSOPON_FRAGMENT}" "${RBCG_RBRD_REGIME_PROSOPON}"; local -r z_rbrd="${z_buym_yelp}"; readonly RBYC_RBRD="${z_rbrd}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBRN_REGIME_PROSOPON_PAGE}" "${RBCG_RBRN_REGIME_PROSOPON_FRAGMENT}" "${RBCG_RBRN_REGIME_PROSOPON}"; local -r z_rbrn="${z_buym_yelp}"; readonly RBYC_RBRN="${z_rbrn}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBRV_REGIME_PROSOPON_PAGE}" "${RBCG_RBRV_REGIME_PROSOPON_FRAGMENT}" "${RBCG_RBRV_REGIME_PROSOPON}"; local -r z_rbrv="${z_buym_yelp}"; readonly RBYC_RBRV="${z_rbrv}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSUW_BURC_PROSOPON_PAGE}" "${RBCG_RBSUW_BURC_PROSOPON_FRAGMENT}" "${RBCG_RBSUW_BURC_PROSOPON}"; local -r z_burc="${z_buym_yelp}"; readonly RBYC_BURC="${z_burc}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSUW_BURS_PROSOPON_PAGE}" "${RBCG_RBSUW_BURS_PROSOPON_FRAGMENT}" "${RBCG_RBSUW_BURS_PROSOPON}"; local -r z_burs="${z_buym_yelp}"; readonly RBYC_BURS="${z_burs}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBRO_REGIME_PROSOPON_PAGE}" "${RBCG_RBRO_REGIME_PROSOPON_FRAGMENT}" "${RBCG_RBRO_REGIME_PROSOPON}"; local -r z_rbro="${z_buym_yelp}"; readonly RBYC_RBRO="${z_rbro}"

  # --- Additional anchors used in handbooks ---

  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSOR_README_PROSOPON_PAGE}" "${RBCG_RBSOR_README_PROSOPON_FRAGMENT}" "Recipe ${RBCG_BOTTLE_BASE_LETTRINE}"; local -r z_recipe_bottle="${z_buym_yelp}"; readonly RBYC_RECIPE_BOTTLE="${z_recipe_bottle}"

  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSCC_RACK_PROSOPON_PAGE}" "${RBCG_RBSCC_RACK_PROSOPON_FRAGMENT}" "${RBCG_RBSCC_RACK_PROSOPON}"; local -r z_rack="${z_buym_yelp}"; readonly RBYC_RACK="${z_rack}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGI_MANOR_PROSOPON_PAGE}" "${RBCG_RBSGI_MANOR_PROSOPON_FRAGMENT}" "${RBCG_RBSGI_MANOR_PROSOPON}"; local -r z_manor="${z_buym_yelp}"; readonly RBYC_MANOR="${z_manor}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSCP_CCYOLO_PROSOPON_PAGE}" "${RBCG_RBSCP_CCYOLO_PROSOPON_FRAGMENT}" "${RBCG_RBSCP_CCYOLO_PROSOPON}"; local -r z_ccyolo="${z_buym_yelp}"; readonly RBYC_CCYOLO="${z_ccyolo}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSIF_IFRIT_PROSOPON_PAGE}" "${RBCG_RBSIF_IFRIT_PROSOPON_FRAGMENT}" "${RBCG_RBSIF_IFRIT_PROSOPON}"; local -r z_ifrit="${z_buym_yelp}"; readonly RBYC_IFRIT="${z_ifrit}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSCT_THEURGE_PROSOPON_PAGE}" "${RBCG_RBSCT_THEURGE_PROSOPON_FRAGMENT}" "${RBCG_RBSCT_THEURGE_PROSOPON}"; local -r z_theurge="${z_buym_yelp}"; readonly RBYC_THEURGE="${z_theurge}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGO_ARK_ABJURE_PROSOPON_PAGE}" "${RBCG_RBSGO_ARK_ABJURE_PROSOPON_FRAGMENT}" "${RBCG_RBSGO_ARK_ABJURE_PROSOPON}"; local -r z_abjure="${z_buym_yelp}"; readonly RBYC_ABJURE="${z_abjure}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGO_IMAGE_REKON_PROSOPON_PAGE}" "${RBCG_RBSGO_IMAGE_REKON_PROSOPON_FRAGMENT}" "${RBCG_RBSGO_IMAGE_REKON_PROSOPON}"; local -r z_rekon="${z_buym_yelp}"; readonly RBYC_REKON="${z_rekon}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSOR_LOG_PROSOPON_PAGE}" "${RBCG_RBSOR_LOG_PROSOPON_FRAGMENT}" "${RBCG_RBSOR_LOG_PROSOPON}"; local -r z_log="${z_buym_yelp}"; readonly RBYC_LOG="${z_log}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSOR_TRANSCRIPT_PROSOPON_PAGE}" "${RBCG_RBSOR_TRANSCRIPT_PROSOPON_FRAGMENT}" "${RBCG_RBSOR_TRANSCRIPT_PROSOPON}"; local -r z_transcript="${z_buym_yelp}"; readonly RBYC_TRANSCRIPT="${z_transcript}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSOR_OUTPUT_PROSOPON_PAGE}" "${RBCG_RBSOR_OUTPUT_PROSOPON_FRAGMENT}" "${RBCG_RBSOR_OUTPUT_PROSOPON}"; local -r z_output="${z_buym_yelp}"; readonly RBYC_OUTPUT="${z_output}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSOR_PROVENANCE_PROSOPON_PAGE}" "${RBCG_RBSOR_PROVENANCE_PROSOPON_FRAGMENT}" "${RBCG_RBSOR_PROVENANCE_PROSOPON}"; local -r z_provenance="${z_buym_yelp}"; readonly RBYC_PROVENANCE="${z_provenance}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSOR_SBOM_PROSOPON_PAGE}" "${RBCG_RBSOR_SBOM_PROSOPON_FRAGMENT}" "${RBCG_RBSOR_SBOM_PROSOPON}"; local -r z_sbom="${z_buym_yelp}"; readonly RBYC_SBOM="${z_sbom}"

  # --- Variant forms (plural, possessive) ---

  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGA_HALLMARK_PROSOPON_PAGE}" "${RBCG_RBSGA_HALLMARK_PROSOPON_FRAGMENT}" "${RBCG_HALLMARK_PLURAL_LETTRINE}"; local -r z_hallmarks="${z_buym_yelp}"; readonly RBYC_HALLMARKS="${z_hallmarks}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSAT_NAMEPLATE_PROSOPON_PAGE}" "${RBCG_RBSAT_NAMEPLATE_PROSOPON_FRAGMENT}" "${RBCG_NAMEPLATE_PLURAL_LETTRINE}"; local -r z_nameplates="${z_buym_yelp}"; readonly RBYC_NAMEPLATES="${z_nameplates}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGA_VESSEL_PROSOPON_PAGE}" "${RBCG_RBSGA_VESSEL_PROSOPON_FRAGMENT}" "${RBCG_VESSEL_PLURAL_LETTRINE}"; local -r z_vessels="${z_buym_yelp}"; readonly RBYC_VESSELS="${z_vessels}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSCC_CRUCIBLE_PROSOPON_PAGE}" "${RBCG_RBSCC_CRUCIBLE_PROSOPON_FRAGMENT}" "Crucibles"; local -r z_crucibles="${z_buym_yelp}"; readonly RBYC_CRUCIBLES="${z_crucibles}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSFR_DIRECTOR_PROSOPON_PAGE}" "${RBCG_RBSFR_DIRECTOR_PROSOPON_FRAGMENT}" "${RBCG_DIRECTOR_PLURAL_LETTRINE}"; local -r z_directors="${z_buym_yelp}"; readonly RBYC_DIRECTORS="${z_directors}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSFR_RETRIEVER_PROSOPON_PAGE}" "${RBCG_RBSFR_RETRIEVER_PROSOPON_FRAGMENT}" "${RBCG_RETRIEVER_PLURAL_LETTRINE}"; local -r z_retrievers="${z_buym_yelp}"; readonly RBYC_RETRIEVERS="${z_retrievers}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSUW_TABTARGET_PROSOPON_PAGE}" "${RBCG_RBSUW_TABTARGET_PROSOPON_FRAGMENT}" "${BUBG_TABTARGET_PLURAL_LETTRINE}"; local -r z_tabtargets="${z_buym_yelp}"; readonly RBYC_TABTARGETS="${z_tabtargets}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSUW_REGIME_PROSOPON_PAGE}" "${RBCG_RBSUW_REGIME_PROSOPON_FRAGMENT}" "Regimes"; local -r z_regimes="${z_buym_yelp}"; readonly RBYC_REGIMES="${z_regimes}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSOR_LOG_PROSOPON_PAGE}" "${RBCG_RBSOR_LOG_PROSOPON_FRAGMENT}" "Logs"; local -r z_logs="${z_buym_yelp}"; readonly RBYC_LOGS="${z_logs}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGI_MANOR_PROSOPON_PAGE}" "${RBCG_RBSGI_MANOR_PROSOPON_FRAGMENT}" "${RBCG_MANOR_POSSESSIVE_LETTRINE}"; local -r z_manors="${z_buym_yelp}"; readonly RBYC_MANORS="${z_manors}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSFR_PAYOR_PROSOPON_PAGE}" "${RBCG_RBSFR_PAYOR_PROSOPON_FRAGMENT}" "${RBCG_PAYOR_POSSESSIVE_LETTRINE}"; local -r z_payors="${z_buym_yelp}"; readonly RBYC_PAYORS="${z_payors}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBRV_VESSEL_MODE_CONJURE_PROSOPON_PAGE}" "${RBCG_RBRV_VESSEL_MODE_CONJURE_PROSOPON_FRAGMENT}" "${RBCG_ARK_CONJURE_PAST_LETTRINE}"; local -r z_conjured="${z_buym_yelp}"; readonly RBYC_CONJURED="${z_conjured}"
  buym_link_yawp "${RBYC_DOCS_BASE}/${RBCG_RBSGO_ARK_VOUCH_PROSOPON_PAGE}" "${RBCG_RBSGO_ARK_VOUCH_PROSOPON_FRAGMENT}" "${RBCG_ARK_VOUCH_PAST_LETTRINE}"; local -r z_vouched="${z_buym_yelp}"; readonly RBYC_VOUCHED="${z_vouched}"

  # --- Probe markers (pass/warn for handbook status probes) ---

  buym_pass_yawp " [*] "; local -r z_probe_yes="${z_buym_yelp}"; readonly RBYC_PROBE_YES="${z_probe_yes}"
  buym_warn_yawp " [ ] "; local -r z_probe_no="${z_buym_yelp}"; readonly RBYC_PROBE_NO="${z_probe_no}"

  # --- Handbook env var metadata (learner-facing shell vars) ---
  #
  # _NAME: env var name for buh_code "export ___=..." teaching lines.
  # _REF:  interpolation-ready "${HANDBOOK_*}" literal for buh_tt args.
  # Prefix centralizes HANDBOOK_↔ONBOARDING_ swap as a one-line change.

  readonly RBYC_HANDBOOK_ENV_PREFIX="HANDBOOK_"

  readonly RBYC_HANDBOOK_VESSEL_NAME="${RBYC_HANDBOOK_ENV_PREFIX}${RBCG_VESSEL_BASE_VERSAL}"
  readonly RBYC_HANDBOOK_VESSEL_REF="\${${RBYC_HANDBOOK_VESSEL_NAME}}"

  readonly RBYC_HANDBOOK_NAMEPLATE_NAME="${RBYC_HANDBOOK_ENV_PREFIX}${RBCG_NAMEPLATE_BASE_VERSAL}"
  readonly RBYC_HANDBOOK_NAMEPLATE_REF="\${${RBYC_HANDBOOK_NAMEPLATE_NAME}}"

  readonly RBYC_HANDBOOK_HALLMARK_NAME="${RBYC_HANDBOOK_ENV_PREFIX}${RBCG_HALLMARK_BASE_VERSAL}"
  readonly RBYC_HANDBOOK_HALLMARK_REF="\${${RBYC_HANDBOOK_HALLMARK_NAME}}"

  readonly ZRBYC_KINDLED=1
}

zrbyc_sentinel() {
  test "${ZRBYC_KINDLED:-}" = "1" || buc_die_now "Module rbyc not kindled - call zrbyc_kindle first"
}

# eof
