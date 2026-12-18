#!/bin/bash
#
# Copyright 2026 Scale Invariant, Inc.
# All rights reserved.
# SPDX-License-Identifier: LicenseRef-Proprietary
#
# Author: Brad Hyslop <bhyslop@scaleinvariant.org>
#
# Recipe Bottle Windows Handbook - rbhwto_top function

set -euo pipefail

test -z "${ZRBHWTO_SOURCED:-}" || return 0
ZRBHWTO_SOURCED=1

rbhwto_top() {
  zrbhw0_sentinel

  buc_doc_brief "Display Windows handbook orchestrator — full setup sequence"
  buc_doc_shown || return 0

  buh_section  "Windows Test Infrastructure Setup"
  buh_line     "Complete setup sequence for running Recipe Bottle tests on a Windows host."
  buym_cmd_yawp "${ZRBHW0_WSL_DISTRO}"; local -r z_wsl_distro_yelp="${z_buym_yelp}"
  buh_line "   Target WSL distro: ${z_wsl_distro_yelp}"
  buym_cmd_yawp "${ZRBHW0_DOCKER_CONTEXT}"; local -r z_docker_context_yelp="${z_buym_yelp}"
  buh_line "   Docker context:    ${z_docker_context_yelp}"
  buh_e
  buh_section  "Phase 1: SSH Reachability (BUK — operator-manual prerequisite)"
  buh_tt       "  1. Jurisdiction handbook walkthrough:  " "${BUWZ_HJ0_TOP}"
  buh_line     "  2. SSH client key generation:          Generate SSH client key per vendor docs (e.g., 'ssh-keygen -t ed25519')"
  buh_e
  buh_section  "Phase 2: Admin Trust + sshd Harden (BUK — jurisdiction)"
  buh_tt       "  3. Caparison-Windows (admin SSH + harden): " "${BUWZ_JP_CAPARISON_WIN}" "" " <investiture>"
  buh_e
  buh_section  "Phase 3: Environments (BUK — generic OS install)"
  buh_line     "  4. WSL distribution setup:             Install WSL and create distribution per vendor docs"
  buh_line     "     Use distribution name: ${z_wsl_distro_yelp}"
  buh_line     "  5. Cygwin installation:                Install Cygwin POSIX userland per vendor docs"
  buh_line     "     Required packages: bash, openssl, curl"
  buh_line     "     Cygwin curl MUST precede Windows curl on PATH — verify: 'type -a curl' shows /usr/bin/curl first"
  buh_line     "     (Windows-native curl.exe cannot write -o output to /cygdrive paths; breaks OAuth + HTTP steps)"
  buh_e
  buh_section  "Phase 4: Workload Provisioning (BUK — jurisdiction)"
  buh_tt       "  6. Garrison-Cygwin (workload):         " "${BUWZ_JP_GARRISON_CYGWIN}" "" " <investiture>"
  buh_tt       "  7. Garrison-WSL (workload):            " "${BUWZ_JP_GARRISON_WSL}" "" " <investiture>"
  buh_e
  buh_section  "Phase 5: Docker (RBK — project-specific)"
  buh_tt       "  8. Docker Desktop install:             " "${RBZ_HW_DOCKER_DESKTOP}"
  buh_tt       "  9. Docker context discipline:          " "${RBZ_HW_DOCKER_CONTEXT}"

}

# eof
