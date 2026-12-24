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
# BUK Zipper - Colophon registry via parallel arrays with regime-selection channels

set -euo pipefail

# Multiple inclusion detection
test -z "${ZBUZ_SOURCED:-}" || buc_die_now "Module buz multiply sourced - check sourcing hierarchy"
ZBUZ_SOURCED=1

######################################################################
# Internal kindle boilerplate

zbuz_kindle() {
  test -z "${ZBUZ_KINDLED:-}" || buc_die_now "buz already kindled"

  # Registry rolls (populated by buz_enroll in consumer kindle, same-process only)
  z_buz_colophon_roll=()
  z_buz_module_roll=()
  z_buz_command_roll=()
  z_buz_channel_roll=()
  z_buz_describe_roll=()

  # Group rolls (populated by buz_group, consumed by buz_emit_context)
  z_buz_group_index_roll=()
  z_buz_group_prefix_roll=()
  z_buz_group_description_roll=()

  # Tome rolls (populated by buz_tome_seat, consumed by buz_emit_context and
  # buz_emit_roll). A tome is a division of the shared roll — the run one zipper
  # contributes. It marks the roll index where that run begins and carries the
  # name the emitters scope by. One level above the group: a tome holds groups, a
  # group holds colophons.
  z_buz_tome_index_roll=()
  z_buz_tome_name_roll=()

  readonly ZBUZ_KINDLED=1
}

######################################################################
# Internal sentinel

zbuz_sentinel() {
  test "${ZBUZ_KINDLED:-}" = "1" || buc_die_now "Module buz not kindled - call zbuz_kindle first"
}

######################################################################
# Internal helpers

# zbuz_resolve_tabtarget_capture() - Resolve colophon to tabtarget path
# Args: colophon
# Returns: tabtarget path or exit 1
zbuz_resolve_tabtarget_capture() {
  zbuz_sentinel

  local z_colophon="${1:-}"
  test -n "${z_colophon}" || return 1

  local z_matches=("${BURC_TABTARGET_DIR}/${z_colophon}."*.sh)

  # Bash 3.2: no-match glob returns literal — check with test -e
  test -e "${z_matches[0]}" || return 1

  # Allow multiple matches (imprinted colophons share a colophon prefix)
  # Return first match as representative
  echo "${z_matches[0]}"
}

######################################################################
# Tome declaration (registry division for multi-zipper emission)

# buz_tome_seat() - Open a tome: the division of the shared roll one zipper owns.
# Args: name
# Records the current roll length as this tome's start index, the same marker
# trick buz_group uses one level down. Each emitter scopes its output to one
# named tome, so a roll shared by several zippers yields one zipper's colophons
# without cross-leak. Call once per zipper, before that zipper's first
# buz_group/buz_enroll. The count is checked, so a call handing more than a name
# dies here rather than dropping the rest unread.
buz_tome_seat() {
  zbuz_sentinel

  test $# -eq 1 || buc_die_now "buz_tome_seat: requires 1 argument (name), got $#"

  local -r z_name="${1:-}"
  test -n "${z_name}" || buc_die_now "buz_tome_seat: name required"

  z_buz_tome_index_roll+=("${#z_buz_colophon_roll[@]}")
  z_buz_tome_name_roll+=("${z_name}")
}

# buz_tome_declared_predicate() - True when the named tome is open in this process.
# Args: name
# An artifact generated over a ROSTER of tomes holds only the tomes its generator
# happened to kindle — so a generator that forgets one produces a smaller file
# rather than an error, and the omission surfaces far from the mistake. BUK
# cannot hold the roster (it is kit-ignorant by charter), so it offers the
# question instead, and the generator that owns the artifact asserts the answer.
buz_tome_declared_predicate() {
  zbuz_sentinel

  local -r z_name="${1:-}"
  test -n "${z_name}" || return 1

  local z_i=0
  for z_i in "${!z_buz_tome_name_roll[@]}"; do
    test "${z_buz_tome_name_roll[${z_i}]}" != "${z_name}" || return 0
  done
  return 1
}

