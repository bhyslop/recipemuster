#!/bin/bash
#
# Copyright 2026 Scale Invariant, Inc.
# All rights reserved.
# SPDX-License-Identifier: LicenseRef-Proprietary
#
# Author: Brad Hyslop <bhyslop@scaleinvariant.org>
#
# RBVE CLI - the hierophant's thin bash front. Builds the veiled rbv crate
# and runs its subcommands. All ceremony logic is Rust (RBSHC "as the theurge
# conducts the tests"); this file only builds and launches the binary.
#
# VEILED, withheld from delivery. Dispatched by the hierophant's own veiled
# workbench (rbvw_workbench.sh) via its own zipper (rbvz_zipper.sh) — never the
# shipped rbw workbench, so no shipped manifest references the veiled crate.
#
# The three ceremony commands each conduct in the world their tabtarget's
# imprint names (BUZ_FOLIO, the imprint channel). The folio is handed to the
# binary as it stands, empty included, with any trailing argument behind it:
# the binary alone judges the world and refuses a missing, unknown or extra
# one, so no world is defaulted here. Essai alone takes one trailing argument,
# the absolute path of the prepared text the candidate commits, then the public
# name its kit carries.
#
# Beside them the practice seat, a chore beside the ceremony that the practice
# imprint alone carries, is handed the practice home behind the folio, and the maintainer
# station's file and tool store, which the binary does not inherit.
#
# The parcel door alone drives another crate's binary, the parcel engine's: it
# hands that engine this tree's own ground and the caller's two paths, and every
# refusal of the call is the engine's.

set -euo pipefail

source "${BURD_BUK_DIR}/buc0/buc_command.sh"
source "${BURD_BUK_DIR}/buy0/buym_yelp.sh"

######################################################################
# Build helper

# The hierophant's two collars (rbmm_moorings/bkd_weaned/). Every cargo
# invocation is the kennel's, through the door each collar is handed to: the
# app converged by the heel, the suite launched by the mush. No codegen: essai
# reaches its workers by tabtarget, needing no generated colophon constants.
readonly ZRBVE_APP_COLLAR="rbvn_app"
readonly ZRBVE_SUITE_COLLAR="rbvn_suite"

# The parcel engine's app collar, weaned beside them, and the verb that engine
# forms a parcel under.
readonly ZRBVE_PARCEL_COLLAR="bpen_app"
readonly ZRBVE_PARCEL_VERB="truss"

# The kennel stands and is current, or refuse naming the whistle. THE KENNEL
# BINARY IS DRIVEN, never a nested kennel tabtarget, so this dispatch stays the
# one dispatch; REPORT AND REFUSE, NEVER CONVERGE, the whistle being the one door
# that rebuilds the kennel. The door law stands first, since a kennel refusing a
# dirty tree states no seat and would read as outrun.
z_rbve_kennel=""
zrbve_kennel_or_die() {
  local -r z_repo="${PWD}"
  local -r z_crate="${z_repo}/${BURD_TOOLS_DIR}/bkk/bk0"
  local -r z_election="${z_crate}/bkce_roots.txt"
  local -r z_whistle=("${BURD_TABTARGET_DIR}/bkw-w."*)
  z_rbve_kennel="${z_crate}/target/release/bkx"

  bkcp_door_law_or_die "${z_repo}"

  test -x "${z_rbve_kennel}" || buc_die_now \
    "No kennel stands at ${z_rbve_kennel}, and every cargo invocation of this crate passes through it. The converge, run deliberately: ${z_whistle[0]}"

  local z_seat=""
  z_seat=$(bkcp_position_capture "${z_repo}" "${z_election}") \
    || buc_die_now "Could not read the seat's position over ${z_election}"

  local z_standing=""
  z_standing=$(bkcp_standing_seat_capture "${z_rbve_kennel}") \
    || buc_die_now "Could not ask the kennel at ${z_rbve_kennel} where it was struck"

  test "${z_standing}" = "${z_seat}" || buc_die_now \
    "The seat has outrun the kennel: the binary at ${z_rbve_kennel} stands at ${z_standing:-no position it could state}, the seat at ${z_seat}. The converge, run deliberately: ${z_whistle[0]}"

  bkcb_ensure
}

