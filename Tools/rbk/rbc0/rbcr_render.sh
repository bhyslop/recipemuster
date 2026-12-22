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
# rbcr_render.sh - Backward compatibility wrapper
#
# This module has moved to Tools/buk/bup0/bupr_regime.sh
# This wrapper provides old rbcr_* function names for existing consumers.

set -euo pipefail

test -z "${ZRBCR_SOURCED:-}" || buc_die_now "Module rbcr multiply sourced - check sourcing hierarchy"
ZRBCR_SOURCED=1

# Source the actual module from BUK
ZRBCR_WRAPPER_DIR="${BASH_SOURCE[0]%/*}"
source "${BURD_BUK_DIR}/bup0/bupr_regime.sh" || buc_die_now "Failed to source bupr_regime.sh"

# Backward-compatible function aliases
zrbcr_kindle() {
  test -z "${ZRBCR_KINDLED:-}" || buc_die_now "Module rbcr already kindled"

  zbupr_kindle "$@"

  readonly ZRBCR_KINDLED=1
}

zrbcr_sentinel() {
  test "${ZRBCR_KINDLED:-}" = "1" || buc_die_now "Module rbcr not kindled - call zrbcr_kindle first"

  zbupr_sentinel "$@"
}

rbcr_section_begin() {
  zrbcr_sentinel "$@"

  buc_doc_brief "Open a titled display section, shown whole only where its gate variable holds the gate value"
  buc_doc_shown || return 0

  bupr_section_begin "$@"
}

rbcr_section_end() {
  zrbcr_sentinel "$@"

  buc_doc_brief "Close the display section that stands open"
  buc_doc_shown || return 0

  bupr_section_end "$@"
}

rbcr_section_item() {
  zrbcr_sentinel "$@"

  buc_doc_brief "Show one variable of the open display section, held back where the section's gate is not met"
  buc_doc_shown || return 0

  bupr_section_item "$@"
}

rbcr_item() {
  zrbcr_sentinel "$@"

  buc_doc_brief "Show one variable, whatever display section stands open"
  buc_doc_shown || return 0

  bupr_item "$@"
}

# eof