######################################################################
# Group declaration (category metadata for context generation)

# buz_group() - Declare a colophon group category
# Args: prefix, description
# Stores group metadata at the current roll position for buz_emit_context and
# buz_emit_roll. The count is checked, so a call handing a name ahead of the
# prefix dies here rather than standing with its fields shifted.
buz_group() {
  zbuz_sentinel

  test $# -eq 2 || buc_die_now "buz_group: requires 2 arguments (prefix description), got $#"

  local -r z_prefix="${1:-}"
  local -r z_description="${2:-}"
  test -n "${z_prefix}"      || buc_die_now "buz_group: prefix required"
  test -n "${z_description}" || buc_die_now "buz_group: description required"

  z_buz_group_index_roll+=("${#z_buz_colophon_roll[@]}")
  z_buz_group_prefix_roll+=("${z_prefix}")
  z_buz_group_description_roll+=("${z_description}")
}

######################################################################
# Public enroll (kindle-only registry population)

# buz_enroll() - Register colophon tuple in parallel rolls
# Args: colophon, module, command, channel, description
# All 5 arguments required. The colophon is the constant its kit declares for the
# door, never a literal: the zipper sources the file declaring it at its own
# head. Channel, each value a name this kit declares:
#   buz_none        - no folio
#   buz_imprint     - the folio is the tabtarget filename's third token
#   buz_param1      - the folio is the first argument
#   buz_passthrough - no folio, every argument handed to the command as typed: the
#                     channel a door takes when it forwards its arguments to a
#                     program of its own
# Side effects: populates registry rolls (must be called in same process, NOT inside $())
buz_enroll() {
  zbuz_sentinel

  test $# -eq 5 || buc_die_now "buz_enroll: requires 5 arguments (colophon module command channel description), got $#"

  local -r z_colophon="${1:-}"
  local -r z_module="${2:-}"
  local -r z_command="${3:-}"
  local -r z_channel="${4:-}"
  local -r z_description="${5:-}"
  test -n "${z_colophon}"    || buc_die_now "buz_enroll: colophon required"
  test -n "${z_module}"      || buc_die_now "buz_enroll: module required"
  test -n "${z_command}"     || buc_die_now "buz_enroll: command required"
  test -n "${z_description}" || buc_die_now "buz_enroll: description required"

  # Validate channel value. A door taking no folio says so, so an empty channel is
  # an omission and dies as any other value outside the four does.
  case "${z_channel}" in
    "buz_none"|"buz_imprint"|"buz_param1"|"buz_passthrough") ;;
    *) buc_die_now "buz_enroll: invalid channel for ${z_colophon}: '${z_channel}' (buz_none, buz_imprint, buz_param1 or buz_passthrough)" ;;
  esac

  # Roll population (only persists in same-process context, lost in $() subshell)
  z_buz_colophon_roll+=("${z_colophon}")
  z_buz_module_roll+=("${z_module}")
  z_buz_command_roll+=("${z_command}")
  z_buz_channel_roll+=("${z_channel}")
  z_buz_describe_roll+=("${z_description}")
}

######################################################################
# Rust const projection (emit one pub const line per name/value pair)

# buz_emit_const_str() - Emit one Rust string const declaration to stdout
# Args: const_name, value
# Writes: pub const <const_name>: &str = "<value>";
# Ignorant of RBK: names nothing domain-specific. Per-pair scalar interface —
# callers loop their own data and invoke once per pair (bash 3.2 has no clean
# way to pass a pair-list to a function; per-pair scalar calls are trivial).
buz_emit_const_str() {
  zbuz_sentinel

  local -r z_name="${1:-}"
  local -r z_value="${2:-}"
  test -n "${z_name}"  || buc_die_now "buz_emit_const_str: const name required"
  test -n "${z_value}" || buc_die_now "buz_emit_const_str: value required"

  printf 'pub const %s: &str = "%s";\n' "${z_name}" "${z_value}" || buc_die_now
}

