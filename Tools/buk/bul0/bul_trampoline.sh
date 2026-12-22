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
# TEMPLATE — copy to `tt/z-coachman.sh` in your own repository, fill the one
# «...» substitution below, and delete this template line and the two above it.
#
# z-coachman.sh — universal tabtarget trampoline.
#
# Every tt/*.sh dispatches through here, saying its configuration on one line
# ahead of its exec:
#   set -- '<kit>/<id>_workbench.sh[ buuc_…]' "$@"
#   exec "${BASH_SOURCE[0]%/*}/z-coachman.sh" "${0##*/}" "${@}"
#
# so this file receives the tabtarget basename, then the configuration, then
# the user's arguments, and exports nothing. Three responsibilities:
#   1. Hold the name of your moorings directory.
#   2. Normalize cwd to the repository root, so every workbench starts from a
#      deterministic directory whatever directory the user invoked from.
#   3. Read BURC_TOOLS_DIR from the moorings' burc.env with builtins alone and
#      exec the kit's shared gate, bul_turnpike.sh, beneath that directory,
#      handing it the workbench path joined onto the tools directory, then the
#      configuration, the seat (the directory whose tt/ this file was reached
#      through) and the moorings directory, then the tabtarget basename and
#      the user's arguments.
#
# The configuration's first word names the workbench by its path relative to
# the tools directory; a workbench standing outside that directory is named by
# a path climbing out of it.
#
# This file is the SOLE place that knows where your repository keeps its
# moorings directory. The kit consumes the absolute path handed below rather
# than hardcoding a directory name, which is what lets one kit serve every
# repository — so this trampoline is yours to write, and no door generates it.

set -u

zbul_trampoline_die() {
  echo "z-coachman: ${1:-}" >&2 || exit 1
  exit 1
}

# Resolve own directory to an absolute path before any chdir.
z_dir="${BASH_SOURCE[0]%/*}"
case "${z_dir}" in
  /*) ;;
  *)  z_dir="${PWD}/${z_dir}" ;;
esac

# Your repository's moorings directory, a child of the repository root. It holds
# burc.env.
z_moorings_dir="«your-moorings-dirname»"

z_canonical="set -- '<kit>/<id>_workbench.sh[ buuc_…]' \"\$@\""

# The configuration's first word names the workbench, relative to the tools
# directory. A tabtarget carrying no configuration line hands the user's first
# argument here, or nothing.
z_workbench=""
test "$#" -lt 2 || z_workbench="${2%% *}"
case "${z_workbench}" in
  /*) z_workbench="" ;;
  *_workbench.sh) ;;
  *) z_workbench="" ;;
esac
test -n "${z_workbench}" \
  || zbul_trampoline_die "no configuration naming a workbench was handed; it is said on one line ahead of the exec: ${z_canonical}"

# Normalize cwd to the repository root for the dispatched workbench; the seat is
# the directory reached, absolute and symlink-resolved.
cd -P "${z_dir}/.." || zbul_trampoline_die "cannot cd to repo root"

# The tools directory, read off the moorings' config regime line by line with
# builtins alone. The value is taken literally: a quoted, expanded or commented
# one is refused rather than interpreted.
z_regime="${PWD}/${z_moorings_dir}/burc.env"
z_tools=""
z_line=""
while IFS= read -r z_line || test -n "${z_line}"; do
  case "${z_line}" in
    BURC_TOOLS_DIR=*) z_tools="${z_line#BURC_TOOLS_DIR=}" ;;
  esac
done < "${z_regime}" || zbul_trampoline_die "cannot read ${z_regime}"
case "${z_tools}" in
  ''|*[\"\'\$\`\\#[:space:]]*)
    zbul_trampoline_die "${z_regime} names no literal tools directory; its line reads BURC_TOOLS_DIR=<directory>, unquoted"
    ;;
esac

# Fail loud on a mistyped workbench rather than dispatching to nothing.
test -f "${z_tools}/${z_workbench}" \
  || zbul_trampoline_die "no workbench '${z_workbench}' (looked for ${z_tools}/${z_workbench} beneath ${PWD}), named by the configuration line: ${z_canonical}"

# Hand the shared gate the joined workbench path, the configuration, the seat
# and the moorings directory (absolute, cd-proof), then the tabtarget basename
# and the user's arguments.
exec "${z_tools}/buk/bul0/bul_turnpike.sh" "${z_tools}/${z_workbench}" "${2:-}" "${PWD}" "${PWD}/${z_moorings_dir}" "${1:-}" "${@:3}" \
  || zbul_trampoline_die "cannot exec ${z_tools}/buk/bul0/bul_turnpike.sh"