# Converge the app collar through the kennel's heel, and resolve the binary at
# the residence the collar declares.
z_rbve_binary=""
zrbve_heel() {
  local -r z_dir="${BASH_SOURCE[0]%/*}"
  zrbve_kennel_or_die
  buc_step "Building hierophant"
  "${z_rbve_kennel}" heel "${ZRBVE_APP_COLLAR}" || buc_die_now "The kennel's heel of ${ZRBVE_APP_COLLAR} failed"
  z_rbve_binary="${z_dir}/target/debug/rbv"
  test -x "${z_rbve_binary}" || buc_die_now "Hierophant binary not found: ${z_rbve_binary}"
}

######################################################################
# Commands

rbve_build() {
  buc_doc_brief "Build the hierophant crate"
  buc_doc_shown || return 0

  zrbve_heel
  buc_success "Hierophant built"
}

rbve_essai() {
  buc_doc_brief "Essai — the reversible repair cohobation (gate, cut, prove; zero remote acts); takes the absolute path of the prepared text, the candidate's commit message, then its public name, three numbers joined by dots"
  buc_doc_shown || return 0

  zrbve_heel
  buc_step "Conducting essai"
  "${z_rbve_binary}" essai "${BUZ_FOLIO:-}" "$@"
}

rbve_docimasy() {
  buc_doc_brief "Docimasy — the reveal's reversible proving act (narthex gate, freshness, preview, credential preflight, gauntlet; grants the cachet)"
  buc_doc_shown || return 0

  zrbve_heel
  buc_step "Conducting docimasy"
  "${z_rbve_binary}" docimasy "${BUZ_FOLIO:-}" "$@"
}

rbve_ostend() {
  buc_doc_brief "Ostend — the reveal's irreversible showing (re-asserted ground, file-list eyes, kerygma, promotion, the public name's tag)"
  buc_doc_shown || return 0

  zrbve_heel
  buc_step "Conducting ostend"
  "${z_rbve_binary}" ostend "${BUZ_FOLIO:-}" "$@"
}

# Stands up a practice seat beneath an absolute practice home: a clone of the tree it runs in, the settings file and the empty secrets directory that clone needs, and its kennel built; it contacts no remote and refuses a home where a seat already stands.
rbve_encamp() {
  buc_doc_brief "Stands up a practice seat beneath an absolute practice home: a clone of the tree it runs in, the settings file and the empty secrets directory that clone needs, and its kennel built; it contacts no remote and refuses a home where a seat already stands."
  buc_doc_shown || return 0

  zrbve_heel
  buc_step "Standing up a practice seat"
  # Handed through env: the dispatch holds both names readonly, so a prefix
  # assignment in this shell refuses; env sets them for the binary alone.
  env BURD_STATION_FILE="${BURD_STATION_FILE}" BURD_TACKROOM="${BURD_TACKROOM}" \
    "${z_rbve_binary}" encamp "${BUZ_FOLIO:-}" "$@"
}

# Reads where each link the kit prints comes to rest, in a headless browser with a positive and a negative control on every page; the world is the imprint, the ref the one argument.
rbve_epopteia() {
  buc_doc_brief "Reads where each link the kit prints comes to rest, in a headless browser with a positive and a negative control on every page; the world is the imprint, the ref the one argument."
  buc_doc_shown || return 0

  zrbve_heel
  buc_step "Reading where the kit's links land"
  # Handed through env: the dispatch holds these names readonly, so a prefix
  # assignment in this shell refuses; env sets them for the binary alone.
  env BURD_TEMP_DIR="${BURD_TEMP_DIR}" BURD_OUTPUT_DIR="${BURD_OUTPUT_DIR}" \
    "${z_rbve_binary}" epopteia "${BUZ_FOLIO:-}" "$@"
}

