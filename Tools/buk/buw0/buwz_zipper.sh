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
# BUW Zipper - Colophon registry for BUK workbench dispatch

set -euo pipefail

# Multiple inclusion guard
test -z "${ZBUWZ_SOURCED:-}" || buc_die_now "Module buwz multiply sourced - check sourcing hierarchy"
ZBUWZ_SOURCED=1

# The colophons of BUK, each declared once and cited by every enrollment
# below. That file carries its own inclusion guard.
source "${BASH_SOURCE[0]%/*}/../bub0/bubg_breviary.sh" || buc_die_now "Failed to source bubg_breviary.sh"

######################################################################
# Colophon registry initialization

zbuwz_kindle() {
  test -z "${ZBUWZ_KINDLED:-}" || buc_die_now "buwz already kindled"

  # Verify buz zipper is kindled (CLI furnish must kindle buz first)
  zbuz_sentinel

  # Open the BUK tome: the division of the shared roll this zipper owns. Must
  # precede the first enroll so the run begins at the roll's current head.
  buz_tome_seat "buwz"

  # TabTarget subsystem (buut_cli.sh)
  local z_mod="../buu0/buut_cli.sh"
  buz_enroll "${BUBG_BATCH_LOGGING_PEDIMENT}"       "${z_mod}" "buut_tabtarget_batch_logging"       "buz_param1" "Writes one ${BUBG_TABTARGET_BASE} for each name given, each launching the workbench whose path beneath the tools directory comes first, and each keeping a ${BUBG_STATION_LOG_BASE} of every run. A path where no workbench stands is refused."
  buz_enroll "${BUBG_BATCH_NOLOG_PEDIMENT}"         "${z_mod}" "buut_tabtarget_batch_nolog"         "buz_param1" "Writes one ${BUBG_TABTARGET_BASE} for each name given, each launching the workbench whose path beneath the tools directory comes first, and each keeping no ${BUBG_STATION_LOG_BASE} of its runs. A path where no workbench stands is refused."
  buz_enroll "${BUBG_BATCH_AMANUENSIS_PEDIMENT}"    "${z_mod}" "buut_tabtarget_batch_amanuensis"    "buz_param1" "Writes one ${BUBG_TABTARGET_BASE} for each name given, each launching the workbench whose path beneath the tools directory comes first, and each for a command that writes its own ${BUBG_STATION_LOG_BASE}. A path where no workbench stands is refused."
  buz_enroll "${BUBG_INTERACTIVE_LOGGING_PEDIMENT}" "${z_mod}" "buut_tabtarget_interactive_logging" "buz_param1" "Writes one ${BUBG_TABTARGET_BASE} for each name given, each launching the workbench whose path beneath the tools directory comes first, and each showing its command's output at the terminal as it comes while keeping a ${BUBG_STATION_LOG_BASE} of every run. A path where no workbench stands is refused."
  buz_enroll "${BUBG_INTERACTIVE_NOLOG_PEDIMENT}"   "${z_mod}" "buut_tabtarget_interactive_nolog"   "buz_param1" "Writes one ${BUBG_TABTARGET_BASE} for each name given, each launching the workbench whose path beneath the tools directory comes first, and each leaving the terminal to its command and keeping no ${BUBG_STATION_LOG_BASE} of its runs. A path where no workbench stands is refused."

  # The roll call (buur_cli.sh): every installed kit's enrollments against the
  # doors standing in this repository's tabtarget directory
  buz_enroll "${BUBG_ROLL_CALL_PEDIMENT}" "../buu0/buur_cli.sh" "buur_roll_call" "buz_none" "Names every ${BUBG_TABTARGET_BASE} here that asks an installed kit's workbench for a command that kit does not offer, and fails where one stands. Beside them it lists each command an installed kit offers that no ${BUBG_TABTARGET_BASE} here reaches yet, for you to add if you want it."

  # Config Regime subsystem (burc_cli.sh)
  z_mod="../bur0/burc_cli.sh"
  buz_enroll "${BUBG_CONFIG_VALIDATE_PEDIMENT}" "${z_mod}" "burc_validate" "buz_none" "Checks this repository's BURC settings one by one, printing each variable beside its verdict, and fails where any value is refused."
  buz_enroll "${BUBG_CONFIG_RENDER_PEDIMENT}"   "${z_mod}" "burc_render"   "buz_none" "Shows this repository's BURC settings as they stand, each variable with its value and what it is for, and judges none of them."

  # Station Regime subsystem (burs_cli.sh)
  z_mod="../bur0/burs_cli.sh"
  buz_enroll "${BUBG_STATION_VALIDATE_PEDIMENT}" "${z_mod}" "burs_validate" "buz_none" "Checks this machine's BURS settings one by one, printing each variable beside its verdict, and fails where any value is refused."
  buz_enroll "${BUBG_STATION_RENDER_PEDIMENT}"   "${z_mod}" "burs_render"   "buz_none" "Shows this machine's BURS settings as they stand, each variable with its value and what it is for, and judges none of them."

  # Environment Regime subsystem (bure_cli.sh)
  z_mod="../bur0/bure_cli.sh"
  buz_enroll "${BUBG_ENVIRONMENT_VALIDATE_PEDIMENT}" "${z_mod}" "bure_validate" "buz_none" "Checks the environment's BURE settings one by one, printing each variable beside its verdict, and fails where any value is refused."
  buz_enroll "${BUBG_ENVIRONMENT_RENDER_PEDIMENT}"   "${z_mod}" "bure_render"   "buz_none" "Shows the environment's BURE settings as they stand, each variable with its value and what it is for, and judges none of them."

  # Parcel emplacement (bupe_cli.sh)
  z_mod="../bup0/bupe_cli.sh"
  buz_enroll "${BUBG_EMPLACE_PEDIMENT}" "${z_mod}" "bupe_emplace" "buz_param1" "Installs an extracted parcel into the repository you run it from, through the program that parcel carries. Its one argument is the directory the parcel was extracted into. It commits nothing: the change it leaves standing is yours to review and commit."

  # Test fixtures (bux_cli.sh)
  z_mod="../bux0/bux_cli.sh"
  buz_enroll "${BUBG_DELAY_PEDIMENT}"         "${z_mod}" "bux_delay"         "buz_none" "Sleeps for twenty seconds and succeeds, so that a test can hold one run open while it drives another beside it."
  buz_enroll "${BUBG_CORNICE_CHAIN_PEDIMENT}" "${z_mod}" "bux_cornice_chain" "buz_none" "Refuses on purpose beneath a chain of failing calls, so that a test can prove the refusal's own exit code reaches the caller."

  readonly ZBUWZ_KINDLED=1
}

######################################################################
# Internal sentinel

zbuwz_sentinel() {
  test "${ZBUWZ_KINDLED:-}" = "1" || buc_die_now "Module buwz not kindled - call zbuwz_kindle first"
}

# eof
