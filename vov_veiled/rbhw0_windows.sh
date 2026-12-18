#!/bin/bash
#
# Copyright 2026 Scale Invariant, Inc.
# All rights reserved.
# SPDX-License-Identifier: LicenseRef-Proprietary
#
# Author: Brad Hyslop <bhyslop@scaleinvariant.org>
#
# Recipe Bottle Windows Handbook - Base module (kindle, sentinel, source guard)

set -euo pipefail

test -z "${ZRBHW0_SOURCED:-}" || buc_die_now "Module rbhw multiply sourced - check sourcing hierarchy"
ZRBHW0_SOURCED=1

zrbhw0_kindle() {
  test -z "${ZRBHW0_KINDLED:-}" || buc_die_now "Module rbhw already kindled"

  readonly ZRBHW0_WSL_DISTRO="rbtww-main"
  readonly ZRBHW0_DOCKER_CONTEXT="wsl-native"

  readonly ZRBHW0_KINDLED=1
}

zrbhw0_sentinel() {
  test "${ZRBHW0_KINDLED:-}" = "1" || buc_die_now "Module rbhw not kindled - call zrbhw0_kindle first"
}

# eof
