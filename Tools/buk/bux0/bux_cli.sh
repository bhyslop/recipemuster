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
# BUX CLI - General-purpose test fixtures for BUK dispatch

set -euo pipefail

source "${BURD_BUK_DIR}/buc0/buc_command.sh" || exit 1
source "${BURD_BUK_DIR}/buy0/buym_yelp.sh" || buc_die_now "Failed to source buym_yelp.sh"

######################################################################
# Command Functions

# Sleeps for twenty seconds and succeeds, so that a test can hold one run open
# while it drives another beside it.
bux_delay() {
  buc_doc_brief "Sleeps for twenty seconds and succeeds, so that a test can hold one run open while it drives another beside it."
  buc_doc_shown || return 0

  buc_step "Delay: sleeping 20 seconds"
  sleep 20 || buc_die_now "sleep failed"
  buc_step "Delay: complete"
}

# Refuses on purpose beneath a chain of failing calls, so that a test can prove
# the refusal's own exit code reaches the caller.
bux_cornice_chain() {
  buc_doc_brief "Refuses on purpose beneath a chain of failing calls, so that a test can prove the refusal's own exit code reaches the caller."
  buc_doc_shown || return 0

  buc_step "Band chain: raising self-test code ${BUBG_SELFTEST_DENTIL} inside an isolation subshell"
  ( buc_reject "${BUBG_SELFTEST_DENTIL}" "deliberate self-test rejection" ) \
    || buc_die_now "band chain: origin rejected inside isolation subshell"
  buc_die_now "band chain: rejection failed to propagate"
}

######################################################################
# Furnish and Main

zbux_furnish() {
  buc_doc_env_row "BURD_BUK_DIR          " "BUK module directory (dispatch-provided)"
  buc_doc_env_done || return 0
}

buc_execute bux_ "BUK Test Fixtures" zbux_furnish "$@"

# eof
