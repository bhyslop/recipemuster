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
# BURC CLI - Command line interface for BURC regime operations

set -euo pipefail

source "${BURD_BUK_DIR}/buc0/buc_command.sh" || exit 1
source "${BURD_BUK_DIR}/buy0/buym_yelp.sh" || buc_die_now "Failed to source buym_yelp.sh"

######################################################################
# Command Functions

# Checks this repository's BURC settings one by one, printing each variable
# beside its verdict, and fails where any value is refused.
burc_validate() {
  buc_doc_brief "Checks this repository's BURC settings one by one, printing each variable beside its verdict, and fails where any value is refused."
  buc_doc_shown || return 0

  buc_step "Validating the BURC project config regime: ${BURD_REGIME_FILE}"
  buv_report BURC "Project Config Regime"
  buc_step "BURC configuration valid"
}

# Shows this repository's BURC settings as they stand, each variable with its
# value and what it is for, and judges none of them.
burc_render() {
  buc_doc_brief "Shows this repository's BURC settings as they stand, each variable with its value and what it is for, and judges none of them."
  buc_doc_shown || return 0

  buv_render BURC "BURC - Bash Utility Project Config Regime" "${BURD_REGIME_FILE}"
}

######################################################################
# Furnish and Main

zburc_furnish() {
  buc_doc_env_row "BURD_BUK_DIR          " "BUK module directory (dispatch-provided)"
  buc_doc_env_done || return 0

  source "${BURD_BUK_DIR}/bup0/bupr_regime.sh" || buc_die_now "Failed to source bupr_regime.sh"
  zburd_enforce

  zburc_enforce

  zbupr_kindle
}

buc_execute burc_ "Bash Utility Project Config Regime" zburc_furnish "$@"

# eof