# buz_emit_const_i32() - Emit one Rust numeric const declaration to stdout
# Args: const_name, value
# Writes: pub const <const_name>: i32 = <value>;
# Numeric sibling of buz_emit_const_str for values consumers compare as integers
# (exit codes — process status lands as i32 on the Rust side). Value must be
# all digits: the band lives in 0-255 exit space, so no sign handling.
buz_emit_const_i32() {
  zbuz_sentinel

  local -r z_name="${1:-}"
  local -r z_value="${2:-}"
  test -n "${z_name}" || buc_die_now "buz_emit_const_i32: const name required"
  [[ "${z_value}" =~ ^[0-9]+$ ]] || buc_die_now "buz_emit_const_i32: all-digit value required for ${z_name}, got '${z_value}'"

  printf 'pub const %s: i32 = %s;\n' "${z_name}" "${z_value}" || buc_die_now
}

######################################################################
# Context generation (emit markdown from registry metadata)

# buz_emit_context() - Emit one named tome's colophons as markdown, by group.
# Args: tome_name, tabtarget_dir
# Writes markdown to stdout for the named tome's run of the roll only, so a roll
# shared by several zippers never leaks another zipper's colophons into this
# tome's context file. Groups come from buz_group; descriptions from buz_enroll;
# frontispiece extracted from tabtarget filenames on disk.
buz_emit_context() {
  zbuz_sentinel

  local -r z_tome_name="${1:-}"
  local -r z_tt_dir="${2:-}"
  test -n "${z_tome_name}" || buc_die_now "buz_emit_context: tome name required"
  test -n "${z_tt_dir}"    || buc_die_now "buz_emit_context: tabtarget directory required"

  # Resolve the named tome to its [start, end) slice of the shared roll.
  local z_start=""
  local z_end="${#z_buz_colophon_roll[@]}"
  local z_t=""
  for z_t in "${!z_buz_tome_name_roll[@]}"; do
    test "${z_buz_tome_name_roll[z_t]}" = "${z_tome_name}" || continue
    z_start="${z_buz_tome_index_roll[z_t]}"
    if (( z_t + 1 < ${#z_buz_tome_index_roll[@]} )); then
      z_end="${z_buz_tome_index_roll[z_t + 1]}"
    fi
    break
  done
  test -n "${z_start}" || buc_die_now "buz_emit_context: unknown tome: ${z_tome_name}"

  printf '%s\n' "## Command Reference (Generated)" || buc_die_now
  printf '%s\n' "" || buc_die_now
  printf '%s\n' "<!-- Generated by buz_emit_context from zipper registry. Do not edit. -->" || buc_die_now
  printf '%s\n' "<!-- Regenerate: tt/rbw-tb.Build.sh -->" || buc_die_now
  printf '%s\n' "" || buc_die_now
  printf '%s\n' "**Folio** is the runtime target value passed to a command (nameplate moniker, role name, etc.)." || buc_die_now
  printf '%s\n' "The Folio column shows how each tabtarget receives it:" || buc_die_now
  printf '%s\n' "" || buc_die_now
  printf '%s\n' "- **buz_imprint**: Folio is carried in the filename — one tabtarget per target (e.g., \`tt/rbw-cC.Charge.tadmor.sh\`)" || buc_die_now
  printf '%s\n' "- **buz_param1**: Folio is passed as a command-line argument (e.g., \`tt/rbw-cKB.KludgeBottle.sh tadmor\`)" || buc_die_now
  printf '%s\n' "- **buz_passthrough**: No folio — every argument reaches the command as typed" || buc_die_now
  printf '%s\n' "- **—**: No folio needed — standalone command" || buc_die_now
  printf '%s\n' "" || buc_die_now

  # Advance the group cursor past any groups that fall before this tome's start.
  local z_group_cursor=0
  while (( z_group_cursor < ${#z_buz_group_index_roll[@]} )) \
        && (( z_buz_group_index_roll[z_group_cursor] < z_start )); do
    z_group_cursor=$((z_group_cursor + 1))
  done

  local z_in_table=0
  local z_group_open=0
  local z_pending_desc=""
  local z_pending_prefix=""
  local z_i="${z_start}"

  while (( z_i < z_end )); do
    # Note (don't emit yet) the group header when we reach its starting index —
    # emission is deferred until the group's first surviving row, so a group
    # whose every colophon lacks a tabtarget on disk never prints an empty table.
    if (( z_group_cursor < ${#z_buz_group_index_roll[@]} )) \
       && (( z_i == z_buz_group_index_roll[z_group_cursor] )); then
      z_group_open=0
      z_pending_desc="${z_buz_group_description_roll[z_group_cursor]}"
      z_pending_prefix="${z_buz_group_prefix_roll[z_group_cursor]}"
      z_group_cursor=$((z_group_cursor + 1))
    fi

    # Resolve frontispiece from tabtarget filename; a colophon with no matching
    # tabtarget on disk (withheld from this tree) is omitted, not gutted.
    local z_colophon="${z_buz_colophon_roll[z_i]}"
    local z_matches=("${z_tt_dir}/${z_colophon}."*.sh)
    if ! test -e "${z_matches[0]}"; then
      z_i=$((z_i + 1))
      continue
    fi
    local z_basename="${z_matches[0]##*/}"
    local z_stem="${z_basename%.sh}"
    local z_skip=$(( ${#z_colophon} + 1 ))
    local z_after="${z_stem:z_skip}"
    local z_frontispiece="${z_after%%.*}"

    if (( ! z_group_open )); then
      if (( z_in_table )); then
        printf '%s\n' "" || buc_die_now
      fi
      printf '### %s (`%s`)\n' "${z_pending_desc}" "${z_pending_prefix}" || buc_die_now
      printf '%s\n' "" || buc_die_now
      printf '%s\n' "| Colophon | Frontispiece | Folio | Purpose |" || buc_die_now
      printf '%s\n' "|----------|-------------|-------|---------|" || buc_die_now
      z_group_open=1
      z_in_table=1
    fi

    local z_folio_display="${z_buz_channel_roll[z_i]}"
    test "${z_folio_display}" != "buz_none" || z_folio_display="—"
    local z_desc="${z_buz_describe_roll[z_i]:-}"
    printf '| `%s` | %s | %s | %s |\n' "${z_colophon}" "${z_frontispiece}" "${z_folio_display}" "${z_desc}" || buc_die_now

    z_i=$((z_i + 1))
  done

  if (( z_in_table )); then
    printf '%s\n' "" || buc_die_now
  fi
}

######################################################################
# Terminal roll emission (the help-door face)

# buz_emit_roll() - Emit one named tome's colophons as terminal lines, by group.
# Args: tome_name, tabtarget_dir [, colophon_filter]
# The terminal twin of buz_emit_context above: the same walk over that tome's run
# of the shared roll, the same deferred group headers, the same
# frontispiece-from-disk read that omits a colophon withheld from this tree. It
# differs only in what it emits — operator-facing lines through the console
# module rather than markdown to stdout — and in the optional filter, which
# narrows the emission to one colophon matched either whole or with its group's
# prefix dropped, so an operator may name a door the short way they read it in a
# listing. A filter no colophon answers dies naming the whole family, since a
# silent empty listing would read as "no such family" rather than "no such door".
# Kit-ignorant like its twin: every fact printed comes from the registry.
buz_emit_roll() {
  zbuz_sentinel

  local -r z_tome_name="${1:-}"
  local -r z_tt_dir="${2:-}"
  local -r z_filter="${3:-}"
  test -n "${z_tome_name}" || buc_die_now "buz_emit_roll: tome name required"
  test -n "${z_tt_dir}"    || buc_die_now "buz_emit_roll: tabtarget directory required"

  # Resolve the named tome to its [start, end) slice of the shared roll.
  local z_start=""
  local z_end="${#z_buz_colophon_roll[@]}"
  local z_t=""
  for z_t in "${!z_buz_tome_name_roll[@]}"; do
    test "${z_buz_tome_name_roll[z_t]}" = "${z_tome_name}" || continue
    z_start="${z_buz_tome_index_roll[z_t]}"
    if (( z_t + 1 < ${#z_buz_tome_index_roll[@]} )); then
      z_end="${z_buz_tome_index_roll[z_t + 1]}"
    fi
    break
  done
  test -n "${z_start}" || buc_die_now "buz_emit_roll: unknown tome: ${z_tome_name}"

  # Advance the group cursor past any groups that fall before this tome's start.
  local z_group_cursor=0
  while (( z_group_cursor < ${#z_buz_group_index_roll[@]} )) \
        && (( z_buz_group_index_roll[z_group_cursor] < z_start )); do
    z_group_cursor=$((z_group_cursor + 1))
  done

  local z_group_open=0
  local z_emitted=0
  local z_pending_desc=""
  local z_prefix=""
  local z_family=""
  local z_i="${z_start}"

  while (( z_i < z_end )); do
    # Note (don't emit yet) the group header when we reach its starting index, so
    # a group whose every row is withheld or filtered away never prints a header
    # with nothing under it.
    if (( z_group_cursor < ${#z_buz_group_index_roll[@]} )) \
       && (( z_i == z_buz_group_index_roll[z_group_cursor] )); then
      z_group_open=0
      z_pending_desc="${z_buz_group_description_roll[z_group_cursor]}"
      z_prefix="${z_buz_group_prefix_roll[z_group_cursor]}"
      z_group_cursor=$((z_group_cursor + 1))
    fi

    local z_colophon="${z_buz_colophon_roll[z_i]}"
    local z_matches=("${z_tt_dir}/${z_colophon}."*.sh)
    if ! test -e "${z_matches[0]}"; then
      z_i=$((z_i + 1))
      continue
    fi

    # The family the refusal names is what stands on disk, gathered before the
    # filter runs — a door withheld from this tree is not a door to offer.
    z_family="${z_family:+${z_family} }${z_colophon}"

    local z_short="${z_colophon#"${z_prefix}"}"
    if test -n "${z_filter}" \
       && test "${z_filter}" != "${z_colophon}" \
       && test "${z_filter}" != "${z_short}"; then
      z_i=$((z_i + 1))
      continue
    fi

    if (( ! z_group_open )); then
      if (( z_emitted )); then
        buc_bare ""
      fi
      buc_bare "${z_pending_desc}"
      z_group_open=1
    fi

    # Channel to plain words: what the operator has to type, not the enrollment's
    # own vocabulary. A door whose folio is OPTIONAL says so in its description,
    # which is why this says only how the folio arrives.
    local z_takes=""
    case "${z_buz_channel_roll[z_i]}" in
      "buz_none")        z_takes="takes nothing"                ;;
      "buz_param1")      z_takes="takes one argument"           ;;
      "buz_imprint")     z_takes="named in the file"            ;;
      "buz_passthrough") z_takes="takes its arguments as typed" ;;
      *) buc_die_now "buz_emit_roll: unknown channel: ${z_buz_channel_roll[z_i]}" ;;
    esac

    buc_bare "  ${z_matches[0]}  [${z_takes}]  ${z_buz_describe_roll[z_i]:-}"
    z_emitted=1
    z_i=$((z_i + 1))
  done

  if test -n "${z_filter}" && (( ! z_emitted )); then
    buc_die_now "buz_emit_roll: no door answers '${z_filter}' - the family is: ${z_family}"
  fi
}

######################################################################
# Healthcheck (opt-in tabtarget validation — called by consumer, not by BUK)

# buz_healthcheck() - Validate that all enrolled colophons have tabtargets on disk
# Collects every enrolled colophon lacking a tabtarget and dies with the full
# list (not first-only), so a completeness sweep names every gap in one pass.
# Call after enrollment is complete.
#
# THE SWEEP IS THE SOURCE TREE'S PROOF, NEVER A GATE AT DISPATCH. No workbench
# calls it: a tree routes whatever tabtargets stand, because a delivered tree
# legitimately holds the subset of a kit's doors it uses, and a kit release that
# adds a door must not break every consumer's workbench until they copy it. The
# source tree proves its own roster complete by test. Recipemuster ruled this
# first, relocating the sweep off its per-dispatch path onto a qualification
# door withheld from delivery (its 260701 landing), and this tree follows it.
buz_healthcheck() {
  zbuz_sentinel

  local z_missing=()
  local z_resolved=""
  local z_resolve_status=0
  local z_i=""
  for z_i in "${!z_buz_colophon_roll[@]}"; do
    z_resolve_status=0
    z_resolved=$(zbuz_resolve_tabtarget_capture "${z_buz_colophon_roll[z_i]}") || z_resolve_status=$?
    test "${z_resolve_status}" -eq 0 || z_missing+=("${z_buz_colophon_roll[z_i]}")
  done

  test "${#z_missing[@]}" -eq 0 || buc_die_now \
    "buz_healthcheck: ${#z_missing[@]} enrolled colophon(s) without a tabtarget in ${BURC_TABTARGET_DIR}/: ${z_missing[*]}"
}

######################################################################
# Lookup dispatch

# buz_exec_lookup() - Resolve colophon via registry and exec
# Args: colophon, base_dir [, extra args passed through to exec]
# Execs: BUZ_FOLIO=<folio> ${base_dir}/${module} ${command} [extra args]
# Dies if colophon not found
buz_exec_lookup() {
  zbuz_sentinel

  local z_colophon="${1:-}"
  local z_base_dir="${2:-}"
  test -n "${z_colophon}" || buc_die_now "buz_exec_lookup: colophon required"
  test -n "${z_base_dir}" || buc_die_now "buz_exec_lookup: base_dir required"
  test "$#" -lt 2 || shift 2

  # Find colophon in registry
  local z_found=""
  local z_i=""
  for z_i in "${!z_buz_colophon_roll[@]}"; do
    test "${z_buz_colophon_roll[z_i]}" = "${z_colophon}" || continue
    z_found="${z_i}"
    break
  done
  test -n "${z_found}" || buc_die_now "buz_exec_lookup: colophon not found: ${z_colophon}"

  # Decode folio from channel
  local z_folio=""
  local z_args=("$@")
  case "${z_buz_channel_roll[z_found]}" in
    "buz_none")
      if (( ${#z_args[@]} )); then
        buc_warn "Colophon '${z_colophon}' takes no folio; ignoring unexpected argument(s): ${z_args[*]}"
        z_args=()
      fi
      ;;
    "buz_imprint")
      z_folio="${BURD_TOKEN_3}"
      ;;
    "buz_param1")
      if (( ${#z_args[@]} )); then
        z_folio="${z_args[0]}"
        z_args=("${z_args[@]:1}")
      fi
      ;;
    "buz_passthrough")
      # No folio: the command receives every argument exactly as the door was
      # given them, empty ones and spaced ones included, in order.
      ;;
    *)
      buc_die_now "buz_exec_lookup: unknown channel: ${z_buz_channel_roll[z_found]}"
      ;;
  esac

  # Dispatch with folio in exec environment
  if test "${#z_args[@]}" -gt 0; then
    BUZ_FOLIO="${z_folio}" exec "${z_base_dir}/${z_buz_module_roll[z_found]}" "${z_buz_command_roll[z_found]}" "${z_args[@]}" \
      || buc_die_now "buz_exec_lookup: exec failed: ${z_buz_module_roll[z_found]}"
  else
    BUZ_FOLIO="${z_folio}" exec "${z_base_dir}/${z_buz_module_roll[z_found]}" "${z_buz_command_roll[z_found]}" \
      || buc_die_now "buz_exec_lookup: exec failed: ${z_buz_module_roll[z_found]}"
  fi
}

# eof
