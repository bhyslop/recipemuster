#!/bin/bash
#
# Copyright 2025 Scale Invariant, Inc.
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
# BUUT - Tabtarget creation utilities
#
# Functions for creating tabtargets (tt/*.sh) as part of the BUK dispatch
# system, each naming its workbench by its path beneath the tools directory.

set -euo pipefail

# Multiple inclusion detection
test -z "${ZBUUT_SOURCED:-}" || buc_die_now "Module buut multiply sourced - check sourcing hierarchy"
ZBUUT_SOURCED=1

######################################################################
# Internal Functions (zbuut_*)

zbuut_kindle() {
  test -z "${ZBUUT_KINDLED:-}" || buc_die_now "Module buut already kindled"

  # Validate BURD environment
  zburd_sentinel

  # Validate BURC environment (needed for paths)
  test -n "${BURC_TABTARGET_DIR:-}" || buc_die_now "BURC_TABTARGET_DIR is unset"
  test -n "${BURC_TOOLS_DIR:-}" || buc_die_now "BURC_TOOLS_DIR is unset"

  readonly ZBUUT_KINDLED=1
}

zbuut_sentinel() {
  test "${ZBUUT_KINDLED:-}" = "1" || buc_die_now "Module buut not kindled - call zbuut_kindle first"
}

# Verbose output if BURE_VERBOSE is set
zbuut_show() {
  zbuut_sentinel
  test "${BURE_VERBOSE:-0}" != "1" || echo "BUUTSHOW: $*"
}

# Write a tabtarget file with the configuration words given
# Usage: zbuut_write_tabtarget <workbench_path> <tabtarget_file> <words>
zbuut_write_tabtarget() {
  zbuut_sentinel

  local -r z_workbench_path="${1:-}"
  local -r z_tabtarget_file="${2:-}"
  local -r z_words="${3:-}"

  test -n "${z_workbench_path}" || buc_die_now "zbuut_write_tabtarget: workbench_path required"
  test -n "${z_tabtarget_file}" || buc_die_now "zbuut_write_tabtarget: tabtarget_file required"

  zbuut_show "Writing tabtarget: ${z_tabtarget_file}"

  # Build the tabtarget content. The configuration line names the workbench by
  # its path beneath the tools directory, then the buuc_ words, as one argument
  # the trampoline receives after the tabtarget basename; z-coachman.sh joins
  # the tools directory onto the first word. The tabtarget exports nothing, and
  # its exec line carries no workbench token and is byte-identical in every
  # tabtarget.
  local z_configuration="${z_workbench_path}"
  test -z "${z_words}" || z_configuration="${z_configuration} ${z_words}"
  echo '#!/bin/bash' > "${z_tabtarget_file}" || buc_die_now
  echo "set -- '${z_configuration}' \"\$@\"" >> "${z_tabtarget_file}" || buc_die_now
  echo "exec \"\${BASH_SOURCE[0]%/*}/z-coachman.sh\" \"\${0##*/}\" \"\${@}\"" >> "${z_tabtarget_file}" || buc_die_now

  chmod +x "${z_tabtarget_file}" || buc_die_now "Failed to make tabtarget executable: ${z_tabtarget_file}"
}

