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
# BKCP Position - what a bash door has to know to build or drive the kennel
#
# THE BUILDING DOORS TAKE ONE READING FROM HERE AND NO MORE. The whistle and the
# kennelman each build the kennel crate, and each reads the pin - stated at the
# invocation rather than inherited. The door law and the position they used to
# take here are build.rs's now, refused and walked once inside the build rather
# than once per door that reaches it.
#
# THE READERS THAT REMAIN STAND OUTSIDE THE KIT: a door that DRIVES the kennel
# rather than building it, as every repointed cargo site does. Such a door asks
# the currency question in bash and refuses where the whistle would have run
# cargo, and it has no build script of its own to ask - so the door law, the
# election walk and the standing-seat capture stay homed here for it. The reach
# runs inward, from a foreign door into this kit, which is the direction the
# kit's closure leaves open: what the closure forbids is this kit reaching out.
#
# NOTHING HERE KINDLES, and nothing here reads a constant of its own. Every
# function takes what it needs as an argument, so a door states its own
# coordinates and this module holds no opinion about where a repository, an
# election or a pin file stands. That is what lets the kennelman, which
# deliberately reaches no kennel door, share these readings with the whistle
# without either becoming the other's dependency.

set -euo pipefail

# Multiple inclusion guard
test -z "${ZBKCP_SOURCED:-}" || buc_die_now "Module bkcp multiply sourced - check sourcing hierarchy"
ZBKCP_SOURCED=1

# The door law: every kennel door refuses a repository carrying uncommitted
# work, so that each record maps to a position.
#
# CLEANLINESS IS THE WHOLE REPOSITORY'S, untracked files included. Elected roots
# decide currency, a different question; they do not narrow this reading, because
# the record a commit makes is a record of the whole tree and a partial one would
# be a lie about the rest.
#
# Args: <repository>
bkcp_door_law_or_die() {
  local -r z_repo="${1:-}"
  test -n "${z_repo}" || buc_die_now "bkcp_door_law_or_die: repository required"

  local z_standing=""
  z_standing=$(git -C "${z_repo}" status --porcelain) \
    || buc_die_now "Could not read the repository at ${z_repo} - the kennel refuses what it cannot survey"

  test -n "${z_standing}" || return 0

  local z_lines=()
  local z_line=""
  while IFS= read -r z_line || test -n "${z_line}"; do
    test -n "${z_line}" || continue
    z_lines+=("${z_line}")
  done <<< "${z_standing}"

  buc_warn "The repository carries uncommitted work:"
  local z_i=0
  for z_i in "${!z_lines[@]}"; do
    buc_warn "  ${z_lines[${z_i}]}"
  done

  # GIT'S OWN WORD, not the estate's, and the crate's own guard already reasons
  # it out (src/bkcf_guard.rs): the kennel ships as source and is read by
  # consumers who hold no part of this estate's vocabulary, so the act is named
  # in the dialect anyone with a repository already speaks. What changed here is
  # only that the bash may no longer say it the other way - the estate's word is
  # generated vocabulary homed in a kit no parcel carries, and the source line
  # reaching for it killed this bootstrap on every receiving station.
  buc_die_now "Every kennel door refuses an uncommitted repository, so that each verdict maps to a position - commit it and drive again"
}