# Forms a parcel for one target from this tree's committed kits, into an empty directory, and publishes it nowhere.
rbve_parcel() {
  buc_doc_brief "Forms a parcel for one target from this tree's committed kits, into an empty directory, and publishes it nowhere."
  buc_doc_shown || return 0

  zrbve_kennel_or_die
  buc_step "Building the parcel engine"
  "${z_rbve_kennel}" heel "${ZRBVE_PARCEL_COLLAR}" || buc_die_now "The kennel's heel of ${ZRBVE_PARCEL_COLLAR} failed"
  local -r z_engine="${BURD_TOOLS_DIR}/brk/bpe0/target/release/bpx"
  test -x "${z_engine}" || buc_die_now "Parcel engine binary not found: ${z_engine}"

  local z_args=("${ZRBVE_PARCEL_VERB}" --forge "${BURD_REGIME_FILE}")

  # The engine takes an empty path as the current directory, so an argument is
  # named only where it has a value, and the engine refuses the one missing.
  if test -n "${BUZ_FOLIO:-}"; then z_args+=(--burc "${BUZ_FOLIO}"); fi
  if test -n "${1:-}"; then z_args+=(--into "${1}"); fi
  test "$#" -eq 0 || shift

  # The kits this tree may carry, read off the tools directory: a kit's name is
  # its prefix and the letter k.
  local z_dir=""
  local z_kit=""
  for z_dir in "${BURD_TOOLS_DIR}"/*k; do
    test -d "${z_dir}" || continue
    z_kit="${z_dir##*/}"
    z_args+=(--kit "${z_kit}=${z_kit%k}")
  done
  z_args+=(--slash "c-" --hooks "h-" "$@")

  buc_step "Forming a parcel"
  buc_log_args "${z_args[@]}"
  "${z_engine}" "${z_args[@]}"
}

rbve_test() {
  buc_doc_brief "Run the hierophant crate tests — the cut's self-proofs (totality, planted-leak sweep)"
  buc_doc_shown || return 0

  zrbve_kennel_or_die
  buc_step "Testing hierophant"
  "${z_rbve_kennel}" mush "${ZRBVE_SUITE_COLLAR}" || buc_die_now "The kennel's mush of ${ZRBVE_SUITE_COLLAR} failed"
  buc_success "Hierophant tests green"
}

######################################################################
# Furnish and Main

zrbve_furnish() {
  buc_doc_env_row "BURD_BUK_DIR          " "BUK module directory (dispatch-provided)"
  buc_doc_env_row "BURD_TEMP_DIR         " "Temp directory (dispatch-provided)"
  buc_doc_env_row "BURD_TOOLS_DIR        " "Project tools root directory (dispatch-provided; the kennel's home)"
  buc_doc_env_row "BURD_REGIME_FILE      " "This tree's burc.env (dispatch-provided; the parcel door names it as the forge's)"
  buc_doc_env_row "BURD_TACKROOM         " "The station's shared toolchain and registry store (dispatch-provided)"
  buc_doc_env_row "BURD_STATION_FILE     " "The BURS file the dispatch sourced (dispatch-provided; the practice seat copies from it)"
  buc_doc_env_row "BURD_OUTPUT_DIR       " "Output directory (dispatch-provided; the landing reading writes its report there)"
  buc_doc_env_done || return 0

  source "${BURD_TOOLS_DIR}/bkk/bk0/bkcp_position.sh"
  source "${BURD_TOOLS_DIR}/bkk/bk0/bkcb_tackroom.sh"
  zbkcb_kindle
}

buc_execute rbve_ "Hierophant ceremony conductor" zrbve_furnish "$@"

# eof
