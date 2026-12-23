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
# RBW Zipper - Colophon registry for RBW workbench dispatch

set -euo pipefail

# Multiple inclusion guard
test -z "${ZRBZ_SOURCED:-}" || return 0
ZRBZ_SOURCED=1

# The surface forms of the governed words this module speaks. Each sourced file
# carries its own inclusion guard, so a sibling sourcing one costs nothing.
source "${BASH_SOURCE[0]%/*}/../../buk/bub0/bubg_breviary.sh" || buc_die_now "Failed to source bubg_breviary.sh"

# The vessel-mode words this module prints, from rb's generated constants. The
# sourced file carries its own inclusion guard, so a sibling sourcing it costs
# nothing.
source "${BASH_SOURCE[0]%/*}/../rbc0/rbcg_breviary.sh" || buc_die_now "Failed to source rbcg_breviary.sh"

######################################################################
# Colophon registry initialization

zrbz_kindle() {
  test -z "${ZRBZ_KINDLED:-}" || buc_die_now "rbz already kindled"

  # Verify buz zipper is kindled (CLI furnish must kindle buz first)
  zbuz_sentinel

  # Open the RB tome: this zipper's run projects to RBTGEC_ consts (RBZ_ stem)
  # and to the "rbz" context scope. Must precede the first enroll so the run
  # begins at the roll's current head.
  buz_tome_seat "rbz" "RBTGEC_" "RBZ_"

  # Access — credential access probes + the sederunt lifecycle (rbw-a): payor
  # OAuth, federated avowal, mantle don, and the sederunt-lifecycle operator
  # verbs (novate — UPPER: mutates the sederunt; espy — lower: reads the cache
  # alone, the group's read-only member).
  buz_group RBZ__GROUP_ACCESS     "rbw-a"   "Access — Credential access probes + ${RBCG_SEDERUNT_BASE} lifecycle"
  local z_mod="rbg0/rbgv_cli.sh"
  buz_enroll RBZ_CHECK_PAYOR             "rbw-ap"  "${z_mod}" "rbgv_check_payor"           ""        "Check the ${RBCG_PAYOR_BASE} credential reaches Google Cloud (OAuth access probe)"
  buz_enroll RBZ_CHECK_AVOWAL       "rbw-aa"  "${z_mod}" "rbgv_check_avowal"     "param1"  "Check federated access — reuse a live ${RBCG_SEDERUNT_BASE} against the RBRF trust, or refuse naming rbw-aN when none is live (optional arg: required runway seconds)"
  buz_enroll RBZ_CHECK_MANTLE            "rbw-am"  "${z_mod}" "rbgv_check_mantle"          "param1"  "Check ${RBCG_MANTLE_BASE} access as the freehold subject — ${RBCG_AVOW_BASE}, ${RBCG_DON_BASE} the named ${RBCG_MANTLE_BASE} token (rbpa_governor|rbpa_director|rbpa_retriever), reach Artifact Registry, and write the attributed audit entry; or surface the access deficit"
  buz_enroll RBZ_NOVATE_SEDERUNT          "rbw-aN"  "rba0/rbau_cli.sh" "rbau_novate_sederunt"       ""        "${RBCG_SEDERUNT_NOVATE_BASE_LETTRINE} the ${RBCG_SEDERUNT_BASE} — open a fresh full-window ${RBCG_SEDERUNT_BASE}, extinguishing any standing one (the one way to sign in, and the runway gate's named remedy)"
  buz_enroll RBZ_ESPY_SEDERUNT            "rbw-as"  "rba0/rbau_cli.sh" "rbau_espy_sederunt"         ""        "${RBCG_SEDERUNT_ESPY_BASE_LETTRINE} the ${RBCG_SEDERUNT_BASE} — report whether one is live and how much runway remains, from the cache alone (read-only: never opens, never prompts, no network)"

  # Crucible — container runtime (rbw-c)
  buz_group RBZ__GROUP_CRUCIBLE   "rbw-c"   "Crucible — Container runtime"
  z_mod="rbo0/rbob_cli.sh"
  buz_enroll RBZ_CRUCIBLE_CHARGE  "rbw-cC"  "${z_mod}" "rbob_charge"       "imprint"  "${RBCG_CHARGE_BASE_LETTRINE} Crucible (${RBCG_SENTRY_BASE_LETTRINE} + Pentacle + ${RBCG_BOTTLE_BASE_LETTRINE} containers)"
  buz_enroll RBZ_CRUCIBLE_QUENCH  "rbw-cQ"  "${z_mod}" "rbob_quench"       "imprint"  "${RBCG_QUENCH_BASE_LETTRINE} Crucible"
  buz_enroll RBZ_CRUCIBLE_SSH     "rbw-cS"  "${z_mod}" "rbob_ssh"          "imprint"  "Opens a terminal login by ssh into the ${RBCG_BOTTLE_BASE_LETTRINE} Container of a running Crucible, entering through the ${BUBG_STATION_BASE_LETTRINE} port the ${RBCG_NAMEPLATE_BASE_LETTRINE} publishes and passing the ${RBCG_SENTRY_BASE_LETTRINE} Container on the way in, as an outside client would."
  buz_enroll RBZ_CRUCIBLE_HAIL    "rbw-ch"  "${z_mod}" "rbob_hail"         "param1"   "Shell into the ${RBCG_SENTRY_BASE_LETTRINE} container"
  buz_enroll RBZ_CRUCIBLE_RACK    "rbw-cr"  "${z_mod}" "rbob_rack"         "param1"   "Shell into the ${RBCG_BOTTLE_BASE_LETTRINE} container"
  buz_enroll RBZ_CRUCIBLE_SCRY    "rbw-cs"  "${z_mod}" "rbob_scry"         "param1"   "Observe network traffic on Crucible containers"
  buz_enroll RBZ_CRUCIBLE_WRIT    "rbw-cw"  "${z_mod}" "rbob_writ"         "imprint"  "Runs one command inside the ${RBCG_SENTRY_BASE_LETTRINE} Container of a running Crucible, with no terminal, passing it the arguments given and answering with that command's own exit status."
  buz_enroll RBZ_CRUCIBLE_FIAT    "rbw-cf"  "${z_mod}" "rbob_fiat"         "imprint"  "Runs one command inside the Pentacle Container of a running Crucible, with no terminal, passing it the arguments given and answering with that command's own exit status."
  buz_enroll RBZ_CRUCIBLE_BARK    "rbw-cb"  "${z_mod}" "rbob_bark"         "imprint"  "Runs one command inside the ${RBCG_BOTTLE_BASE_LETTRINE} Container of a running Crucible, with no terminal, passing it the arguments given and answering with that command's own exit status."
  buz_enroll RBZ_CRUCIBLE_ACTIVE  "rbw-cic" "${z_mod}" "rbob_charged"      "param1"   "Answers whether the Crucible a ${RBCG_NAMEPLATE_BASE_LETTRINE} names stands ${RBCG_CHARGE_PAST_LETTRINE}, judged by whether its compose project holds running containers: it succeeds when one does and fails quietly when none does, so a script can branch on it."
  buz_enroll RBZ_CRUCIBLE_KLUDGE_BOTTLE "rbw-cKB" "${z_mod}" "rbob_kludge_bottle" "param1" "Performs a ${RBCG_ARK_KLUDGE_BASE_LETTRINE} of the ${RBCG_BOTTLE_BASE} ${RBCG_VESSEL_BASE_LETTRINE} a ${RBCG_NAMEPLATE_BASE_LETTRINE} names, then writes the resulting ${RBCG_HALLMARK_BASE_LETTRINE} into that ${RBCG_NAMEPLATE_BASE_LETTRINE} at once, so a local build reaches the next ${RBCG_CHARGE_BASE_LETTRINE} in one step."
  buz_enroll RBZ_CRUCIBLE_KLUDGE_SENTRY "rbw-cKS" "${z_mod}" "rbob_kludge_sentry" "param1" "Performs a ${RBCG_ARK_KLUDGE_BASE_LETTRINE} of the ${RBCG_SENTRY_BASE} ${RBCG_VESSEL_BASE_LETTRINE} a ${RBCG_NAMEPLATE_BASE_LETTRINE} names, then writes the resulting ${RBCG_HALLMARK_BASE_LETTRINE} into that ${RBCG_NAMEPLATE_BASE_LETTRINE} at once, so a local build reaches the next ${RBCG_CHARGE_BASE_LETTRINE} in one step."

  # Depot — GCP project infrastructure (rbw-d, UPPER=mutates, lower=read)
  buz_group RBZ__GROUP_DEPOT      "rbw-d"   "${RBCG_DEPOT_BASE_LETTRINE} — GCP project infrastructure"
  z_mod="rbg0/rbgp_cli.sh"
  buz_enroll RBZ_LEVY_DEPOT             "rbw-dL"  "${z_mod}" "rbgp_depot_levy"   ""  "Provision GCP ${RBCG_DEPOT_BASE} project"
  buz_enroll RBZ_UNMAKE_DEPOT           "rbw-dU"  "${z_mod}" "rbgp_depot_unmake"  "param1"  "Permanently remove a ${RBCG_DEPOT_BASE} (operator supplies ${RBCG_DEPOT_BASE} project ID)"
  buz_enroll RBZ_LIST_DEPOT             "rbw-dl"  "${z_mod}" "rbgp_depot_list"    ""  "List all active ${RBCG_DEPOT_PLURAL}"
  buz_enroll RBZ_LIST_BILLING_LINKS     "rbw-db"  "${z_mod}" "rbgp_billing_links" ""  "Lists the projects linked to the GCP Billing Account of the ${RBCG_PAYOR_BASE_LETTRINE} Role and counts them, linking and unlinking none."
  buz_enroll RBZ_INFO_DEPOT             "rbw-di"  "${z_mod}" "rbgp_depot_info"    ""  "Checks the egress posture of the live RB ${RBCG_DEPOT_BASE_LETTRINE}: as the ${RBCG_PAYOR_BASE_LETTRINE} Role, it submits a probe to each of the two build worker pools, Tethered and Airgap, and reports whether each answers the two addresses the probe asks as its posture predicts: example.com reached from the Tethered pool and refused from the Airgap one, and Google's storage reached from both."
  buz_enroll RBZ_RECOGNOSCE_DEPOT       "rbw-dr"  "${z_mod}" "rbgp_depot_recognosce"  ""  "${RBCG_DEPOT_RECOGNOSCE_BASE_LETTRINE} a ${RBCG_DEPOT_POSSESSIVE} founding — confirm ${RBCG_MANTLE_BASE} SAs, capability-sets, and AR audit config against live GCP"
  buz_enroll RBZ_ATTRIBUTION_DEPOT      "rbw-da"  "${z_mod}" "rbgp_attribution_trail" ""  "Prints the recent Data-Access audit entries of the RB ${RBCG_DEPOT_BASE_LETTRINE} registry, each naming the ${RBCG_MANTLE_BASE_LETTRINE} service account that acted and the federated ${RBCG_CITIZEN_BASE_LETTRINE} behind it, so an access can be traced to a person."

  # Manor — IdP federation founding (rbw-m). The payor founding trio —
  # affiance / jilt / gird (gird seats a fresh depot's first governor, the one
  # admission the payor wields) — plus instaurate, the ensure-exists manor-setup finisher
  # (workforce pool + terrier bucket; the depot-grain polity folder is founded at
  # depot levy), raze, its pool-destroyer inverse,
  # and escheat, the terrier-hygiene sweep.
  # The M5 colophon regroup later gathers levy/establish into it.
  buz_group RBZ__GROUP_MANOR      "rbw-m"   "${RBCG_MANOR_BASE_LETTRINE} — IdP federation founding"
  z_mod="rbg0/rbgp_cli.sh"
  buz_enroll RBZ_AFFIANCE_MANOR         "rbw-mA"  "${z_mod}" "rbgp_manor_affiance" "param1"  "${RBCG_MANOR_AFFIANCE_BASE_LETTRINE} a ${RBCG_FOEDUS_BASE} to its IdP — seat the named ${RBCG_FOEDUS_POSSESSIVE} provider and attribute mapping under the standing workforce pool (args: ${RBCG_FOEDUS_BASE})"
  buz_enroll RBZ_JILT_MANOR             "rbw-mJ"  "${z_mod}" "rbgp_manor_jilt"     "param1"  "${RBCG_MANOR_JILT_BASE_LETTRINE} one ${RBCG_FOEDUS_BASE} — delete the named ${RBCG_FOEDUS_POSSESSIVE} provider from the ${RBCG_MANOR_POSSESSIVE} standing workforce pool (the pool stands; args: ${RBCG_FOEDUS_BASE})"
  # instaurate is the ensure-exists manor-setup finisher: idempotently founds the one
  # workforce pool (list-and-match drift guard) and the terrier bucket. The depot-grain
  # polity folder + grain IAM are founded at depot levy, not here. The inverse of raze;
  # ships to consumers (not withheld).
  buz_enroll RBZ_INSTAURATE_MANOR            "rbw-mI"  "${z_mod}" "rbgp_manor_instaurate"    ""  "${RBCG_MANOR_INSTAURATE_BASE_LETTRINE} the ${RBCG_MANOR_BASE} — idempotently ensure ${RBCG_PAYOR_BASE}-project APIs, billing linkage, the workforce pool, and ${RBCG_TERRIER_BASE} bucket (post-${RBCG_PAYOR_BASE}-guide ${RBCG_MANOR_BASE}-setup finisher)"
  # raze force-deletes the whole pool — the deliberate destroyer, distinct from
  # jilt's provider-level break. It ships, and is never one keystroke: the
  # operator types the pool's id to confirm, and only a pool Recipe Bottle
  # founded is deleted.
  buz_enroll RBZ_RAZE_MANOR             "rbw-mR"  "${z_mod}" "rbgp_manor_raze"     ""  "${RBCG_MANOR_RAZE_BASE_LETTRINE} the ${RBCG_MANOR_BASE} — force-delete its workforce pool and every provider under it (confirm by typing the pool's id)"
  # escheat is the manor-hygiene sweep of the terrier: plan-then-confirm
  # strike of orphaned polity slices and dead-schema strays; the mutating sibling
  # of the pure read rehearse. Ships to consumers (idempotent, confirm-gated).
  buz_enroll RBZ_ESCHEAT_MANOR          "rbw-mE"  "${z_mod}" "rbgp_manor_escheat"  ""  "${RBCG_MANOR_ESCHEAT_BASE_LETTRINE} the ${RBCG_TERRIER_BASE} — sweep orphaned polity slices and dead-schema strays from the ${RBCG_MANOR_BASE} ${RBCG_TERRIER_BASE} (plan-then-confirm ${RBCG_PAYOR_BASE} hygiene)"
  # gird keeps its _POLITY demesne stem (it admits a governor to the polity);
  # only its colophon homes here in the payor founding family. Do not rename
  # the constant to match the group — the demesne, not the colophon, names it.
  buz_enroll RBZ_GIRD_POLITY            "rbw-mG"  "${z_mod}" "rbgp_gird"           "param1"  "${RBCG_GOVERNOR_GIRD_BASE_LETTRINE} the first ${RBCG_GOVERNOR_BASE} — ${RBCG_PAYOR_BASE} seats a ${RBCG_CITIZEN_BASE} as this ${RBCG_DEPOT_POSSESSIVE} founding ${RBCG_GOVERNOR_BASE} (args: subject)"

  # Polity — federation admission (rbw-p, UPPER=mutates, lower=read). The
  # operator-facing admission verbs over the manor terrier + mantle IAM, all
  # governor-wielded: the mutating three (brevet/unseat/attaint) plus rehearse,
  # a manor-wide read. (Gird, the payor-wielded first-governor founding, homes
  # in the rbw-m manor trio.)
  buz_group RBZ__GROUP_POLITY     "rbw-p"   "Polity — federation admission"
  z_mod="rbg0/rbgp_cli.sh"
  buz_enroll RBZ_BREVET_POLITY          "rbw-pB"  "${z_mod}" "rbgp_brevet"   "param1"  "${RBCG_CITIZEN_BREVET_BASE_LETTRINE} a ${RBCG_CITIZEN_BASE} onto a ${RBCG_MANTLE_BASE} in this ${RBCG_DEPOT_BASE} (${RBCG_GOVERNOR_BASE}-wielded admission; args: subject ${RBCG_MANTLE_BASE})"
  buz_enroll RBZ_UNSEAT_POLITY          "rbw-pU"  "${z_mod}" "rbgp_unseat"   "param1"  "${RBCG_CITIZEN_UNSEAT_BASE_LETTRINE} a ${RBCG_CITIZEN_BASE} from one ${RBCG_MANTLE_BASE} (suspension, not erasure; args: subject ${RBCG_MANTLE_BASE})"
  buz_enroll RBZ_ATTAINT_POLITY         "rbw-pA"  "${z_mod}" "rbgp_attaint"  "param1"  "${RBCG_CITIZEN_ATTAINT_BASE_LETTRINE} a ${RBCG_CITIZEN_BASE} — whole-person expulsion from this ${RBCG_DEPOT_BASE} (args: subject)"
  buz_enroll RBZ_REHEARSE_POLITY        "rbw-pr"  "${z_mod}" "rbgp_rehearse" ""        "${RBCG_TERRIER_REHEARSE_BASE_LETTRINE} the ${RBCG_MANOR_BASE} ${RBCG_TERRIER_BASE} — recount every muniment, ${RBCG_MANOR_BASE}-wide (read-only)"

  # Foedus — test-bed cardinality verbs (rbw-j, UPPER=mutates critical state,
  # lower=read-only). The switch-and-check toothings over the moorings foedera
  # library on a STANDING foedus; founding/dissolving stay the Manor verbs.
  buz_group RBZ__GROUP_FOEDUS     "rbw-j"   "${RBCG_FOEDUS_BASE_LETTRINE} — test-bed selection and health"
  z_mod="rbo0/rbof_cli.sh"
  buz_enroll RBZ_INSTATE_FOEDUS         "rbw-jI"  "${z_mod}" "rbof_instate"  "param1"  "${RBCG_FOEDUS_INSTATE_BASE_LETTRINE} a standing ${RBCG_FOEDUS_BASE} as active — re-point the RBRR_ACTIVE_FOEDUS selector in rbrr.env (atomic, uncommitted; operator commits)"
  buz_enroll RBZ_DESCRY_FOEDUS          "rbw-jd"  "${z_mod}" "rbof_descry"   "param1"  "${RBCG_FOEDUS_DESCRY_BASE_LETTRINE} a standing ${RBCG_FOEDUS_BASE} — read its provider's presence under the ${RBCG_MANOR_BASE} pool (healthy, or a named deficit; read-only)"
  buz_enroll RBZ_CANVASS_FOEDUS         "rbw-jc"  "${z_mod}" "rbof_canvass"  ""        "${RBCG_FOEDUS_CANVASS_BASE_LETTRINE} the ${RBCG_MANOR_POSSESSIVE} ${RBCG_FOEDUS_PLURAL} — enumerate every provider under the one workforce pool, emitting per-${RBCG_FOEDUS_BASE} fact files and marking the regime-selected one (read-only)"

  # Facility — synthetic-federation test-bed lifecycle (rbw-q, test-only utilities;
  # UPPER second-letter=mutates cloud/critical state). The Keycloak orchestrator is
  # one coherent module composing charge/affiance and jilt/quench through their
  # tabtargets — it never reimplements the composed verbs.
  buz_group RBZ__GROUP_FACILITY   "rbw-q"   "Facility — synthetic-federation test-bed lifecycle"
  z_mod="rbx0/rbxk_cli.sh"
  buz_enroll RBZ_SETUP_KEYCLOAK         "rbw-qjK" "${z_mod}" "rbxk_setup"    ""        "Stands up the Keycloak facility that exercises federation without a real identity provider: it brings up the fdkyclk Crucible, writes the facility's short-lived signing keys into the local RBRF Regime, which is never committed, and seats the rbef_keycloak ${RBCG_FOEDUS_BASE_LETTRINE} through ${RBCG_MANOR_AFFIANCE_BASE_LETTRINE}, so it changes cloud state."
  buz_enroll RBZ_TEARDOWN_KEYCLOAK      "rbw-qjQ" "${z_mod}" "rbxk_teardown" ""        "Takes the Keycloak facility down again: ${RBCG_MANOR_JILT_BASE_LETTRINE} removes the rbef_keycloak ${RBCG_FOEDUS_BASE_LETTRINE}, then the fdkyclk Crucible is brought down. Run where nothing stands, it does no harm."

  # Lode — fetched-side universal capture (rbw-l, UPPER=mutates GAR/cost, lower=read-only)
  buz_group RBZ__GROUP_LODE       "rbw-l"   "${RBCG_LODE_BASE_LETTRINE} — Fetched-side universal capture"
  z_mod="rbl0/rbld0_cli.sh"
  buz_enroll RBZ_ENSCONCE_BOLE          "rbw-lE"  "${z_mod}" "rbldb_ensconce"      "param1"  "${RBCG_LODE_ENSCONCE_BASE_LETTRINE} an upstream base image into a ${RBCG_LODE_BASE_LETTRINE} (capture)"
  buz_enroll RBZ_CONCLAVE_RELIQUARY     "rbw-lC"  "${z_mod}" "rbldr_conclave"      ""        "${RBCG_LODE_CONCLAVE_BASE_LETTRINE} the build-tool cohort into one ${RBCG_LODE_BASE_LETTRINE} (capture)"
  buz_enroll RBZ_UNDERPIN_WSL           "rbw-lU"  "${z_mod}" "rbldw_underpin"      "param1"  "${RBCG_LODE_UNDERPIN_BASE_LETTRINE} a vendor WSL rootfs into a ${RBCG_LODE_BASE_LETTRINE} (capture; args: release point)"
  buz_enroll RBZ_IMMURE_PODVM           "rbw-lI"  "${z_mod}" "rbldv_immure"        "param1"  "${RBCG_LODE_IMMURE_BASE_LETTRINE} podman-machine disk leaves of one quay family into a ${RBCG_LODE_BASE_LETTRINE} (capture; args: family version)"
  buz_enroll RBZ_DIVINE_LODES           "rbw-ld"  "${z_mod}" "rbldl_divine"        ""        "${RBCG_LODE_DIVINE_BASE_LETTRINE} ${RBCG_LODE_PLURAL_LETTRINE} — enumerate every ${RBCG_LODE_BASE_LETTRINE} by touchmark (read-only)"
  buz_enroll RBZ_AUGUR_LODE             "rbw-la"  "${z_mod}" "rbldl_augur"         "param1"  "${RBCG_LODE_AUGUR_BASE_LETTRINE} a ${RBCG_LODE_BASE_LETTRINE} — inspect member tags and decode its rbi_vouch envelope (read-only)"
  buz_enroll RBZ_PRESAGE_IMMURE         "rbw-lp"  "${z_mod}" "rbldv_presage"       "param1"  "Shows what an ${RBCG_LODE_IMMURE_BASE_LETTRINE} would capture for one quay family, and optionally one version of it, without capturing anything: the disk leaves it would select and where each one comes from."
  buz_enroll RBZ_BANISH_LODE            "rbw-lB"  "${z_mod}" "rbldl_banish"        "param1"  "${RBCG_LODE_BANISH_BASE_LETTRINE} a ${RBCG_LODE_BASE_LETTRINE} — delete the whole rbi_ld/<touchmark> package"

  # Guide — human-directed procedures (rbw-g)
  buz_group RBZ__GROUP_GUIDE      "rbw-g"   "Guide — Human-directed procedures"
  z_mod="rbg0/rbgp_cli.sh"
  buz_enroll RBZ_PAYOR_INSTALL          "rbw-gPI" "${z_mod}" "rbgp_install"   "param1"  "Ingest ${RBCG_PAYOR_BASE} OAuth credentials from the downloaded client secret JSON"
  z_mod="rbh0/rbhp0_cli.sh"
  buz_enroll RBZ_PAYOR_ORGANIZATION     "rbw-gPO" "${z_mod}" "rbhpo_organization"    ""  "Guided GCP organization founding — Cloud Identity signup + DNS domain verification yielding RBRW_ORG_ID"
  buz_enroll RBZ_PAYOR_ESTABLISH        "rbw-gPE" "${z_mod}" "rbhpe_establish"       ""  "Guided ${RBCG_MANOR_BASE_LETTRINE} establishment — GCP project + OAuth consent screen"
  buz_enroll RBZ_QUOTA_BUILD            "rbw-gPQ" "${z_mod}" "rbhpq_quota_build"     ""  "Display Cloud Build capacity review procedure"
  buz_enroll RBZ_FEDERATION_ENTRA       "rbw-gPF" "${z_mod}" "rbhpf_federation_entra" ""  "Guided Entra federation setup — IdP-console app registration yielding the ${RBCG_FOEDUS_BASE} core values"
  # Onboarding — handbook tracks (rbw-o terminal + rbw-O* family, see ₣A6 paddock)
  buz_group RBZ__GROUP_ONBOARDING "rbw-o"   "Onboarding — Handbook restart"
  z_mod="rbh0/rbho0_cli.sh"
  buz_enroll RBZ_ONBOARD_START_HERE    "rbw-o"   "${z_mod}" "rbhosh_start_here"            ""  "The way into the onboarding handbooks: it probes what this ${BUBG_STATION_BASE} already has in place and offers a menu of the tracks, marking where a newcomer should begin."
  buz_enroll RBZ_ONBOARD_CRASH_COURSE  "rbw-Occ" "${z_mod}" "rbhocc_crash_course"          ""  "The track every other one assumes: how ${BUBG_TABTARGET_PLURAL} are named and run, what a regime is and where its files live, and how to read a failure the tools report."
  buz_enroll RBZ_ONBOARD_FIRST_CRUCIBLE "rbw-Ofc" "${z_mod}" "rbhofc_first_crucible"       ""  "Walks a newcomer through a first Crucible built from local images alone: a ${RBCG_ARK_KLUDGE_BASE_LETTRINE} of each image, a ${RBCG_CHARGE_BASE_LETTRINE}, a login into the ${RBCG_BOTTLE_BASE_LETTRINE} Container, and a look at the containment the ${RBCG_SENTRY_BASE_LETTRINE} Container enforces."
  buz_enroll RBZ_ONBOARD_TADMOR_SECURITY "rbw-Ots" "${z_mod}" "rbhots_tadmor_security"     ""  "Shows the containment holding under attack: it brings up the tadmor Crucible and runs the Ifrit suite against it, explaining what each result means."
  buz_enroll RBZ_ONBOARD_DIR_FIRST_BUILD "rbw-Odf" "${z_mod}" "rbhodf_director_first_build" "" "A first cloud build at the ${RBCG_DIRECTOR_BASE_LETTRINE} Role tier: a ${RBCG_LODE_CONCLAVE_BASE_LETTRINE} of the build tools, an ${RBCG_LODE_ENSCONCE_BASE_LETTRINE} of the image's upstream base and a ${RBCG_DIRECTOR_FEOFF_BASE_LETTRINE} that elects it into the ${RBCG_VESSEL_POSSESSIVE} anchor, committed before the build, a ${RBCG_ARK_CONJURE_BASE_LETTRINE} of the image, a look at what the build recorded, a ${RBCG_ARK_SUMMON_BASE_LETTRINE} of the image to the ${BUBG_STATION_BASE_LETTRINE}, and finally the ${RBCG_ARK_ABJURE_BASE_LETTRINE} that removes it again."
  buz_enroll RBZ_ONBOARD_DIR_AIRGAP     "rbw-Oda" "${z_mod}" "rbhoda_director_airgap"      ""  "Builds an image on the Airgap pool from inputs held in the ${RBCG_DEPOT_BASE}: an ${RBCG_LODE_ENSCONCE_BASE_LETTRINE} of its upstream base and a ${RBCG_DIRECTOR_FEOFF_BASE_LETTRINE} that elects it into the toolchain's anchor, committed before the build, a ${RBCG_ARK_CONJURE_BASE_LETTRINE} of that toolchain and then of the airgapped image above it, a ${RBCG_ARK_KLUDGE_BASE_LETTRINE} of the moriah ${RBCG_SENTRY_BASE_LETTRINE}, a teaching shortcut, and a ${RBCG_CHARGE_BASE_LETTRINE} of the moriah Crucible, and a comparison of what the two builds recorded."
  buz_enroll RBZ_ONBOARD_DIR_ANNEX      "rbw-Odb" "${z_mod}" "rbhodb_director_annex"       ""  "Pins an upstream image by its digest rather than building it, and brings up the pluml Crucible, whose images mix the build modes."
  buz_enroll RBZ_ONBOARD_DIR_GRAFT      "rbw-Odg" "${z_mod}" "rbhodg_director_graft"       ""  "${RBCG_ARK_GRAFT_BASE_LETTRINE} Cloud Build — push locally-built image, inspect ${RBCG_ARK_GRAFT_PAST_VERSAL} ${RBCG_ARK_VOUCH_BASE_LETTRINE} verdict"
  buz_enroll RBZ_ONBOARD_PAYOR_HB      "rbw-Op"  "${z_mod}" "rbhopw_payor_handbook"       ""  "The ${RBCG_PAYOR_BASE_LETTRINE} Role track: establishing the ${RBCG_MANOR_BASE_LETTRINE} that pays for everything, and provisioning the first RB ${RBCG_DEPOT_BASE_LETTRINE} beneath it."

  # Foundry — registry artifact lifecycle (rbw-f, UPPER=mutates GAR, lower=read/local)
  buz_group RBZ__GROUP_FOUNDRY    "rbw-f"   "Foundry — Registry artifact lifecycle"
  z_mod="rbf0/rbfd0_cli.sh"
  buz_enroll RBZ_ORDAIN_HALLMARK        "rbw-fO"  "${z_mod}" "rbfdo_ordain"          "param1"  "${RBCG_ARK_ORDAIN_BASE_LETTRINE} ${RBCG_HALLMARK_BASE}: ${RBCG_ARK_CONJURE_BASE}, ${RBCG_VESSEL_MODE_ANNEX_BASE}, or ${RBCG_ARK_GRAFT_BASE} based on ${RBCG_VESSEL_BASE} mode"
  buz_enroll RBZ_KLUDGE_VESSEL          "rbw-fk"  "rbf0/rbfk_cli.sh" "rbfk_kludge"       "param1"  "${RBCG_ARK_KLUDGE_BASE_LETTRINE} a ${RBCG_VESSEL_BASE} image locally for development"
  z_mod="rbf0/rbfl0_cli.sh"
  buz_enroll RBZ_ABJURE_HALLMARK        "rbw-fA"  "${z_mod}" "rbfld_abjure"          "param1"  "${RBCG_ARK_ABJURE_BASE_LETTRINE} a ${RBCG_HALLMARK_BASE} (delete artifacts from GAR)"
  buz_enroll RBZ_TALLY_HALLMARKS        "rbw-ft"  "${z_mod}" "rbfln_tally"           ""  "${RBCG_HALLMARK_TALLY_BASE_LETTRINE} ${RBCG_HALLMARK_PLURAL} by health state"
  z_mod="rbf0/rbfv0_cli.sh"
  buz_enroll RBZ_VOUCH_HALLMARKS        "rbw-fV"  "${z_mod}" "rbfvb_batch_vouch"     ""  "Mode-aware ${RBCG_ARK_VOUCH_BASE}: SLSA (${RBCG_ARK_CONJURE_BASE}), digest-pin (${RBCG_VESSEL_MODE_ANNEX_BASE}), ${RBCG_ARK_GRAFT_PAST_VERSAL} (${RBCG_ARK_GRAFT_BASE})"
  z_mod="rbf0/rbfr_cli.sh"
  buz_enroll RBZ_SUMMON_HALLMARK        "rbw-fs"  "${z_mod}" "rbfr_summon"          "param1"  "${RBCG_ARK_SUMMON_BASE_LETTRINE} ${RBCG_ARK_VOUCH_PAST} ${RBCG_HALLMARK_BASE} image locally"
  z_mod="rbf0/rbfc0_cli.sh"
  buz_enroll RBZ_PLUMB_FULL             "rbw-fpf" "${z_mod}" "rbfcp_plumb_full"      "param1"  "Full provenance display (SBOM, build info, Dockerfile)"
  buz_enroll RBZ_PLUMB_COMPACT          "rbw-fpc" "${z_mod}" "rbfcp_plumb_compact"   "param1"  "Compact provenance summary"
  z_mod="rbf0/rbfh_cli.sh"
  buz_enroll RBZ_HYGIENE_CHECK_DOCKERFILE "rbw-fhc" "${z_mod}" "rbfh_check"         "param1"  "Checks one Dockerfile, named by its path, against the FROM-line contract of rbfh_dockerfile_check, and fails where it does not hold."
  buz_enroll RBZ_HYGIENE_CHECK_VESSEL   "rbw-fhv" "${z_mod}" "rbfh_check_vessel"    "param1"  "Check a ${RBCG_VESSEL_POSSESSIVE} ${RBCG_ARK_CONJURE_BASE} Dockerfile against the FROM-line hygiene contract"

  # Ifrit — attack binary (rbw-I)
  buz_group RBZ__GROUP_IFRIT      "rbw-I"   "Ifrit — Attack binary"
  z_mod="rbo0/rbob_cli.sh"
  buz_enroll RBZ_BOTTLE_SORTIE  "rbw-Is"  "${z_mod}" "rbob_ifrit_sortie"  "imprint"  "Runs the Ifrit adjutant inside the ${RBCG_BOTTLE_BASE_LETTRINE} Container of a running Crucible, handing it the arguments it is given, so each ${RBCG_SORTIE_BASE_LETTRINE} on the roster is mounted against the ${RBCG_SENTRY_BASE_LETTRINE} Container from inside. It answers with the adjutant's own exit status."

  # Image — container image operations (rbw-i, UPPER=mutates, lower=read)
  #
  # Primary layer: the type-blind, path-polymorphic raw trio on bare verb
  # letters — il (list, narrow by raw GAR path), iw (wrest any ref), iJ
  # (jettison a tag/version below package grain). These act on ANY rbi_*
  # namespace; whole-package delete stays with the semantic verbs (banish/
  # abjure). The bare verb letters il/iw/iJ are the FINAL-FORM colophons; iw
  # and iJ deliberately violate terminal exclusivity while their per-domain
  # children survive — a transitional state, resolved when the children retire.
  #
  # Surviving per-domain variants (retire at the made-side retrofit):
  # hallmarks (h) only. Their verbs: rekon (member-list), audit
  # (catalog-list), wrest (pull), Jettison (delete).
  buz_group RBZ__GROUP_IMAGE      "rbw-i"   "Image — Container image operations"
  z_mod="rbf0/rbfl0_cli.sh"
  buz_enroll RBZ_LIST_IMAGES            "rbw-il"  "${z_mod}" "rbfln_list"                  "param1"  "Lists what the Artifact Registry holds by raw path, as the ${RBCG_DIRECTOR_BASE_LETTRINE} Role: with no path, the top namespaces; with a prefix, its children; with a whole package, its tags and versions. It assumes no kind of content, so leftovers and legacy paths read as readily as current ones, and it refuses an image reference, which rbflw_wrest and rbfld_jettison take instead."
  buz_enroll RBZ_WREST_IMAGE            "rbw-iw"  "${z_mod}" "rbflw_wrest"                 "param1"  "Wrest any image from registry by raw ref (path-polymorphic)"
  buz_enroll RBZ_JETTISON_IMAGE         "rbw-iJ"  "${z_mod}" "rbfld_jettison"             "param1"  "Jettison any image tag/version from registry by raw ref (path-polymorphic)"
  buz_enroll RBZ_REKON_HALLMARK         "rbw-irh" "${z_mod}" "rbfln_rekon_hallmark"        "param1"  "List ${RBCG_ARK_BASE} basenames present under a ${RBCG_HALLMARK_POSSESSIVE} GAR subtree"
  buz_enroll RBZ_AUDIT_HALLMARKS        "rbw-iah" "${z_mod}" "rbfln_audit_hallmarks"       ""  "Audit ${RBCG_HALLMARK_PLURAL} — list all ${RBCG_HALLMARK_BASE} identifiers"
  buz_enroll RBZ_WREST_HALLMARK_IMAGE   "rbw-iwh" "${z_mod}" "rbflw_wrest"                 "param1"  "Wrest a ${RBCG_HALLMARK_BASE} image from registry"
  buz_enroll RBZ_JETTISON_HALLMARK_IMAGE  "rbw-iJh" "${z_mod}" "rbfld_jettison"            "param1"  "Jettison a ${RBCG_HALLMARK_BASE} image tag from registry"

  # Marshal — lifecycle (rbw-M)
  buz_group RBZ__GROUP_MARSHAL    "rbw-M"   "Marshal — Lifecycle"
  buz_enroll RBZ_MARSHAL_ZERO           "rbw-MZ"  "rbl0/rblm_cli.sh" "rblm_zero"      "param1"  "Returns this tree's regimes to their blank template, the starting state the release qualification ladder expects. It takes the intended tree's directory name and refuses, before asking for any confirmation, wherever that is not the tree it runs in; it leaves the ${RBCG_PAYOR_BASE_LETTRINE} Role identity standing."
  buz_enroll RBZ_MARSHAL_FEIGN          "rbw-MF"  "rbl0/rblm_cli.sh" "rblm_feign"     ""  "Writes visibly false stand-ins over the site fields a lustrated tree left blank, on the probe branch only, so the candidate can validate and run its own tests from a consumer's seat. Every value is invented, never borrowed from a live ${BUBG_STATION_BASE}."

  # Nameplate — cross-nameplate operations (rbw-n)
  buz_group RBZ__GROUP_NAMEPLATE  "rbw-n"   "${RBCG_NAMEPLATE_BASE_LETTRINE} — Cross-${RBCG_NAMEPLATE_BASE} operations"
  z_mod="rbr0/rbrn_cli.sh"
  buz_enroll RBZ_LIST_NAMEPLATES        "rbw-rnl" "${z_mod}" "rbrn_list"    ""  "List all ${RBCG_NAMEPLATE_PLURAL}"
  buz_enroll RBZ_SURVEY_NAMEPLATES      "rbw-ni"  "${z_mod}" "rbrn_survey"  ""  "Survey ${RBCG_NAMEPLATE_BASE} status"
  buz_enroll RBZ_AUDIT_NAMEPLATES       "rbw-nv"  "${z_mod}" "rbrn_audit"   ""  "Validate all ${RBCG_NAMEPLATE_PLURAL}"
  buz_enroll RBZ_MITRE_HALLMARK         "rbw-nm"  "${z_mod}" "rbrn_mitre"   "param1"  "${RBCG_NAMEPLATE_MITRE_BASE_LETTRINE} a freshly-built ${RBCG_HALLMARK_BASE} into a ${RBCG_NAMEPLATE_POSSESSIVE} RBRN_*_HALLMARK (express-or-chain; args: field ${RBCG_BOTTLE_BASE}|${RBCG_SENTRY_BASE} [${RBCG_HALLMARK_BASE}])"

  # Regime — config files (rbw-r)
  buz_group RBZ__GROUP_REGIME     "rbw-r"   "Regime — Config files"
  z_mod="rbr0/rbrn_cli.sh"
  buz_enroll RBZ_RENDER_NAMEPLATE       "rbw-rnr" "${z_mod}" "rbrn_render"    "param1"  "The RBK Render of one ${RBCG_NAMEPLATE_BASE_LETTRINE}, named by its Moniker: validates its RBRN Regime first, refusing a file that fails as its RBK Validate refuses it, then displays every field."
  buz_enroll RBZ_VALIDATE_NAMEPLATE     "rbw-rnv" "${z_mod}" "rbrn_validate"  "param1"  "The RBK Validate of one ${RBCG_NAMEPLATE_BASE_LETTRINE}, named by its Moniker: checks every field of its RBRN Regime against its declared type and constraints, and fails where one does not hold."
  z_mod="rbr0/rbrv_cli.sh"
  buz_enroll RBZ_LIST_VESSELS           "rbw-rvl" "${z_mod}" "rbrv_list"      ""        "List available ${RBCG_VESSEL_BASE} sigils"
  buz_enroll RBZ_RENDER_VESSEL          "rbw-rvr" "${z_mod}" "rbrv_render"    "param1"  "The RBK Render of one ${RBCG_VESSEL_BASE_LETTRINE}, named by its sigil: validates its RBRV Regime first, refusing a file that fails as its RBK Validate refuses it, then displays every field."
  buz_enroll RBZ_VALIDATE_VESSEL        "rbw-rvv" "${z_mod}" "rbrv_validate"  "param1"  "The RBK Validate of one ${RBCG_VESSEL_BASE_LETTRINE}, named by its sigil: checks every field of its RBRV Regime against its declared type and constraints, and fails where one does not hold."
  z_mod="rbf0/rbfl0_cli.sh"
  buz_enroll RBZ_YOKE_RELIQUARY         "rbw-rvy" "${z_mod}" "rbfly_yoke"      "param1"  "${RBCG_DIRECTOR_YOKE_BASE_LETTRINE} a reliquary touchmark into every ${RBCG_VESSEL_POSSESSIVE} rbrv.env (wildcard fan-out)"
  buz_enroll RBZ_ANOINT_GRAFT           "rbw-rva" "${z_mod}" "rbfla_anoint"    "param1"  "${RBCG_DIRECTOR_ANOINT_BASE_LETTRINE} a ${RBCG_ARK_GRAFT_BASE} ${RBCG_VESSEL_BASE} with the previous build's ${RBCG_HALLMARK_BASE} (rewrites RBRV_GRAFT_IMAGE from chained facts)"
  buz_enroll RBZ_FEOFF_BOLE             "rbw-rvf" "${z_mod}" "rbflf_feoff"     "param1"  "${RBCG_DIRECTOR_FEOFF_BASE_LETTRINE} a ${RBCG_ARK_CONJURE_BASE} ${RBCG_VESSEL_BASE} - elect its base anchor from a bole ${RBCG_LODE_BASE_LETTRINE} touchmark (express-or-chain)"
  z_mod="rbr0/rbrr_cli.sh"
  buz_enroll RBZ_RENDER_REPO            "rbw-rrr" "${z_mod}" "rbrr_render"    ""  "The RBK Render of the RBRR Regime: validates first, refusing a file that fails as its RBK Validate refuses it, then displays every field as the repository holds it."
  buz_enroll RBZ_VALIDATE_REPO          "rbw-rrv" "${z_mod}" "rbrr_validate"  ""  "The RBK Validate of the RBRR Regime: checks every field against its declared type and constraints, and fails where one does not hold."
  z_mod="rbf0/rbfl0_cli.sh"
  buz_enroll RBZ_SEISE_SUBSTRATE        "rbw-rrs" "${z_mod}" "rbfls_seise"     "param1"  "${RBCG_DIRECTOR_SEISE_BASE_LETTRINE} the repo substrate reliquary - elect the reliquary the ${RBCG_VESSEL_BASE}-less substrate captures (${RBCG_LODE_UNDERPIN_BASE}, ${RBCG_LODE_IMMURE_BASE}) resolve tools from (express-or-chain)"
  z_mod="rbr0/rbrd_cli.sh"
  buz_enroll RBZ_RENDER_DEPOT           "rbw-rdr" "${z_mod}" "rbrd_render"    ""        "The RBK Render of the RBRD Regime: validates first, refusing a file that fails as its RBK Validate refuses it, then displays every field as the repository holds it."
  buz_enroll RBZ_VALIDATE_DEPOT         "rbw-rdv" "${z_mod}" "rbrd_validate"  ""        "The RBK Validate of the RBRD Regime: checks every field against its declared type and constraints, and fails where one does not hold."
  # The tripwire pair dispatches into the payor module — the standalone
  # absent-tripwire recovery self-authenticates as Payor (see rbgp_payor.sh),
  # so rbrd_cli.sh stays a pure local regime CLI.
  z_mod="rbg0/rbgp_cli.sh"
  buz_enroll RBZ_INCUSE_DEPOT           "rbw-rdi" "${z_mod}" "rbgp_incuse"             ""  "Writes the RBRD Tripwire image into the registry on its own, the recovery for a RB ${RBCG_DEPOT_BASE_LETTRINE} whose tripwire is missing; it authenticates as the ${RBCG_PAYOR_BASE_LETTRINE} Role itself, needing no credential in hand."
  buz_enroll RBZ_COLLATE_DEPOT          "rbw-rdc" "${z_mod}" "rbgp_collate"            ""  "Collate local rbrd.env against the incused tripwire standalone (self-authenticates as ${RBCG_PAYOR_BASE_LETTRINE})"
  z_mod="rbr0/rbrp_cli.sh"
  buz_enroll RBZ_RENDER_PAYOR           "rbw-rpr" "${z_mod}" "rbrp_render"    ""  "The RBK Render of the RBRP Regime: validates first, refusing a file that fails as its RBK Validate refuses it, then displays every field as the repository holds it."
  buz_enroll RBZ_VALIDATE_PAYOR         "rbw-rpv" "${z_mod}" "rbrp_validate"  ""  "The RBK Validate of the RBRP Regime: checks every field against its declared type and constraints, and fails where one does not hold."
  z_mod="rbr0/rbrf_cli.sh"
  buz_enroll RBZ_RENDER_FEDERATION      "rbw-rfr" "${z_mod}" "rbrf_render"    ""  "The RBK Render of the RBRF Regime of the active ${RBCG_FOEDUS_BASE_LETTRINE}: validates first, refusing a file that fails as its RBK Validate refuses it, then displays every field as the repository holds it."
  buz_enroll RBZ_VALIDATE_FEDERATION    "rbw-rfv" "${z_mod}" "rbrf_validate"  ""  "The RBK Validate of the RBRF Regime of the active ${RBCG_FOEDUS_BASE_LETTRINE}: checks every field against its declared type and constraints, and fails where one does not hold."
  z_mod="rbr0/rbrw_cli.sh"
  buz_enroll RBZ_RENDER_WORKFORCE       "rbw-rwr" "${z_mod}" "rbrw_render"    ""  "The RBK Render of the RBRW Regime: validates first, refusing a file that fails as its RBK Validate refuses it, then displays every field as the repository holds it."
  buz_enroll RBZ_VALIDATE_WORKFORCE     "rbw-rwv" "${z_mod}" "rbrw_validate"  ""  "The RBK Validate of the RBRW Regime: checks every field against its declared type and constraints, and fails where one does not hold."
  z_mod="rbr0/rbro_cli.sh"
  buz_enroll RBZ_RENDER_OAUTH           "rbw-ror" "${z_mod}" "rbro_render"    ""  "The RBK Render of the RBRO Regime: validates first, refusing a file that fails as its RBK Validate refuses it, then displays every field as the ${BUBG_STATION_BASE} holds it."
  buz_enroll RBZ_VALIDATE_OAUTH         "rbw-rov" "${z_mod}" "rbro_validate"  ""  "The RBK Validate of the RBRO Regime: checks every field against its declared type and constraints, and fails where one does not hold."

  # Theurge — test infrastructure (rbw-t). One pipeline: the theurge engine
  # (build/test/run/suite/single) dispatches through rbw_workbench like every
  # other rbw command — no second workbench. Suites fold the former
  # tP/tS/tT into rbw-ts imprints (gauntlet/skirmish/siege).
  buz_group RBZ__GROUP_THEURGE    "rbw-t"   "Theurge — Test infrastructure"
  z_mod="rbt0/rbte_cli.sh"
  # Build/Test carry the imprint channel solely to forward the caller's
  # args ("$@"); the 2-segment filename leaves BURD_TOKEN_3 empty, so no folio
  # is consumed. (Empty channel would drop the args; param1 would eat the first.)
  buz_enroll RBZ_THEURGE_BUILD    "rbw-tb"  "${z_mod}" "rbte_build"   "imprint"  "Builds the Theurge crate, first regenerating the files derived from the door registry, so the test engine every other door here runs is current."
  buz_enroll RBZ_THEURGE_TEST     "rbw-tt"  "${z_mod}" "rbte_test"    "imprint"  "Runs the unit tests of the Theurge crate itself, the engine's own checks, which need no container runtime and no cloud credential."
  buz_enroll RBZ_THEURGE_LINT     "rbw-tm"  "${z_mod}" "rbte_lint"    ""         "Lints the test engine's crate with every lint held to a warning, refusing only on a call the repository's lint list bars."
  buz_enroll RBZ_THEURGE_CLEAN    "rbw-tx"  "${z_mod}" "rbte_clean"   ""         "Removes the test engine's build output, so the next door that builds starts from nothing."
  buz_enroll RBZ_THEURGE_FORMAT_CHECK "rbw-tk" "${z_mod}" "rbte_format_check" "" "Checks every crate this repository tracks against rustfmt, changing nothing."
  buz_enroll RBZ_THEURGE_FORMAT   "rbw-tK"  "${z_mod}" "rbte_format"  ""         "Formats every crate this repository tracks in place under rustfmt, refusing an uncommitted tree."
  buz_enroll RBZ_THEURGE_SUITE    "rbw-ts"  "${z_mod}" "rbte_suite"   "imprint"  "Runs one named suite of fixtures, the suite chosen by the ${BUBG_TABTARGET_POSSESSIVE} file name, building the Theurge first; each Stratum of suites asks more of the ${BUBG_STATION_BASE} than the one beneath it."
  buz_enroll RBZ_THEURGE_FIXTURE  "rbw-tf"  "${z_mod}" "rbte_run"     "param1"   "Runs one named fixture whole: the setup its wrapper declares, every Case in it, and the teardown."
  buz_enroll RBZ_THEURGE_CASE     "rbw-tc"  "${z_mod}" "rbte_single"  "param1"   "Runs one Case of a fixture against a Crucible that already stands ${RBCG_CHARGE_PAST_LETTRINE}, setting up and tearing down nothing; named with less, it lists the fixtures, or one fixture's cases."
  buz_enroll RBZ_THEURGE_DOWSE    "rbw-td"  "${z_mod}" "rbte_dowse"   ""         "Reads the ${BUBG_STATION_POSSESSIVE} own run logs and reports how long each suite and each fixture has taken, so a run can be budgeted before it starts. It changes nothing."
  # Nihil does nothing by design — theurge-internal, zero cloud/filesystem side
  # effects. Sole consumer: the calibrant-coverage-* fixtures, which need a real
  # colophon to declare and invoke so the census enforcement has a subject.
  buz_enroll RBZ_THEURGE_NIHIL    "rbw-tn"  "${z_mod}" "rbte_nihil"   ""         "Does nothing at all and exits clean; it exists so the calibrant cases that check door coverage have a door with no side effect to count."
  z_mod="rbq0/rbq_cli.sh"
  buz_enroll RBZ_QUALIFY_FAST       "rbw-tq"   "${z_mod}" "rbq_fast"        ""        "The quick health check: every ${BUBG_TABTARGET_BASE}, every enrolled colophon and every ${RBCG_NAMEPLATE_BASE_LETTRINE} in order, and the generated files current."
  buz_enroll RBZ_QUALIFY_RELEASE    "rbw-tr"   "${z_mod}" "rbq_release"     ""        "The full check owed before a release: everything the quick health check covers, then the shell lint over the whole tree and the full test suite."
  buz_enroll RBZ_QUALIFY_SHELLCHECK "rbw-tl"   "${z_mod}" "rbq_shellcheck"  ""        "Runs the shell lint over the tree's bash under the project's own suppressions, and nothing more."

  # Voorloper — the two doors a fresh clone carries for a newcomer (rbw-v):
  # prepare (UPPER: writes the station file, run before any station stands, so
  # its tabtarget carries the no-log word) and leftovers (lower: reads, asking
  # the payor alone and changing nothing).
  buz_group RBZ__GROUP_VOORLOPER  "rbw-v"   "Voorloper — Doors that prepare a fresh clone for a newcomer and ask whether a ${RBCG_DEPOT_BASE} under its cloud prefix still stands"
  z_mod="rbl0/rblm_cli.sh"
  buz_enroll RBZ_VOORLOPER_PREPARE    "rbw-vP"  "${z_mod}" "rblm_voorloper_prepare"    ""  "Prepares a fresh clone for a newcomer: writes its ${BUBG_STATION_BASE} file, sets the fixed tincture, and validates the ${BUBG_STATION_BASE}."
  buz_enroll RBZ_VOORLOPER_LEFTOVERS  "rbw-vl"  "${z_mod}" "rblm_voorloper_leftovers"  ""  "Asks, through this ${BUBG_STATION_POSSESSIVE} ${RBCG_PAYOR_BASE} credential, whether any ${RBCG_DEPOT_BASE} under this tree's cloud prefix still stands, answering by its exit: 0 where none stands, ${BUBG_BARRED_PSEPHOS} where one does, 1 where it could not ask."

  # Temp paths this module composes: the rest of the file name is appended on use.
  readonly ZRBZ_TEMP_PREFIX="${BURD_TEMP_DIR}/rbz_"

  readonly ZRBZ_KINDLED=1
}

