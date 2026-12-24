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
# Recipe Bottle Foundry Kludge - local image build for development (no Cloud Build, no GAR, no credentials)

set -euo pipefail

# Multiple inclusion detection
test -z "${ZRBFK_SOURCED:-}" || buc_die_now "Module rbfk multiply sourced - check sourcing hierarchy"
ZRBFK_SOURCED=1

source "${BASH_SOURCE[0]%/*}/../rbc0/rbcg_breviary.sh" || buc_die_now "Failed to source rbcg_breviary.sh"

######################################################################
# Internal Functions (zrbfk_*)

zrbfk_kindle() {
  test -z "${ZRBFK_KINDLED:-}" || buc_die_now "Module rbfk already kindled"

  buc_log_args 'Validate Foundry Core is kindled'
  zrbfc0_sentinel

  buc_log_args 'Define forensic temp prefix for docker image inspect stderr capture'
  readonly ZRBFK_INSPECT_STDERR_PREFIX="${BURD_TEMP_DIR}/rbfk_inspect_stderr_"

  buc_log_args 'Define temp file for the HEAD short-sha read that mints the hallmark'
  readonly ZRBFK_HEAD_SHA_FILE="${BURD_TEMP_DIR}/rbfk_head_short_sha.txt"

  buc_log_args 'Initialize mutable image-presence inspect counter'
  z_rbfk_inspect_counter=0

  readonly ZRBFK_KINDLED=1
}

zrbfk_sentinel() {
  test "${ZRBFK_KINDLED:-}" = "1" || buc_die_now "Module rbfk not kindled - call zrbfk_kindle first"
  zrbfc0_sentinel
}

# Image-Presence Predicate
#
# Wraps `docker image inspect` so stderr lands in a counter-discriminated
# forensic temp file rather than the terminal. Returns 0 when the image
# is present and 1 otherwise; callers consume via
# `if zrbfk_image_present_predicate ...` or `... || ...`. The forensic
# files persist in BURD_TEMP_DIR for the command's lifetime, available for
# post-mortem inspection.
zrbfk_image_present_predicate() {
  zrbfk_sentinel
  local -r z_ref="${1:-}"
  test -n "${z_ref}" || return 1
  z_rbfk_inspect_counter=$(( z_rbfk_inspect_counter + 1 ))
  docker image inspect "${z_ref}" \
    >/dev/null \
    2>"${ZRBFK_INSPECT_STDERR_PREFIX}${z_rbfk_inspect_counter}" \
    || return 1
}

######################################################################
# External Functions (rbfk_*)

######################################################################
# Kludge Build - Local image build for development
#
# Builds a vessel image locally using docker build, tags it with a
# kludge hallmark (k-prefixed timestamp) under the local kludge
# registry root (RBGC_KLUDGE_REGISTRY_ROOT) — the ref shape compose
# and rbob_charge expect for kludge hallmarks, carrying no depot
# identity. Also creates a fake vouch tag (same image, aliased) so
# the vouch gate passes.
#
# No Cloud Build, no GAR push, no credentials consumed.
# Host platform only (no multi-arch).

rbfk_kludge() {
  zrbfk_sentinel

  buc_doc_brief "${RBCG_ARK_KLUDGE_BASE_LETTRINE} a ${RBCG_VESSEL_BASE} image locally for development (no Cloud Build, no GAR push)"
  buc_doc_param "${RBCG_VESSEL_BASE}" "${RBCG_VESSEL_BASE_LETTRINE} sigil or path to ${RBCG_VESSEL_BASE} directory"
  buc_doc_shown || return 0

  rbfk_kludge_build

  local z_hallmark=""
  z_hallmark=$(<"${BURD_OUTPUT_DIR}/${RBF_FACT_HALLMARK}") \
    || buc_die_now "Failed to read ${RBCG_HALLMARK_BASE} from ${RBCG_ARK_KLUDGE_BASE} output"
  test -n "${z_hallmark}" || buc_die_now "Empty ${RBCG_HALLMARK_BASE} from ${RBCG_ARK_KLUDGE_BASE} output"

  # Beckon the consumers of the local hallmark this kludge just wrote
  rbfb_kludge_hallmark "${z_hallmark}"
}

