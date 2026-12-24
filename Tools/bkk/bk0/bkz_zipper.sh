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
# BKZ Zipper - Colophon registry for the Bash Kennel's workbench
#
# ONE TABTARGET PER DOOR, THE COLLAR ITS ARGUMENT (operator, 260905). Every door
# of the frozen command surface is enrolled here, whether or not its interior
# stands, and a door still being built is refused by the kennel BY NAME rather
# than by being absent from this registry: an absent colophon is a tab
# completion that finds nothing, which reads as a kit that never had the door.
#
# THE REGISTRY IS WHERE THE COMMAND SURFACE IS DISCOVERABLE, since every door
# wears one tabtarget and the operator face of the whole surface is the listing
# of `tt/`. So each description says what its door DOES, in a line, and the
# roster below is complete on purpose.
#
# FIVE ENROLLMENTS ARE NOT DOORS of the collar register: the kennelman, which
# runs this kit's hurdles outside the kennel; the whistle, which is the bash
# bootstrap the envelope names interior; rebed, the readiness converge, whose
# toolchain half is bash because a gutted toolchain is exactly when no kennel
# can be built; and the hayloft tool's two verbs, bale and unbale, each a mush
# of the tool's app collar taken as a step. The first three stand at the foot of
# the list for that reason; the hayloft's two stand beside bleach, the other
# operator act that reaches past the tree.

set -euo pipefail

# Multiple inclusion guard
test -z "${ZBKZ_SOURCED:-}" || buc_die_now "Module bkz multiply sourced - check sourcing hierarchy"
ZBKZ_SOURCED=1

# The colophons of the kennel, each declared once and cited by every enrollment
# below. That file carries its own inclusion guard.
source "${BASH_SOURCE[0]%/*}/bkv_breviary.sh" || buc_die_now "Failed to source bkv_breviary.sh"

######################################################################
# Colophon registry initialization