######################################################################
# Rust const projection (colophons → RBTGEC_)

# The tomes rbtgec_consts.rs is DEFINED OVER. Not a description of what some
# caller happened to kindle — the artifact's own roster, and the reason it is a
# constant here rather than an accident of each caller's furnish.
#
# The emitter walks the tomes open in the calling process. That made the generated
# file a function of its CALLER'S MEMORY: three processes produce it (the theurge
# build, rbq's freshness gate, and the release sterilizer), each sourcing its own
# modules, and a caller that forgot a tome emitted a SMALLER FILE with no
# complaint. The omission then surfaced as a stale-file verdict in a delivery
# candidate — a whole ceremony away from the missing source line that caused it.
# The assertion below converts that silence into a death at the point of the
# mistake. A tome minted tomorrow is added HERE, and every caller that has not
# kindled it dies naming it.
ZRBZ_CONSTS_TOME_ROLL=("rbz" "buwz")

# rbz_emit_consts() - Emit the complete generated colophon consts file to stdout.
# The single producer of rbtgec_consts.rs content, shared by the theurge build
# (rbz_generate_consts), rbq's freshness gate, and the release sterilizer, so no
# two of them can ever diverge. Four sections under one banner: the colophon block
# (buz_emit_colophon_consts walks each rostered tome under its own add/strip
# prefixes — RB's RBTGEC_ run and the BUK zipper's BUWGC_ run), the rbcc
# single-homed set, the rbpc freehold test-rig set, and the rbgc propagation
# budget. rbcc_emit_consts is reachable here because every caller sources rbcc
# alongside rbz; rbpc_emit_consts and rbgc_emit_consts by the same arrangement.
rbz_emit_consts() {
  zrbz_sentinel

  buc_doc_brief "Prints the whole generated constants file to standard output, writing nothing."
  buc_doc_shown || return 0

  (( ${#ZRBZ_CONSTS_TOME_ROLL[@]} )) || buc_die_now "rbz_emit_consts: tome roll is empty"
  local z_tome=""
  for z_tome in "${ZRBZ_CONSTS_TOME_ROLL[@]}"; do
    buz_tome_declared_predicate "${z_tome}" \
      || buc_die_now "rbz_emit_consts: tome '${z_tome}' is not kindled — the generated consts file is defined over ${ZRBZ_CONSTS_TOME_ROLL[*]}, and emitting without one would silently produce a smaller file. Source and kindle that zipper in this caller's furnish."
  done

  printf '%s\n' "// Generated by the theurge build — rbz + buwz colophons + rbcc + rbpc + rbgc constants. Do not edit." \
    || buc_die_now "rbz_emit_consts: banner write failed"
  printf '%s\n' "// Regenerate: tt/rbw-tb.Build.sh" || buc_die_now "rbz_emit_consts: banner write failed"
  printf '%s\n' "" || buc_die_now "rbz_emit_consts: separator write failed"
  buz_emit_colophon_consts || buc_die_now "rbz_emit_consts: colophon emit failed"
  printf '%s\n' "" || buc_die_now "rbz_emit_consts: separator write failed"
  rbcc_emit_consts || buc_die_now "rbz_emit_consts: rbcc emit failed"
  printf '%s\n' "" || buc_die_now "rbz_emit_consts: separator write failed"
  rbpc_emit_consts || buc_die_now "rbz_emit_consts: rbpc emit failed"
  printf '%s\n' "" || buc_die_now "rbz_emit_consts: separator write failed"
  rbgc_emit_consts || buc_die_now "rbz_emit_consts: rbgc emit failed"
}

# rbz_generate_consts() - Write the colophon const file, only on difference.
# Args: target_path
# Emits to a temp file, diffs against the target, and copies only when changed
# (stable timestamps). The single producer for the generated file — rblm and
# the theurge build wrapper both call this; rbq's gate verifies via rbz_emit_consts.
rbz_generate_consts() {
  zrbz_sentinel

  local -r z_target="${1:-}"

  buc_doc_brief "Writes the generated constants file, touching it only where its content has changed."
  buc_doc_param "target_path" "The constants file to write"
  buc_doc_shown || return 0

  test -n "${z_target}" || buc_die_now "rbz_generate_consts: target path required"

  local -r z_tmp="${ZRBZ_TEMP_PREFIX}generate_consts.rs"
  rbz_emit_consts > "${z_tmp}" || buc_die_now "rbz_generate_consts: emit failed"

  local z_tmp_content
  z_tmp_content=$(<"${z_tmp}") || buc_die_now "rbz_generate_consts: failed to read ${z_tmp}"
  local z_up_to_date=0
  if test -f "${z_target}"; then
    local z_target_content
    z_target_content=$(<"${z_target}") || buc_die_now "rbz_generate_consts: failed to read ${z_target}"
    if test "${z_tmp_content}" = "${z_target_content}"; then
      z_up_to_date=1
    fi
  fi

  if test "${z_up_to_date}" = "1"; then
    buc_log_args "Colophon consts already up to date: ${z_target}"
  else
    cp "${z_tmp}" "${z_target}" || buc_die_now "rbz_generate_consts: failed to write ${z_target}"
    buc_log_args "Generated: ${z_target}"
  fi
}

# rbz_generate_context() - Write the markdown tabtarget context, only on difference.
# Args: tt_dir, target_path
# Emits via buz_emit_context (which resolves frontispieces from tt_dir filenames),
# diffs against the target, and copies only when changed. Companion producer to
# rbz_generate_consts; the theurge build calls both, rbq's gate verifies via buz_emit_context.
rbz_generate_context() {
  zrbz_sentinel

  local -r z_tt_dir="${1:-}"
  local -r z_target="${2:-}"

  buc_doc_brief "Writes the generated command reference, touching it only where its content has changed."
  buc_doc_param "tt_dir" "The directory whose file names the reference reads"
  buc_doc_param "target_path" "The command reference to write"
  buc_doc_shown || return 0

  test -n "${z_tt_dir}" || buc_die_now "rbz_generate_context: ${BUBG_TABTARGET_BASE} dir required"
  test -n "${z_target}" || buc_die_now "rbz_generate_context: target path required"

  local -r z_tmp="${ZRBZ_TEMP_PREFIX}generate_context.md"
  buz_emit_context "rbz" "${z_tt_dir}" > "${z_tmp}" || buc_die_now "rbz_generate_context: emit failed"

  local z_tmp_content
  z_tmp_content=$(<"${z_tmp}") || buc_die_now "rbz_generate_context: failed to read ${z_tmp}"
  local z_up_to_date=0
  if test -f "${z_target}"; then
    local z_target_content
    z_target_content=$(<"${z_target}") || buc_die_now "rbz_generate_context: failed to read ${z_target}"
    if test "${z_tmp_content}" = "${z_target_content}"; then
      z_up_to_date=1
    fi
  fi

  if test "${z_up_to_date}" = "1"; then
    buc_log_args "${BUBG_TABTARGET_BASE_LETTRINE} context already up to date: ${z_target}"
  else
    cp "${z_tmp}" "${z_target}" || buc_die_now "rbz_generate_context: failed to write ${z_target}"
    buc_log_args "Generated: ${z_target}"
  fi
}

######################################################################
# Internal sentinel

zrbz_sentinel() {
  test "${ZRBZ_KINDLED:-}" = "1" || buc_die_now "Module rbz not kindled - call zrbz_kindle first"
}

# eof