# Build the vessel BUZ_FOLIO names into a local image, tag it with a fresh
# kludge hallmark, and write the hallmark facts to BURD_OUTPUT_DIR.
#
# The build alone, raising no beckon: the kludge door raises its own, and the
# crucible kludge doors, which mitre the hallmark themselves, raise none.
rbfk_kludge_build() {
  zrbfk_sentinel

  buc_doc_brief "Build the ${RBCG_VESSEL_BASE} BUZ_FOLIO names into a local image and write its ${RBCG_HALLMARK_BASE} facts"
  buc_doc_shown || return 0

  # Dirty-tree guard — kludge images must correspond to a committed state
  bug_require_clean_tree_creed "${RBCC_creed_clean_build}"

  # Resolve vessel argument (sigil or path)
  rbfcv_resolve_vessel "${BUZ_FOLIO:-}"
  local z_vessel_dir
  z_vessel_dir=$(<"${ZRBFC0_VESSEL_RESOLVED_DIR_FILE}") || buc_die_now "Failed to read: ${ZRBFC0_VESSEL_RESOLVED_DIR_FILE}"
  test -n "${z_vessel_dir}" || buc_die_now "Empty resolved ${RBCG_VESSEL_BASE} path"

  # Load vessel configuration
  rbfcv_load_vessel "${z_vessel_dir}"

  # Validate conjure mode (annex and graft don't have local Dockerfiles)
  test "${RBRV_VESSEL_MODE}" = "rbnve_conjure" \
    || buc_die_now "${RBCG_ARK_KLUDGE_BASE_LETTRINE} only supports ${RBCG_ARK_CONJURE_BASE} ${RBCG_VESSEL_PLURAL} (got: ${RBRV_VESSEL_MODE})"
  test -n "${RBRV_CONJURE_DOCKERFILE:-}" \
    || buc_die_now "${RBCG_VESSEL_BASE_LETTRINE} '${RBRV_SIGIL}' has no RBRV_CONJURE_DOCKERFILE"
  test -n "${RBRV_CONJURE_BLDCONTEXT:-}" \
    || buc_die_now "${RBCG_VESSEL_BASE_LETTRINE} '${RBRV_SIGIL}' has no RBRV_CONJURE_BLDCONTEXT"
  test -f "${RBRV_CONJURE_DOCKERFILE}" \
    || buc_die_now "Dockerfile not found: ${RBRV_CONJURE_DOCKERFILE}"
  test -d "${RBRV_CONJURE_BLDCONTEXT}" \
    || buc_die_now "Build context not found: ${RBRV_CONJURE_BLDCONTEXT}"

  # Resolve base images. A local build never reads the depot's registry: each
  # slot's base is the origin its vessel declares, whatever the anchor holds, and
  # a filled anchor is announced as the cloud build's and chooses nothing. An
  # origin naming a vessel directory is that vessel's image, which has no local
  # build, so the vessel is refused once every slot is read and before any pull.
  # The presence guard's local-cache assertion is the tag-drift defense: docker
  # build (buildx default: no re-pull) runs against the cached image.
  local z_build_args=()
  local z_slots=()
  local z_origins=()
  local z_vessel_bases=()
  local z_slot=""
  local z_origin_var=""
  local z_anchor_var=""
  local z_origin=""
  local z_anchor=""
  local z_index=""
  local z_base=""
  local -r z_name_lead="ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_"
  for z_slot in 1 2 3; do
    z_origin_var="RBRV_IMAGE_${z_slot}_ORIGIN"
    z_anchor_var="RBRV_IMAGE_${z_slot}_ANCHOR"
    [[ "${z_origin_var}" =~ ^[${z_name_lead}][${z_name_lead}0123456789]*$ ]] \
      || buc_die_now "Invalid variable name: ${z_origin_var}"
    [[ "${z_anchor_var}" =~ ^[${z_name_lead}][${z_name_lead}0123456789]*$ ]] \
      || buc_die_now "Invalid variable name: ${z_anchor_var}"
    z_origin="${!z_origin_var:-}"
    z_anchor="${!z_anchor_var:-}"

    if test -z "${z_origin}" && test -n "${z_anchor}"; then
      buc_die_now "Malformed regime: ${z_anchor_var}=${z_anchor} set but ${z_origin_var} is empty"
    fi
    test -n "${z_origin}" || continue

    if test -d "${RBRR_VESSEL_DIR}/${z_origin}"; then
      z_vessel_bases+=("${z_origin_var}=${z_origin}")
      continue
    fi

    if test -n "${z_anchor}"; then
      buc_warn "Image slot ${z_slot}: ${z_anchor_var} is filled, and is read by ${RBCG_ARK_CONJURE_NOMINALIZATION} alone; this ${RBCG_ARK_KLUDGE_BASE} builds from the public origin ${z_origin}"
    fi
    z_slots+=("${z_slot}")
    z_origins+=("${z_origin}")
  done

  if (( ${#z_vessel_bases[@]} )); then
    buc_warn "${RBRV_SIGIL} has no local build: its base is another ${RBCG_VESSEL_POSSESSIVE} image"
    for z_base in "${z_vessel_bases[@]}"; do
      buc_bare "  ${z_base} names a ${RBCG_VESSEL_BASE} directory under ${RBRR_VESSEL_DIR}"
    done
    buc_bare "  A ${RBCG_VESSEL_BASE} built from another ${RBCG_VESSEL_POSSESSIVE} image is ${RBCG_ARK_ORDAIN_PAST} in the cloud alone:"
    buc_tabtarget "${RBCG_ARK_ORDAIN_PEDIMENT}" "${z_vessel_dir}"
    buc_die_now "No local build for ${RBRV_SIGIL}, whose base is another ${RBCG_VESSEL_POSSESSIVE} image"
  fi

  for z_index in "${!z_slots[@]}"; do
    z_slot="${z_slots[${z_index}]}"
    z_origin="${z_origins[${z_index}]}"
    buc_info "Image slot ${z_slot} (origin): ${z_origin}"
    if ! zrbfk_image_present_predicate "${z_origin}"; then
      buc_info "Origin image not cached — pulling from upstream: ${z_origin}"
      docker pull "${z_origin}" \
        || buc_die_now "docker pull failed for origin slot ${z_slot}: ${z_origin}"
      zrbfk_image_present_predicate "${z_origin}" \
        || buc_die_now "Origin image still absent from local cache after pull: ${z_origin}"
    fi
    z_build_args+=("--build-arg" "RBF_IMAGE_${z_slot}=${z_origin}")
  done
  (( ${#z_build_args[@]} )) || buc_die_now "No RBRV_IMAGE_n_ORIGIN found in vessel config"

  buc_step "Validating Dockerfile hygiene"
  rbfh_dockerfile_check "${RBRV_CONJURE_DOCKERFILE}"

  # Timestamp for chronological sorting, short HEAD sha for commit provenance.
  # The sha is read here rather than taken from BURD_GIT_CONTEXT, the dispatch's
  # describe string: describe names the nearest reachable tag, so its text carries
  # whatever characters a ref name happens to hold, while this hallmark goes on to
  # stand as a path segment in an image reference where only lowercase is legal.
  # The dirty-tree gate above makes the sha name the built tree exactly.
  git rev-parse --short HEAD > "${ZRBFK_HEAD_SHA_FILE}" \
    || buc_die_now "Failed to read short HEAD sha for ${RBCG_ARK_KLUDGE_BASE} ${RBCG_HALLMARK_BASE}"
  local z_short_sha
  z_short_sha=$(<"${ZRBFK_HEAD_SHA_FILE}") || buc_die_now "Failed to read: ${ZRBFK_HEAD_SHA_FILE}"
  test -n "${z_short_sha}" || buc_die_now "Empty short HEAD sha from ${ZRBFK_HEAD_SHA_FILE}"

  local -r z_hallmark="${RBGC_HALLMARK_PREFIX_KLUDGE}${BURD_NOW_STAMP:2:6}${BURD_NOW_STAMP:9:6}-${z_short_sha}"

  # Construct image refs matching compose/vouch-gate format (hallmark-as-tag),
  # rooted in the local kludge namespace — kludge output never carries the
  # RBRD-derived GAR coordinates, so a depot-free clone can kludge.
  local -r z_image_ref="${RBGC_KLUDGE_REGISTRY_ROOT}/${RBGL_HALLMARKS_ROOT}/${z_hallmark}/${RBGC_ARK_BASENAME_IMAGE}:${z_hallmark}"
  local -r z_vouch_ref="${RBGC_KLUDGE_REGISTRY_ROOT}/${RBGL_HALLMARKS_ROOT}/${z_hallmark}/${RBGC_ARK_BASENAME_VOUCH}:${z_hallmark}"

  buc_step "${RBCG_ARK_KLUDGE_BASE_LETTRINE} build: ${RBRV_SIGIL}"
  buc_info "${RBCG_HALLMARK_BASE_LETTRINE}: ${z_hallmark}"
  buc_info "Image tag: ${z_image_ref}"

  # Build locally (host platform only — no multi-arch for dev builds).
  # Buildx defaults to not re-pulling base images; the presence guard above has
  # already verified every slot is in the local cache, so the build never networks.
  buc_step "Building image locally"
  # docker is Windows-native under Cygwin; hand it Windows-form paths (no-op when
  # a path is already relative or native, and off Cygwin).
  local z_norm_dockerfile=""
  z_norm_dockerfile=$(buc_native_path_capture "${RBRV_CONJURE_DOCKERFILE}") \
    || buc_die_now "Cannot normalize ${RBCG_ARK_CONJURE_BASE} Dockerfile path for docker: ${RBRV_CONJURE_DOCKERFILE}"
  local z_norm_context=""
  z_norm_context=$(buc_native_path_capture "${RBRV_CONJURE_BLDCONTEXT}") \
    || buc_die_now "Cannot normalize ${RBCG_ARK_CONJURE_BASE} build-context path for docker: ${RBRV_CONJURE_BLDCONTEXT}"
  # The base image arrives as a build argument, so buildx's check that a FROM
  # names an image by default cannot see it; the check is skipped by name.
  docker build \
    --build-arg "BUILDKIT_DOCKERFILE_CHECK=skip=InvalidDefaultArgInFrom" \
    "${z_build_args[@]}" \
    -f "${z_norm_dockerfile}" \
    -t "${z_image_ref}" \
    "${z_norm_context}" \
    || buc_die_now "Local build failed for ${RBRV_SIGIL}"

  # Create fake vouch tag (same image, aliased — satisfies rbob_charge vouch gate)
  buc_step "Creating ${RBCG_ARK_VOUCH_BASE} tag"
  docker tag "${z_image_ref}" "${z_vouch_ref}" \
    || buc_die_now "Failed to create ${RBCG_ARK_VOUCH_BASE} tag"

  # Persist facts — mirror conjure/annex/graft so downstream consumers (theurge)
  # can build full refs uniformly regardless of mode.
  buf_write_fact_single "${RBF_FACT_HALLMARK}" "${z_hallmark}"
  buf_write_fact_single "${RBF_FACT_GAR_ROOT}" "${RBGC_KLUDGE_REGISTRY_ROOT}"
  buf_write_fact_single "${RBF_FACT_ARK_STEM}" "${RBGL_HALLMARKS_ROOT}/${z_hallmark}"

  buc_success "${RBCG_ARK_KLUDGE_BASE_LETTRINE} build complete: ${RBRV_SIGIL}"
  buc_bare ""
  buc_bare "  ${RBCG_HALLMARK_BASE_LETTRINE}: ${z_hallmark}"
  buc_bare "  Image:        ${z_image_ref}"
  buc_bare "  ${RBCG_ARK_VOUCH_BASE_LETTRINE}:        ${z_vouch_ref}"
}

# eof