zbkz_kindle() {
  test -z "${ZBKZ_KINDLED:-}" || buc_die_now "bkz already kindled"

  # Verify buz zipper is kindled (workbench kindles buz first)
  zbuz_sentinel

  local z_mod="bkcw_cli.sh"
  buz_group "bkw-" "The Bash Kennel: the launch discipline every build and test door passes through"

  # THE SIX DOORS OF THE FREEZE, in the order the envelope's own table lists
  # them. Three the operator types most days - mush, derby, heel - and their
  # first letters stand apart on purpose; three an agent reaches for when the
  # work calls - lineup, tattoo, muzzle.
  #
  # EVERY COLOPHON HERE IS ON buz_param1, INCLUDING THE DOORS THAT TAKE NOTHING,
  # and the uniformity is deliberate. The buz_none channel does not refuse a stray
  # argument - it WARNS and drops it, and the command then runs as though nothing
  # was typed. For `scoop` that would mean an operator who named one collar
  # watching the whole yard go; for `derby`, a whole-kennel run they did not ask
  # for. On buz_param1 the argument reaches the door, and the door's own law refuses
  # it by name, which is where a grammar belongs: the kennel states what each
  # door takes, and this registry states only how the argument travels.
  buz_enroll "${BKV_MUSH_PEDIMENT}"        "${z_mod}" "bkcw_mush"   "buz_param1" "Launches what one collar names: a test suite, linted first and narrowed by any patterns that follow the collar, or a program, handed every argument that follows the collar exactly as typed."
  buz_enroll "${BKV_DERBY_PEDIMENT}"       "${z_mod}" "bkcw_derby"  "buz_param1" "Runs every test suite this tree's collars declare, one after another and on past any that fails, and gives one verdict over the whole that names every red suite. It refuses before the first suite where any collar is invalid or anything a suite needs is missing, naming what supplies it."
  buz_enroll "${BKV_LINEUP_PEDIMENT}"      "${z_mod}" "bkcw_lineup" "buz_param1" "Lists the tests one suite collar holds, as that suite's own runner names them, and runs none of them."
  buz_enroll "${BKV_TATTOO_PEDIMENT}"      "${z_mod}" "bkcw_tattoo" "buz_param1" "Reports what one collar declares, every fault found in that declaration, and whether the build a launch would use stands current. It changes nothing on disk."
  buz_enroll "${BKV_HEEL_PEDIMENT}"        "${z_mod}" "bkcw_heel"   "buz_param1" "Builds what one collar names from the source as it stands, and installs it where that collar says it belongs."
  buz_enroll "${BKV_BKCW_MUZZLE_PEDIMENT}" "${z_mod}" "bkcw_muzzle" "buz_param1" "Holds every weaned Collar to its Muzzle and reports each barred call it finds, each one printed with the sentence that tells its author what to use instead."

  # TWO DOORS SLATED AFTER THE FREEZE, on the operator's election in each case.
  # They are doors of the collar register like the six above and differ only in
  # when they were elected.
  buz_enroll "${BKV_GANGLINE_PEDIMENT}" "${z_mod}" "bkcw_gangline" "buz_param1" "Works out one collar's dependency lock afresh and writes it, leaving the change for you to commit. No other door writes a lock."
  buz_enroll "${BKV_SCOOP_PEDIMENT}"    "${z_mod}" "bkcw_scoop"    "buz_param1" "Removes every build directory in this tree, each collar's and each that no collar owns. Run it deliberately, on your own word: nothing calls it, and the next build lays again what it took."

  # SCENT, the door the tree's own build doors call after a release build: an
  # app collar striking an exergue has its elected set derived from the dep-info
  # cargo left beside the artifact. It writes a tracked file and refuses, on the
  # gangline's precedent, so the set is committed before the build runs again.
  # The letter is c, scoop holding s.
  buz_enroll "${BKV_BKCW_SCENT_PEDIMENT}" "${z_mod}" "bkcw_scent" "buz_param1" "Derive one app collar's elected set from the dep-info its build left: written beside the collar at a linked worktree and refused until committed, refused without writing anywhere else."

  # BLEACH, the station counterpart of scoop: what the kennel provisions on the
  # station emptied, on the operator's word alone, and laid again by rebed. No
  # door calls it and no road runs it. The letter is its word's own, in
  # capital as the release door's is, for an act whose reach is the whole
  # station rather than one tree.
  buz_enroll "${BKV_BKCW_BLEACH_PEDIMENT}" "${z_mod}" "bkcw_bleach" "buz_param1" "Empties what the kennel keeps on the station for every tree, and this worktree's python environments. Run it deliberately, on your own word: nothing calls it, and rebed lays it all again."

  # BALE AND UNBALE, the hayloft tool's two verbs. Neither is a door of the
  # collar register: each converges the kennel and execs its own mush of the
  # tool's app collar as one step, so no tabtarget nests and the writer's pin
  # holds. Bale's letter is its word's capital, b being taken and B bleach's;
  # unbale's is the u of its word, free in both cases.
  buz_enroll "${BKV_BKCW_BALE_PEDIMENT}"   "${z_mod}" "bkcw_bale"   "buz_param1" "Packs what dispatches have left in their two working folders, dated on or before the day given, into one tar.gz in the folder BURS_HAYLOFT names, removing the originals only once the archive reads back equal to them; a missing, malformed or too recent day is refused, naming the latest day it takes."
  buz_enroll "${BKV_BKCW_UNBALE_PEDIMENT}" "${z_mod}" "bkcw_unbale" "buz_param1" "Lists the archives in the folder BURS_HAYLOFT names, each ready to paste as an argument; given an archive and a folder that is empty or absent, unpacks the archive there."

  # THE NINTH DOOR, contracted at the nesting lope: the derby's set narrowed by
  # selection patterns across every course at once. The letter is f, its word's
  # own, and none of the standing doors wears it.
  # THE TENTH DOOR, the delouse given a door of its own: a build door that
  # writes into a swept yard takes the day's sweep ahead of its build, so the
  # derby after it finds what the build seated. The letter is n, the delouse
  # module's own (bkcn_delouse.rs).
  buz_enroll "${BKV_DELOUSE_PEDIMENT}" "${z_mod}" "bkcw_delouse" "buz_param1" "Sweeps away this tree's build directories where no sweep has run today, and does nothing where one has. A build door calls it first, so that the day's sweep never takes what that build makes."

  buz_enroll "${BKV_FUTURITY_PEDIMENT}" "${z_mod}" "bkcw_futurity" "buz_param1" "Runs only the tests the given patterns match, across every suite this tree's collars declare, and gives one verdict that names each suite it did not launch. Patterns that match nothing are refused."

  # THE KENNELMAN, the one door that stands outside the kennel. The kennel's own
  # suite is a suite collar like any crate's and one day the kennel will launch
  # it, but a kennel that is broken cannot launch the hurdles that would say so -
  # so this runs them through the fence directly, with no kennel door in its
  # path. It is the founding pace's test door and it STAYS. The letter is k, its
  # word's own; the operator kept the word, obscure being admitted for a rare
  # door.
  buz_enroll "${BKV_BKCK_SUITE_PEDIMENT}" "bkck_cli.sh" "bkck_suite" "buz_param1" "Runs this kit's own Hurdles straight through the toolchain fence, with no kennel door anywhere in the path, so a kennel too broken to launch its own suite can still be shown to be broken. An optional argument narrows the run to the Hurdles whose names it matches."

  # THE WHISTLE IS THE ONE DOOR THAT CONVERGES UNASKED, and it is the only one
  # that ever will. Every door the kennel exposes reports and refuses; this one
  # rebuilds, because a launcher that execs a stale binary has lied about
  # everything downstream of it and no report it could print would help. Every
  # door above reaches the kennel THROUGH it, so the converge happens once per
  # invocation wherever the operator entered.
  #
  # BARE NOW. Its door-word argument mode retired with the one-tabtarget-per-door
  # ruling: what it takes is nothing at all, and what it answers is the kennel's
  # own making. A word typed at it anyway is REFUSED and pointed at the door's own
  # tabtarget, rather than dropped - the mode worked yesterday, so an operator
  # reaching for it deserves the forwarding address and not a silence. The letter
  # is w, its word's own.
  buz_enroll "${BKV_BKCW_KENNEL_PEDIMENT}" "${z_mod}" "bkcw_kennel" "buz_param1" "Makes sure a current kennel binary stands before any kennel door is reached, building it only where the source has moved since the binary was made. A tree carrying uncommitted work is refused, and a toolchain that cannot answer its pin sends the caller to Rebed."

  # REBED IS THE ONE DOOR THAT DOWNLOADS A TOOLCHAIN, and the one converge every
  # refusal over an unready station or tree names: the channel's proof and the
  # derby's preflight alike. It lays only what does not answer and performs only
  # what the preflight names, so it is safe at any time, and the release calls it
  # ahead of its builds. It stands in the whistle's module because its toolchain
  # half reads the kennel's pin the same way, before any kennel can be built. The
  # letter is r, its word's own.
  buz_enroll "${BKV_BKCW_REBED_PEDIMENT}" "${z_mod}" "bkcw_rebed" "buz_param1" "Makes a station and a tree ready for the derby in one act, safe at any time: lays every toolchain the kennel requires whose compiler does not answer, rebuilds the kennel, then performs every Heel and strike the Derby would name and fetches, under each lock, every package that lock names."

  readonly ZBKZ_KINDLED=1
}

######################################################################
# Internal sentinel

zbkz_sentinel() {
  test "${ZBKZ_KINDLED:-}" = "1" || buc_die_now "Module bkz not kindled - call zbkz_kindle first"
}

# eof