# Read the channel a repository pins, from its own pin file.
#
# Read and then STATED at the invocation, never inherited: a toolchain file is
# discovered from the working directory, and these doors run from the repository
# root where a pin standing at a subdirectory is out of scope entirely. A build
# that inherited its channel would be pinned only by coincidence, which is the
# rust-build memo's silently-inert-bump finding.
#
# Args: <pin_file>
bkcp_pin_capture() {
  local -r z_pin_file="${1:-}"
  test -n "${z_pin_file}" || return 1

  local z_channel=""
  local z_line=""
  while IFS= read -r z_line || test -n "${z_line}"; do
    if [[ "${z_line}" =~ ^channel[[:space:]]*=[[:space:]]*\"([^\"]+)\" ]]; then
      z_channel="${BASH_REMATCH[1]}"
      break
    fi
  done < "${z_pin_file}"

  test -n "${z_channel}" || return 1
  echo "${z_channel}" || return 1
}

# The files an elected set names, one per line - what a build door strikes its
# exergue over.
#
# READ BY LINE AND NEVER SOURCED: the set is data a build wrote, and sourcing it
# would hand a generated file the shell. The files catena is read as the regime
# reader reads a catena - opened at its field, joined across its continuations,
# split on whitespace - and a set naming no file answers nothing, the caller
# refusing rather than striking over an empty election.
#
# Args: <set_file>
bkcp_set_capture() {
  local -r z_set="${1:-}"
  local -r z_field='BKRS_FILES="'

  test -n "${z_set}" || return 1
  test -f "${z_set}" || return 1

  local z_state="seeking"
  local z_value=""
  local z_line=""
  while IFS= read -r z_line || test -n "${z_line}"; do
    if test "${z_state}" = "seeking"; then
      case "${z_line}" in
        "${z_field}"*) z_line="${z_line#"${z_field}"}"; z_state="open" ;;
        *) continue ;;
      esac
    fi
    case "${z_line}" in
      *'"'*) z_value="${z_value} ${z_line%%\"*}"; z_state="closed"; break ;;
      *)     z_value="${z_value} ${z_line%\\}" ;;
    esac
  done < "${z_set}"

  test "${z_state}" = "closed" || return 1

  local -a z_files=()
  read -r -a z_files <<< "${z_value}" || return 1
  (( ${#z_files[@]} )) || return 1

  printf '%s\n' "${z_files[@]}" || return 1
}

# What a standing binary says it was built at, or nothing where it cannot say.
#
# THE ARTIFACT IS ASKED, never inferred from a timestamp. An mtime comparison
# answers a question about a file; this asks the binary itself, which is the only
# reading that stays true once the artifact has been copied, emplaced, or handed
# to a long-running process.
#
# Homed here rather than in the whistle because the whistle is not its only
# reader: every door that DRIVES the kennel owes the same currency question the
# whistle asks before it execs, and a door that answered it differently would act
# on a binary the whistle would have rebuilt. A stale kennel does not fail — it
# succeeds under the discipline it carried when it was struck, which is the one
# failure a report cannot catch after the fact.
#
# THE CALLER OWES THE DOOR LAW FIRST. A kennel refusing an uncommitted repository
# never reaches the line that states its seat, so this answers empty on a dirty
# tree — which a caller reads as an outrun binary unless it has already refused
# for the true reason.
#
# Args: <binary>
bkcp_standing_seat_capture() {
  local -r z_binary="${1:-}"
  test -n "${z_binary}" || return 1

  test -x "${z_binary}" || return 0

  local z_report=""
  z_report=$("${z_binary}" 2>&1) || return 0

  local z_seat=""
  local z_line=""
  while IFS= read -r z_line || test -n "${z_line}"; do
    case "${z_line}" in
      *"] seat "*) z_seat="${z_line##* }"; break ;;
    esac
  done <<< "${z_report}"

  test -n "${z_seat}" || return 0
  echo "${z_seat}" || return 1
}

# The seat's position: its newest first-parent commit touching an elected root.
#
# WALKED OVER THE ELECTION, never bare HEAD. What stales an artifact is a change
# to what it is made from; bare HEAD would report a new position for every commit
# anywhere in the repository, so a binary that had not changed would read as
# outrun and be relinked for nothing.
#
# THE SEAT'S OWN LINE, never the trunk counterpart. Tools/buk/bue0/bue_exergue.sh
# walks landings so a reader holding a record rather than the repository can
# resolve its answer - the DELIVERED reading. A commit made at a linked worktree never
# enters that walk, so a seat-built binary carrying it would sit still while
# its own source moved.
#
# The election's grammar is git's own - a directory reaches everything beneath
# it, an exclusion pathspec carves back out - so nothing here interprets a line.
#
# Args: <repository> <election_file>
bkcp_position_capture() {
  local -r z_repo="${1:-}"
  local -r z_election="${2:-}"
  test -n "${z_repo}" || return 1
  test -n "${z_election}" || return 1

  local -a z_roots=()
  local z_line=""
  while IFS= read -r z_line || test -n "${z_line}"; do
    z_line="${z_line%%#*}"
    z_line="${z_line#"${z_line%%[![:space:]]*}"}"
    z_line="${z_line%"${z_line##*[![:space:]]}"}"
    test -n "${z_line}" || continue
    z_roots+=("${z_line}")
  done < "${z_election}"

  if test "${#z_roots[@]}" -eq 0; then
    buc_log_args "The election at ${z_election} names no root - an empty election would measure the position over nothing"
    return 1
  fi

  local z_position=""
  z_position=$(git -C "${z_repo}" log -n 1 --first-parent --format=%H HEAD -- "${z_roots[@]}") \
    || return 1

  if test -z "${z_position}"; then
    buc_log_args "No commit on this seat's line touches any elected root - the election in ${z_election} names nothing this tree has ever carried"
    return 1
  fi

  echo "${z_position}" || return 1
}

# The seat's position over an elected set: its newest first-parent commit
# touching a file the set names.
#
# THE SAME WALK AS THE ROOTS FORM ABOVE, over a different election: the set's
# files, read through the set reader and handed to git as plain pathspecs, the
# reading the kennel's own seat walk takes over a collar's measure. A set names
# files and never a directory or an exclusion, so nothing here interprets an
# element either.
#
# Args: <repository> <set_file>
bkcp_set_position_capture() {
  local -r z_repo="${1:-}"
  local -r z_set="${2:-}"

  test -n "${z_repo}" || return 1
  test -n "${z_set}"  || return 1

  local z_listed=""
  z_listed=$(bkcp_set_capture "${z_set}") || return 1

  local -a z_files=()
  local z_file=""
  while IFS= read -r z_file || test -n "${z_file}"; do
    test -n "${z_file}" || continue
    z_files+=("${z_file}")
  done <<< "${z_listed}"

  if test "${#z_files[@]}" -eq 0; then
    buc_log_args "The elected set at ${z_set} names no file - an empty election would measure the position over nothing"
    return 1
  fi

  local z_position=""
  z_position=$(git -C "${z_repo}" log -n 1 --first-parent --format=%H HEAD -- "${z_files[@]}") \
    || return 1

  if test -z "${z_position}"; then
    buc_log_args "No commit on this seat's line touches any file the set at ${z_set} names"
    return 1
  fi

  echo "${z_position}" || return 1
}

# eof
