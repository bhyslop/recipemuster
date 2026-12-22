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
# Recipe Bottle Foundry Verify - vouch gate body (guard-free cluster, sourced
# by rbfv0_verify): rbfvg_vouch_gate — the read-only admission check that HEADs
# a hallmark's vouch package manifest in GAR and refuses an image that carries
# none. Submits no Cloud Build and owns no support of its own; it reads no
# ZRBFV0_ kindle constant, taking its probe scratch file from Foundry Core.

set -euo pipefail

# The governed words this file prints, from rb's generated constants. The sourced
# file carries its own inclusion guard, so a sibling sourcing it costs nothing.
source "${BASH_SOURCE[0]%/*}/../rbc0/rbcg_breviary.sh" || buc_die_now "Failed to source rbcg_breviary.sh"

######################################################################
# External Functions (rbfvg_*)

rbfvg_vouch_gate() {
  zrbfv0_sentinel

  buc_doc_brief "Refuse a ${RBCG_HALLMARK_BASE} that carries no ${RBCG_ARK_VOUCH_BASE} in the registry"
  buc_doc_param "${RBCG_VESSEL_BASE}" "${RBCG_VESSEL_BASE_LETTRINE} the ${RBCG_HALLMARK_BASE} belongs to"
  buc_doc_param "${RBCG_HALLMARK_BASE}" "${RBCG_HALLMARK_BASE_LETTRINE} whose ${RBCG_ARK_VOUCH_BASE} is checked"
  buc_doc_shown || return 0

  local -r z_vessel="${1:-}"
  local -r z_hallmark="${2:-}"

  test -n "${z_vessel}"       || buc_die_now "rbfvg_vouch_gate: ${RBCG_VESSEL_BASE} required"
  test -n "${z_hallmark}" || buc_die_now "rbfvg_vouch_gate: ${RBCG_HALLMARK_BASE} required"

  # Vouch package = rbi_hm/<H>/vouch, tag = <H> (hallmark-as-tag).
  local -r z_vouch_tag="${z_hallmark}"
  buc_step "${RBCG_ARK_VOUCH_BASE_LETTRINE} gate: checking ${RBGL_HALLMARKS_ROOT}/${z_hallmark}/${RBGC_ARK_BASENAME_VOUCH}:${z_vouch_tag}"

  local zSECRET_token
  zSECRET_token=$(rbau_token_capture "${RBCC_mantle_director}") \
    || rbau_don_die "${RBCC_mantle_director}"

  local -r z_stderr_file="${ZRBFC0_SCRATCH_FILE}.stderr"
  local z_curl_status=0
  rbuh_request "HEAD" "${ZRBFC0_REGISTRY_API_BASE}/${RBGL_HALLMARKS_ROOT}/${z_hallmark}/${RBGC_ARK_BASENAME_VOUCH}/manifests/${z_vouch_tag}" "${zSECRET_token}" \
      "/dev/null" "${ZRBFC0_SCRATCH_FILE}" "${z_stderr_file}" "" "Accept: */*" "" \
    || z_curl_status=$?
  test "${z_curl_status}" -eq 0 \
    || buc_die_now "rbfvg_vouch_gate: HEAD request failed for ${z_vessel}:${z_vouch_tag} (curl exit ${z_curl_status}) — see ${z_stderr_file}"
  local z_vouch_http_code
  z_vouch_http_code=$(<"${ZRBFC0_SCRATCH_FILE}") || buc_die_now "Failed to read: ${ZRBFC0_SCRATCH_FILE}"

  if test "${z_vouch_http_code}" != "200"; then
    buc_die_now "${RBCG_HALLMARK_BASE_LETTRINE} not ${RBCG_ARK_VOUCH_PAST}: ${z_hallmark} (HTTP ${z_vouch_http_code} — refusing to use unvouched image)"
  fi

  buc_info "${RBCG_ARK_VOUCH_BASE_LETTRINE} verified: ${RBGL_HALLMARKS_ROOT}/${z_hallmark}/${RBGC_ARK_BASENAME_VOUCH}:${z_vouch_tag}"
}

# eof