# Create tabtargets with the configuration words given
# Usage: zbuut_create_tabtargets <words> <workbench_path> <tabtarget_name>...
zbuut_create_tabtargets() {
  zbuut_sentinel

  local -r z_words="${1:-}"
  test "$#" -eq 0 || shift
  local z_workbench_path="${1:-}"
  test "$#" -eq 0 || shift

  test -n "${z_workbench_path}" || buc_die_now "workbench_path required"
  test "$#" -gt 0 || buc_die_now "at least one tabtarget_name required"

  # The workbench path is relative to the tools directory, a leading climb out
  # of it admitted, and names a workbench that stands.
  case "${z_workbench_path}" in
    /*) buc_die_now "workbench path must be relative to ${BURC_TOOLS_DIR}: ${z_workbench_path}" ;;
    *_workbench.sh) ;;
    *) buc_die_now "workbench path must end in _workbench.sh: ${z_workbench_path}" ;;
  esac
  local z_tools_dir="${PWD}/${BURC_TOOLS_DIR}"
  case "${BURC_TOOLS_DIR}" in
    /*) z_tools_dir="${BURC_TOOLS_DIR}" ;;
  esac
  local -r z_workbench_file="${z_tools_dir}/${z_workbench_path}"
  test -f "${z_workbench_file}" || buc_die_now "workbench not found: ${z_workbench_file}"

  # Process each tabtarget name
  local z_tabtarget_name
  for z_tabtarget_name in "$@"; do
    local z_tabtarget_file="${PWD}/${BURC_TABTARGET_DIR}/${z_tabtarget_name}.sh"

    # Warn if overwriting
    # Non-fatal by grant: repo owner determines warning safe here
    test ! -f "${z_tabtarget_file}" || buc_warn "overwriting existing tabtarget: ${z_tabtarget_file}"

    zbuut_write_tabtarget "${z_workbench_path}" "${z_tabtarget_file}" "${z_words}"
    buc_success "Created tabtarget: ${z_tabtarget_file}"
  done
}

######################################################################
# External Functions (buut_*)

# EVERY ARGUMENT-TAKING DOOR BELOW IS ENROLLED buz_param1, so the dispatch takes the
# first argument off the line and hands it over in BUZ_FOLIO rather than in the
# positional parameters. Each such function binds its leading argument from
# BUZ_FOLIO and reads the rest positionally, which is why none of them shifts.
# An absent folio binds empty and dies at the usage check, the same refusal a
# bare invocation has always raised. The internal helpers keep the ordinary
# positional shape: the folio is decoded once, at the door.

# Writes one Tabtarget for each name given, each launching the workbench whose
# path beneath the tools directory comes first, and each keeping a Station Log
# of every run. A path where no workbench stands is refused.
buut_tabtarget_batch_logging() {
  local z_workbench_path="${BUZ_FOLIO:-}"

  buc_doc_brief "Writes one ${BUBG_TABTARGET_BASE} for each name given, each launching the workbench whose path beneath the tools directory comes first, and each keeping a ${BUBG_STATION_LOG_BASE} of every run. A path where no workbench stands is refused."
  buc_doc_param "workbench_path" "Path of the workbench beneath the tools directory (e.g., rbk/rbw_workbench.sh)"
  buc_doc_param "tabtarget_name" "One or more tabtarget names (e.g., rbw-ri.RegimeInfo)"
  buc_doc_shown || return 0

  zbuut_sentinel
  test -n "${z_workbench_path}" || buc_usage_die

  buc_step "Creating batch tabtarget(s) keeping a ${BUBG_STATION_LOG_BASE}"
  zbuut_create_tabtargets "" "${z_workbench_path}" "$@"
}

# Writes one Tabtarget for each name given, each launching the workbench whose
# path beneath the tools directory comes first, and each keeping no Station Log
# of its runs. A path where no workbench stands is refused.
buut_tabtarget_batch_nolog() {
  local z_workbench_path="${BUZ_FOLIO:-}"

  buc_doc_brief "Writes one ${BUBG_TABTARGET_BASE} for each name given, each launching the workbench whose path beneath the tools directory comes first, and each keeping no ${BUBG_STATION_LOG_BASE} of its runs. A path where no workbench stands is refused."
  buc_doc_param "workbench_path" "Path of the workbench beneath the tools directory (e.g., rbk/rbw_workbench.sh)"
  buc_doc_param "tabtarget_name" "One or more tabtarget names (e.g., rbw-ri.RegimeInfo)"
  buc_doc_shown || return 0

  zbuut_sentinel
  test -n "${z_workbench_path}" || buc_usage_die

  buc_step "Creating batch+nolog tabtarget(s)"
  zbuut_create_tabtargets "${BUBC_word_nolog}" "${z_workbench_path}" "$@"
}

# Writes one Tabtarget for each name given, each launching the workbench whose
# path beneath the tools directory comes first, and each for a command that
# writes its own Station Log. A path where no workbench stands is refused.
buut_tabtarget_batch_amanuensis() {
  local z_workbench_path="${BUZ_FOLIO:-}"

  buc_doc_brief "Writes one ${BUBG_TABTARGET_BASE} for each name given, each launching the workbench whose path beneath the tools directory comes first, and each for a command that writes its own ${BUBG_STATION_LOG_BASE}. A path where no workbench stands is refused."
  buc_doc_param "workbench_path" "Path of the workbench beneath the tools directory (e.g., buk/buw0/buw0_workbench.sh)"
  buc_doc_param "tabtarget_name" "One or more tabtarget names (e.g., buw-rcv.ValidateConfigRegime)"
  buc_doc_shown || return 0

  # For a door whose command writes its own station log: under this word the dispatch
  # composes the three log names and creates no file. The word follows the
  # workbench path on the configuration line, as every form's does, which is the shape
  # the structural qualification in buq_qualify.sh holds every tabtarget to.

  zbuut_sentinel
  test -n "${z_workbench_path}" || buc_usage_die

  buc_step "Creating batch tabtarget(s) whose command writes its own ${BUBG_STATION_LOG_BASE}"
  zbuut_create_tabtargets "${BUBC_word_ownlog}" "${z_workbench_path}" "$@"
}

# Writes one Tabtarget for each name given, each launching the workbench whose
# path beneath the tools directory comes first, and each showing its command's
# output at the terminal as it comes while keeping a Station Log of every run.
# A path where no workbench stands is refused.
buut_tabtarget_interactive_logging() {
  local z_workbench_path="${BUZ_FOLIO:-}"

  buc_doc_brief "Writes one ${BUBG_TABTARGET_BASE} for each name given, each launching the workbench whose path beneath the tools directory comes first, and each showing its command's output at the terminal as it comes while keeping a ${BUBG_STATION_LOG_BASE} of every run. A path where no workbench stands is refused."
  buc_doc_param "workbench_path" "Path of the workbench beneath the tools directory (e.g., ccck/cccw_workbench.sh)"
  buc_doc_param "tabtarget_name" "One or more tabtarget names (e.g., ccck-s.ConnectShell)"
  buc_doc_shown || return 0

  zbuut_sentinel
  test -n "${z_workbench_path}" || buc_usage_die

  buc_step "Creating interactive tabtarget(s) keeping a ${BUBG_STATION_LOG_BASE}"
  zbuut_create_tabtargets "${BUBC_word_interactive}" "${z_workbench_path}" "$@"
}

# Writes one Tabtarget for each name given, each launching the workbench whose
# path beneath the tools directory comes first, and each leaving the terminal
# to its command and keeping no Station Log of its runs. A path where no
# workbench stands is refused.
buut_tabtarget_interactive_nolog() {
  local z_workbench_path="${BUZ_FOLIO:-}"

  buc_doc_brief "Writes one ${BUBG_TABTARGET_BASE} for each name given, each launching the workbench whose path beneath the tools directory comes first, and each leaving the terminal to its command and keeping no ${BUBG_STATION_LOG_BASE} of its runs. A path where no workbench stands is refused."
  buc_doc_param "workbench_path" "Path of the workbench beneath the tools directory (e.g., rbk/rbw_workbench.sh)"
  buc_doc_param "tabtarget_name" "One or more tabtarget names (e.g., rbw-PI.PayorInstall)"
  buc_doc_shown || return 0

  zbuut_sentinel
  test -n "${z_workbench_path}" || buc_usage_die

  buc_step "Creating interactive+nolog tabtarget(s)"
  zbuut_create_tabtargets "${BUBC_word_interactive} ${BUBC_word_nolog}" "${z_workbench_path}" "$@"
}

# eof
