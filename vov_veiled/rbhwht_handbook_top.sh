#!/bin/bash
#
# Copyright 2026 Scale Invariant, Inc.
# All rights reserved.
# SPDX-License-Identifier: LicenseRef-Proprietary
#
# Author: Brad Hyslop <bhyslop@scaleinvariant.org>
#
# Recipe Bottle Windows Handbook - rbhwht_handbook_top function

set -euo pipefail

test -z "${ZRBHWHT_SOURCED:-}" || return 0
ZRBHWHT_SOURCED=1

rbhwht_handbook_top() {
  zrbhw0_sentinel

  buc_doc_brief "Display top-level handbook index across all groups"
  buc_doc_shown || return 0

  buh_section  "Recipe Bottle Handbook"
  buh_line     "Three handbook groups covering setup, operations, and maintenance."
  buh_e
  buh_section  "Onboarding — role-based walkthroughs"
  buh_line     "  Per-role setup guides with health probes."
  buh_tt       "  Start here:   " "${RBCG_RBHOSH_START_HERE_PEDIMENT}"
  buh_tt       "  Crash course: " "${RBCG_RBHOCC_CRASH_COURSE_PEDIMENT}"
  buh_e
  buh_section  "Payor — billing and OAuth ceremonies"
  buh_line     "  GCP project ownership, OAuth consent, credential refresh."
  buh_tt       "  Establish: " "${RBCG_PAYOR_ESTABLISH_PEDIMENT}"
  buh_tt       "  Quota:     " "${RBCG_QUOTA_BUILD_PEDIMENT}"
  buh_e
  buh_section  "Windows — test infrastructure"
  buh_line     "  SSH access, WSL, Cygwin, Docker for Windows-hosted testing."

}

# eof
