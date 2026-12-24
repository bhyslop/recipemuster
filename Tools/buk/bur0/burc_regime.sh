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
# BURC Regime - Bash Utility Regime Configuration Module

set -euo pipefail

# The surface forms of the governed words this module speaks, so an enrollment
# description below expands a constant instead of spelling the word. Sourced
# at file top, above the inclusion guard. The sourced file carries its own
# inclusion guard, so a sibling sourcing it costs nothing.
source "${BASH_SOURCE[0]%/*}/../bub0/bubg_breviary.sh" || exit 1

# Multiple inclusion detection
test -z "${ZBURC_SOURCED:-}" || buc_die_now "Module burc multiply sourced - check sourcing hierarchy"
ZBURC_SOURCED=1

######################################################################
# Internal Functions (zburc_*)

zburc_kindle() {
  test -z "${ZBURC_KINDLED:-}" || buc_die_now "Module burc already kindled"

  # No defaults set — buv uses ${!varname:-} for safe indirect expansion under set -u.
  # Unset variables are detected distinctly from empty by zbuv_check_capture.
  # Exception: BURC_BUK_DIR is derived from BURC_TOOLS_DIR at kindle time (before vet).
  readonly BURC_BUK_DIR="${BURC_TOOLS_DIR:-}/buk"

  # Enroll all BURC variables — single source of truth for validation and rendering

  buv_regime_enroll BURC

  buv_group_enroll "${BUBG_STATION_BASE_LETTRINE} Reference"
  buv_string_enroll  BURC_STATION_FILE          1  512  "Path to developer's BURS ${BUBG_STATION_BASE} file"

  buv_group_enroll "${BUBG_TABTARGET_BASE_LETTRINE} Infrastructure"
  buv_string_enroll  BURC_TABTARGET_DIR         1  128  "Project dir containing entry scripts"
  buv_string_enroll  BURC_TABTARGET_DELIMITER   1    1  "Token separator in ${BUBG_TABTARGET_BASE} filenames"

  buv_group_enroll "Project Structure"
  buv_string_enroll  BURC_TOOLS_DIR             1  128  "Project dir containing tool scripts"
  buv_string_enroll  BURC_PROJECT_ROOT          1  512  "Repo root, expressed relative to burc.env"
  buv_string_enroll  BURC_ENDONYM               6   64  "This repository's own ${BUBG_ENDONYM_BASE}: the head buon_, then a lowercase tail"
  buv_string_enroll  BURC_MANAGED_KITS          0  512  "The kits this repository receives by parcel, comma-separated; empty where it receives none"

  buv_group_enroll "Build Output"
  buv_string_enroll  BURC_TEMP_ROOT_DIR         1  512  "Parent dir for per-dispatch scratch subdirs (temp-<stamp>)"
  buv_string_enroll  BURC_OUTPUT_ROOT_DIR       1  512  "Parent dir containing 'current/', cleared and recreated each dispatch"
  buv_string_enroll  BURC_LOOSEBOX_ROOT_DIR     1  512  "Parent dir holding one checkout-keyed ${BUBG_LOOSEBOX_BASE} per checkout, for derived rebuildable build products"

  buv_group_enroll "${BUBG_STATION_LOG_BASE_LETTRINE}"
  buv_xname_enroll   BURC_LOG_LAST              1   64  "Filename stem for the last member of the ${BUBG_STATION_LOG_BASE}"
  buv_xname_enroll   BURC_LOG_EXT               1   16  "File extension of the ${BUBG_STATION_LOG_POSSESSIVE} members (without dot)"
  buv_string_enroll  BURC_BUK_DIR               1  256  "Derived: BUK directory"

  # Guard against unexpected BURC_ variables not in enrollment
  buv_scope_sentinel BURC BURC_

  # Lock all enrolled BURC_ variables against mutation. Nothing exports them:
  # a process that needs the config regime reads it from its file, which the
  # dispatch file names (BURD_REGIME_FILE).
  buv_lock BURC

  readonly ZBURC_KINDLED=1
}

zburc_sentinel() {
  test "${ZBURC_KINDLED:-}" = "1" || buc_die_now "Module burc not kindled - call zburc_kindle first"
}

# Enforce all BURC enrollment validations
zburc_enforce() {
  zburc_sentinel

  buv_vet BURC

  [[ "${BURC_ENDONYM}" =~ ^buon_[a-z][a-z0-9]*$ ]] \
    || buc_reject "${BUBG_REGIME_DENTIL}" "Invalid BURC_ENDONYM format: ${BURC_ENDONYM} (expected the head buon_, then a lowercase tail: a leading letter, then letters and digits)"
}

# eof
