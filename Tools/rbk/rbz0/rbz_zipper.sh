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

# The colophons every enrollment below cites and the vessel-mode words this
# module prints, from rb's generated constants. The sourced file carries its own
# inclusion guard, so a sibling sourcing it costs nothing.
source "${BASH_SOURCE[0]%/*}/../rbc0/rbcg_breviary.sh" || buc_die_now "Failed to source rbcg_breviary.sh"

######################################################################
# Colophon registry initialization

zrbz_kindle() {
  test -z "${ZRBZ_KINDLED:-}" || buc_die_now "rbz already kindled"

  # Verify buz zipper is kindled (CLI furnish must kindle buz first)
  zbuz_sentinel

  # Open the RB tome: this zipper's run is the "rbz" context scope. Must precede
  # the first enroll so the run begins at the roll's current head.
  buz_tome_seat "rbz"

  # Access — credential access probes + the sederunt lifecycle (rbw-a): payor
  # OAuth, federated avowal, mantle don, and the sederunt-lifecycle operator
  # verbs (novate — UPPER: mutates the sederunt; espy — lower: reads the cache
  # alone, the group's read-only member).
  buz_group "rbw-a" "Access — Credential access probes + ${RBCG_SEDERUNT_BASE} lifecycle"
  local z_mod="rbg0/rbgv_cli.sh"
  buz_enroll "${RBCG_ACCESS_OAUTH_PROBE_PEDIMENT}"     "${z_mod}"         "rbgv_check_payor"     "buz_none"   "Check the ${RBCG_PAYOR_BASE} credential reaches Google Cloud (OAuth access probe)"
  buz_enroll "${RBCG_ACCESS_FEDERATED_PROBE_PEDIMENT}" "${z_mod}"         "rbgv_check_avowal"    "buz_param1" "Check federated access — reuse a live ${RBCG_SEDERUNT_BASE} against the RBRF trust, or refuse naming rbw-aN when none is live (optional arg: required runway seconds)"
  buz_enroll "${RBCG_ACCESS_MANTLE_PROBE_PEDIMENT}"    "${z_mod}"         "rbgv_check_mantle"    "buz_param1" "Check ${RBCG_MANTLE_BASE} access as the freehold subject — ${RBCG_AVOW_BASE}, ${RBCG_DON_BASE} the named ${RBCG_MANTLE_BASE} token (rbpa_governor|rbpa_director|rbpa_retriever), reach Artifact Registry, and write the attributed audit entry; or surface the access deficit"
  buz_enroll "${RBCG_SEDERUNT_NOVATE_PEDIMENT}"        "rba0/rbau_cli.sh" "rbau_novate_sederunt" "buz_none"   "${RBCG_SEDERUNT_NOVATE_BASE_LETTRINE} the ${RBCG_SEDERUNT_BASE} — open a fresh full-window ${RBCG_SEDERUNT_BASE}, extinguishing any standing one (the one way to sign in, and the runway gate's named remedy)"
  buz_enroll "${RBCG_SEDERUNT_ESPY_PEDIMENT}"          "rba0/rbau_cli.sh" "rbau_espy_sederunt"   "buz_none"   "${RBCG_SEDERUNT_ESPY_BASE_LETTRINE} the ${RBCG_SEDERUNT_BASE} — report whether one is live and how much runway remains, from the cache alone (read-only: never opens, never prompts, no network)"

  # Crucible — container runtime (rbw-c)
  buz_group "rbw-c" "Crucible — Container runtime"
  z_mod="rbo0/rbob_cli.sh"
  buz_enroll "${RBCG_CHARGE_PEDIMENT}"             "${z_mod}" "rbob_charge"        "buz_imprint" "${RBCG_CHARGE_BASE_LETTRINE} Crucible (${RBCG_SENTRY_BASE_LETTRINE} + Pentacle + ${RBCG_BOTTLE_BASE_LETTRINE} containers)"
  buz_enroll "${RBCG_QUENCH_PEDIMENT}"             "${z_mod}" "rbob_quench"        "buz_imprint" "${RBCG_QUENCH_BASE_LETTRINE} Crucible"
  buz_enroll "${RBCG_RBOB_SSH_PEDIMENT}"           "${z_mod}" "rbob_ssh"           "buz_imprint" "Opens a terminal login by ssh into the ${RBCG_BOTTLE_BASE_LETTRINE} Container of a running Crucible, entering through the ${BUBG_STATION_BASE_LETTRINE} port the ${RBCG_NAMEPLATE_BASE_LETTRINE} publishes and passing the ${RBCG_SENTRY_BASE_LETTRINE} Container on the way in, as an outside client would."
  buz_enroll "${RBCG_HAIL_PEDIMENT}"               "${z_mod}" "rbob_hail"          "buz_param1"  "Shell into the ${RBCG_SENTRY_BASE_LETTRINE} container"
  buz_enroll "${RBCG_RACK_PEDIMENT}"               "${z_mod}" "rbob_rack"          "buz_param1"  "Shell into the ${RBCG_BOTTLE_BASE_LETTRINE} container"
  buz_enroll "${RBCG_SCRY_PEDIMENT}"               "${z_mod}" "rbob_scry"          "buz_param1"  "Observe network traffic on Crucible containers"
  buz_enroll "${RBCG_RBOB_WRIT_PEDIMENT}"          "${z_mod}" "rbob_writ"          "buz_imprint" "Runs one command inside the ${RBCG_SENTRY_BASE_LETTRINE} Container of a running Crucible, with no terminal, passing it the arguments given and answering with that command's own exit status."
  buz_enroll "${RBCG_RBOB_FIAT_PEDIMENT}"          "${z_mod}" "rbob_fiat"          "buz_imprint" "Runs one command inside the Pentacle Container of a running Crucible, with no terminal, passing it the arguments given and answering with that command's own exit status."
  buz_enroll "${RBCG_RBOB_BARK_PEDIMENT}"          "${z_mod}" "rbob_bark"          "buz_imprint" "Runs one command inside the ${RBCG_BOTTLE_BASE_LETTRINE} Container of a running Crucible, with no terminal, passing it the arguments given and answering with that command's own exit status."
  buz_enroll "${RBCG_RBOB_CHARGED_PEDIMENT}"       "${z_mod}" "rbob_charged"       "buz_param1"  "Answers whether the Crucible a ${RBCG_NAMEPLATE_BASE_LETTRINE} names stands ${RBCG_CHARGE_PAST_LETTRINE}, judged by whether its compose project holds running containers: it succeeds when one does and fails quietly when none does, so a script can branch on it."
  buz_enroll "${RBCG_RBOB_KLUDGE_BOTTLE_PEDIMENT}" "${z_mod}" "rbob_kludge_bottle" "buz_param1"  "Performs a ${RBCG_ARK_KLUDGE_BASE_LETTRINE} of the ${RBCG_BOTTLE_BASE} ${RBCG_VESSEL_BASE_LETTRINE} a ${RBCG_NAMEPLATE_BASE_LETTRINE} names, then writes the resulting ${RBCG_HALLMARK_BASE_LETTRINE} into that ${RBCG_NAMEPLATE_BASE_LETTRINE} at once, so a local build reaches the next ${RBCG_CHARGE_BASE_LETTRINE} in one step."
  buz_enroll "${RBCG_RBOB_KLUDGE_SENTRY_PEDIMENT}" "${z_mod}" "rbob_kludge_sentry" "buz_param1"  "Performs a ${RBCG_ARK_KLUDGE_BASE_LETTRINE} of the ${RBCG_SENTRY_BASE} ${RBCG_VESSEL_BASE_LETTRINE} a ${RBCG_NAMEPLATE_BASE_LETTRINE} names, then writes the resulting ${RBCG_HALLMARK_BASE_LETTRINE} into that ${RBCG_NAMEPLATE_BASE_LETTRINE} at once, so a local build reaches the next ${RBCG_CHARGE_BASE_LETTRINE} in one step."

  # Depot — GCP project infrastructure (rbw-d, UPPER=mutates, lower=read)
  buz_group "rbw-d" "${RBCG_DEPOT_BASE_LETTRINE} — GCP project infrastructure"
  z_mod="rbg0/rbgp_cli.sh"
  buz_enroll "${RBCG_DEPOT_LEVY_PEDIMENT}"             "${z_mod}" "rbgp_depot_levy"        "buz_none"   "Provision GCP ${RBCG_DEPOT_BASE} project"
  buz_enroll "${RBCG_DEPOT_UNMAKE_PEDIMENT}"           "${z_mod}" "rbgp_depot_unmake"      "buz_param1" "Permanently remove a ${RBCG_DEPOT_BASE} (operator supplies ${RBCG_DEPOT_BASE} project ID)"
  buz_enroll "${RBCG_DEPOT_LIST_PEDIMENT}"             "${z_mod}" "rbgp_depot_list"        "buz_none"   "List all active ${RBCG_DEPOT_PLURAL}"
  buz_enroll "${RBCG_RBGP_BILLING_LINKS_PEDIMENT}"     "${z_mod}" "rbgp_billing_links"     "buz_none"   "Lists the projects linked to the GCP Billing Account of the ${RBCG_PAYOR_BASE_LETTRINE} and counts them, linking and unlinking none."
  buz_enroll "${RBCG_RBGP_DEPOT_INFO_PEDIMENT}"        "${z_mod}" "rbgp_depot_info"        "buz_none"   "Checks the egress posture of the live ${RBCG_DEPOT_BASE_LETTRINE}: as the ${RBCG_PAYOR_BASE_LETTRINE}, it submits a probe to each of the two build worker pools, Tethered and Airgap, and reports whether each answers the two addresses the probe asks as its posture predicts: example.com reached from the Tethered pool and refused from the Airgap one, and Google's storage reached from both."
  buz_enroll "${RBCG_DEPOT_RECOGNOSCE_PEDIMENT}"       "${z_mod}" "rbgp_depot_recognosce"  "buz_none"   "${RBCG_DEPOT_RECOGNOSCE_BASE_LETTRINE} a ${RBCG_DEPOT_POSSESSIVE} founding — confirm ${RBCG_MANTLE_BASE} SAs, capability-sets, and AR audit config against live GCP"
  buz_enroll "${RBCG_RBGP_ATTRIBUTION_TRAIL_PEDIMENT}" "${z_mod}" "rbgp_attribution_trail" "buz_none"   "Prints the recent Data-Access audit entries of the ${RBCG_DEPOT_BASE_LETTRINE} registry, each naming the ${RBCG_MANTLE_BASE_LETTRINE} service account that acted and the federated ${RBCG_CITIZEN_BASE_LETTRINE} behind it, so an access can be traced to a person."

  # Manor — IdP federation founding (rbw-m). The payor founding trio —
  # affiance / jilt / gird (gird seats a fresh depot's first governor, the one
  # admission the payor wields) — plus instaurate, the ensure-exists manor-setup finisher
  # (workforce pool + terrier bucket; the depot-grain polity folder is founded at
  # depot levy), raze, its pool-destroyer inverse,
  # and escheat, the terrier-hygiene sweep.
  # The M5 colophon regroup later gathers levy/establish into it.
  buz_group "rbw-m" "${RBCG_MANOR_BASE_LETTRINE} — IdP federation founding"
  z_mod="rbg0/rbgp_cli.sh"
  buz_enroll "${RBCG_MANOR_AFFIANCE_PEDIMENT}" "${z_mod}" "rbgp_manor_affiance" "buz_param1" "${RBCG_MANOR_AFFIANCE_BASE_LETTRINE} a ${RBCG_FOEDUS_BASE} to its IdP — seat the named ${RBCG_FOEDUS_POSSESSIVE} provider and attribute mapping under the standing workforce pool (args: ${RBCG_FOEDUS_BASE})"
  buz_enroll "${RBCG_MANOR_JILT_PEDIMENT}"     "${z_mod}" "rbgp_manor_jilt"     "buz_param1" "${RBCG_MANOR_JILT_BASE_LETTRINE} one ${RBCG_FOEDUS_BASE} — delete the named ${RBCG_FOEDUS_POSSESSIVE} provider from the ${RBCG_MANOR_POSSESSIVE} standing workforce pool (the pool stands; args: ${RBCG_FOEDUS_BASE})"
  # instaurate is the ensure-exists manor-setup finisher: idempotently founds the one
  # workforce pool (list-and-match drift guard) and the terrier bucket. The depot-grain
  # polity folder + grain IAM are founded at depot levy, not here. The inverse of raze;
  # ships to consumers (not withheld).
  buz_enroll "${RBCG_MANOR_INSTAURATE_PEDIMENT}" "${z_mod}" "rbgp_manor_instaurate" "buz_none" "${RBCG_MANOR_INSTAURATE_BASE_LETTRINE} the ${RBCG_MANOR_BASE} — idempotently ensure ${RBCG_PAYOR_BASE}-project APIs, billing linkage, the workforce pool, and ${RBCG_TERRIER_BASE} bucket (post-${RBCG_PAYOR_BASE}-guide ${RBCG_MANOR_BASE}-setup finisher)"
  # raze force-deletes the whole pool — the deliberate destroyer, distinct from
  # jilt's provider-level break. It ships, and is never one keystroke: the
  # operator types the pool's id to confirm, and only a pool Recipe Bottle
  # founded is deleted.
  buz_enroll "${RBCG_MANOR_RAZE_PEDIMENT}" "${z_mod}" "rbgp_manor_raze" "buz_none" "${RBCG_MANOR_RAZE_BASE_LETTRINE} the ${RBCG_MANOR_BASE} — force-delete its workforce pool and every provider under it (confirm by typing the pool's id)"
  # escheat is the manor-hygiene sweep of the terrier: plan-then-confirm
  # strike of orphaned polity slices and dead-schema strays; the mutating sibling
  # of the pure read rehearse. Ships to consumers (idempotent, confirm-gated).
  buz_enroll "${RBCG_MANOR_ESCHEAT_PEDIMENT}" "${z_mod}" "rbgp_manor_escheat" "buz_none" "${RBCG_MANOR_ESCHEAT_BASE_LETTRINE} the ${RBCG_TERRIER_BASE} — sweep orphaned polity slices and dead-schema strays from the ${RBCG_MANOR_BASE} ${RBCG_TERRIER_BASE} (plan-then-confirm ${RBCG_PAYOR_BASE} hygiene)"
  # gird admits a governor to the polity; its colophon homes here in the payor
  # founding family.
  buz_enroll "${RBCG_GOVERNOR_GIRD_PEDIMENT}" "${z_mod}" "rbgp_gird" "buz_param1" "${RBCG_GOVERNOR_GIRD_BASE_LETTRINE} the first ${RBCG_GOVERNOR_BASE} — ${RBCG_PAYOR_BASE} seats a ${RBCG_CITIZEN_BASE} as this ${RBCG_DEPOT_POSSESSIVE} founding ${RBCG_GOVERNOR_BASE} (args: subject)"

  # Polity — federation admission (rbw-p, UPPER=mutates, lower=read). The
  # operator-facing admission verbs over the manor terrier + mantle IAM, all
  # governor-wielded: the mutating three (brevet/unseat/attaint) plus rehearse,
  # a manor-wide read. (Gird, the payor-wielded first-governor founding, homes
  # in the rbw-m manor trio.)
  buz_group "rbw-p" "Polity — federation admission"
  z_mod="rbg0/rbgp_cli.sh"
  buz_enroll "${RBCG_CITIZEN_BREVET_PEDIMENT}"   "${z_mod}" "rbgp_brevet"   "buz_param1" "${RBCG_CITIZEN_BREVET_BASE_LETTRINE} a ${RBCG_CITIZEN_BASE} onto a ${RBCG_MANTLE_BASE} in this ${RBCG_DEPOT_BASE} (${RBCG_GOVERNOR_BASE}-wielded admission; args: subject ${RBCG_MANTLE_BASE})"
  buz_enroll "${RBCG_CITIZEN_UNSEAT_PEDIMENT}"   "${z_mod}" "rbgp_unseat"   "buz_param1" "${RBCG_CITIZEN_UNSEAT_BASE_LETTRINE} a ${RBCG_CITIZEN_BASE} from one ${RBCG_MANTLE_BASE} (suspension, not erasure; args: subject ${RBCG_MANTLE_BASE})"
  buz_enroll "${RBCG_CITIZEN_ATTAINT_PEDIMENT}"  "${z_mod}" "rbgp_attaint"  "buz_param1" "${RBCG_CITIZEN_ATTAINT_BASE_LETTRINE} a ${RBCG_CITIZEN_BASE} — whole-person expulsion from this ${RBCG_DEPOT_BASE} (args: subject)"
  buz_enroll "${RBCG_TERRIER_REHEARSE_PEDIMENT}" "${z_mod}" "rbgp_rehearse" "buz_none"   "${RBCG_TERRIER_REHEARSE_BASE_LETTRINE} the ${RBCG_MANOR_BASE} ${RBCG_TERRIER_BASE} — recount every muniment, ${RBCG_MANOR_BASE}-wide (read-only)"

  # Foedus — test-bed cardinality verbs (rbw-j, UPPER=mutates critical state,
  # lower=read-only). The switch-and-check toothings over the moorings foedera
  # library on a STANDING foedus; founding/dissolving stay the Manor verbs.
  buz_group "rbw-j" "${RBCG_FOEDUS_BASE_LETTRINE} — test-bed selection and health"
  z_mod="rbo0/rbof_cli.sh"
  buz_enroll "${RBCG_FOEDUS_INSTATE_PEDIMENT}" "${z_mod}" "rbof_instate" "buz_param1" "${RBCG_FOEDUS_INSTATE_BASE_LETTRINE} a standing ${RBCG_FOEDUS_BASE} as active — re-point the RBRR_ACTIVE_FOEDUS selector in rbrr.env (atomic, uncommitted; operator commits)"
  buz_enroll "${RBCG_FOEDUS_DESCRY_PEDIMENT}"  "${z_mod}" "rbof_descry"  "buz_param1" "${RBCG_FOEDUS_DESCRY_BASE_LETTRINE} a standing ${RBCG_FOEDUS_BASE} — read its provider's presence under the ${RBCG_MANOR_BASE} pool (healthy, or a named deficit; read-only)"
  buz_enroll "${RBCG_FOEDUS_CANVASS_PEDIMENT}" "${z_mod}" "rbof_canvass" "buz_none"   "${RBCG_FOEDUS_CANVASS_BASE_LETTRINE} the ${RBCG_MANOR_POSSESSIVE} ${RBCG_FOEDUS_PLURAL} — enumerate every provider under the one workforce pool, emitting per-${RBCG_FOEDUS_BASE} fact files and marking the regime-selected one (read-only)"

  # Facility — synthetic-federation test-bed lifecycle (rbw-q, test-only utilities;
  # UPPER second-letter=mutates cloud/critical state). The Keycloak orchestrator is
  # one coherent module composing charge/affiance and jilt/quench through their
  # tabtargets — it never reimplements the composed verbs.
  buz_group "rbw-q" "Facility — synthetic-federation test-bed lifecycle"
  z_mod="rbx0/rbxk_cli.sh"
  buz_enroll "${RBCG_RBXK_SETUP_PEDIMENT}"    "${z_mod}" "rbxk_setup"    "buz_none" "Stands up the Keycloak facility that exercises federation without a real identity provider: it brings up the fdkyclk Crucible, writes the facility's short-lived signing keys into the local RBRF Regime, which is never committed, and seats the rbef_keycloak ${RBCG_FOEDUS_BASE_LETTRINE} through ${RBCG_MANOR_AFFIANCE_BASE_LETTRINE}, so it changes cloud state."
  buz_enroll "${RBCG_RBXK_TEARDOWN_PEDIMENT}" "${z_mod}" "rbxk_teardown" "buz_none" "Takes the Keycloak facility down again: ${RBCG_MANOR_JILT_BASE_LETTRINE} removes the rbef_keycloak ${RBCG_FOEDUS_BASE_LETTRINE}, then the fdkyclk Crucible is brought down. Run where nothing stands, it does no harm."

  # Lode — fetched-side universal capture (rbw-l, UPPER=mutates GAR/cost, lower=read-only)
  buz_group "rbw-l" "${RBCG_LODE_BASE_LETTRINE} — Fetched-side universal capture"
  z_mod="rbl0/rbld0_cli.sh"
  buz_enroll "${RBCG_LODE_ENSCONCE_PEDIMENT}" "${z_mod}" "rbldb_ensconce" "buz_param1" "${RBCG_LODE_ENSCONCE_BASE_LETTRINE} an upstream base image into a ${RBCG_LODE_BASE_LETTRINE} (capture)"
  buz_enroll "${RBCG_LODE_CONCLAVE_PEDIMENT}" "${z_mod}" "rbldr_conclave" "buz_none"   "${RBCG_LODE_CONCLAVE_BASE_LETTRINE} the build-tool cohort into one ${RBCG_LODE_BASE_LETTRINE} (capture)"
  buz_enroll "${RBCG_LODE_UNDERPIN_PEDIMENT}" "${z_mod}" "rbldw_underpin" "buz_param1" "${RBCG_LODE_UNDERPIN_BASE_LETTRINE} a vendor WSL rootfs into a ${RBCG_LODE_BASE_LETTRINE} (capture; args: release point)"
  buz_enroll "${RBCG_LODE_IMMURE_PEDIMENT}"   "${z_mod}" "rbldv_immure"   "buz_param1" "${RBCG_LODE_IMMURE_BASE_LETTRINE} podman-machine disk leaves of one quay family into a ${RBCG_LODE_BASE_LETTRINE} (capture; args: family version)"
  buz_enroll "${RBCG_LODE_DIVINE_PEDIMENT}"   "${z_mod}" "rbldl_divine"   "buz_none"   "${RBCG_LODE_DIVINE_BASE_LETTRINE} ${RBCG_LODE_PLURAL_LETTRINE} — enumerate every ${RBCG_LODE_BASE_LETTRINE} by touchmark (read-only)"
  buz_enroll "${RBCG_LODE_AUGUR_PEDIMENT}"    "${z_mod}" "rbldl_augur"    "buz_param1" "${RBCG_LODE_AUGUR_BASE_LETTRINE} a ${RBCG_LODE_BASE_LETTRINE} — inspect member tags and decode its rbi_vouch envelope (read-only)"
  buz_enroll "${RBCG_RBLDV_PRESAGE_PEDIMENT}" "${z_mod}" "rbldv_presage"  "buz_param1" "Shows what an ${RBCG_LODE_IMMURE_BASE_LETTRINE} would capture for one quay family, and optionally one version of it, without capturing anything: the disk leaves it would select and where each one comes from."
  buz_enroll "${RBCG_LODE_BANISH_PEDIMENT}"   "${z_mod}" "rbldl_banish"   "buz_param1" "${RBCG_LODE_BANISH_BASE_LETTRINE} a ${RBCG_LODE_BASE_LETTRINE} — delete the whole rbi_ld/<touchmark> package"

  # Guide — human-directed procedures (rbw-g)
  buz_group "rbw-g" "Guide — Human-directed procedures"
  z_mod="rbg0/rbgp_cli.sh"
  buz_enroll "${RBCG_PAYOR_INSTALL_PEDIMENT}" "${z_mod}" "rbgp_install" "buz_param1" "Ingest ${RBCG_PAYOR_BASE} OAuth credentials from the downloaded client secret JSON"
  z_mod="rbh0/rbhp0_cli.sh"
  buz_enroll "${RBCG_RBHPO_ORGANIZATION_PEDIMENT}"     "${z_mod}" "rbhpo_organization"     "buz_none" "Guided GCP organization founding — Cloud Identity signup + DNS domain verification yielding RBRW_ORG_ID"
  buz_enroll "${RBCG_PAYOR_ESTABLISH_PEDIMENT}"        "${z_mod}" "rbhpe_establish"        "buz_none" "Guided ${RBCG_MANOR_BASE_LETTRINE} establishment — GCP project + OAuth consent screen"
  buz_enroll "${RBCG_QUOTA_BUILD_PEDIMENT}"            "${z_mod}" "rbhpq_quota_build"      "buz_none" "Display Cloud Build capacity review procedure"
  buz_enroll "${RBCG_RBHPF_FEDERATION_ENTRA_PEDIMENT}" "${z_mod}" "rbhpf_federation_entra" "buz_none" "Guided Entra federation setup — IdP-console app registration yielding the ${RBCG_FOEDUS_BASE} core values"
  # Onboarding — handbook tracks (rbw-o terminal + rbw-O* family, see ₣A6 paddock)
  buz_group "rbw-o" "Onboarding — Handbook restart"
  z_mod="rbh0/rbho0_cli.sh"
  buz_enroll "${RBCG_RBHOSH_START_HERE_PEDIMENT}"           "${z_mod}" "rbhosh_start_here"           "buz_none" "The way into the onboarding handbooks: it probes what this ${BUBG_STATION_BASE} already has in place and offers a menu of the tracks, marking where a newcomer should begin."
  buz_enroll "${RBCG_RBHOCC_CRASH_COURSE_PEDIMENT}"         "${z_mod}" "rbhocc_crash_course"         "buz_none" "The track every other one assumes: how ${BUBG_TABTARGET_PLURAL} are named and run, what a regime is and where its files live, and how to read a failure the tools report."
  buz_enroll "${RBCG_RBHOFC_FIRST_CRUCIBLE_PEDIMENT}"       "${z_mod}" "rbhofc_first_crucible"       "buz_none" "Walks a newcomer through a first Crucible built from local images alone: a ${RBCG_ARK_KLUDGE_BASE_LETTRINE} of each image, a ${RBCG_CHARGE_BASE_LETTRINE}, a login into the ${RBCG_BOTTLE_BASE_LETTRINE} Container, and a look at the containment the ${RBCG_SENTRY_BASE_LETTRINE} Container enforces."
  buz_enroll "${RBCG_RBHOTS_TADMOR_SECURITY_PEDIMENT}"      "${z_mod}" "rbhots_tadmor_security"      "buz_none" "Shows the containment holding under attack: it brings up the tadmor Crucible and runs the Ifrit suite against it, explaining what each result means."
  buz_enroll "${RBCG_RBHODF_DIRECTOR_FIRST_BUILD_PEDIMENT}" "${z_mod}" "rbhodf_director_first_build" "buz_none" "A first cloud build at the ${RBCG_DIRECTOR_BASE_LETTRINE} tier: a ${RBCG_LODE_CONCLAVE_BASE_LETTRINE} of the build tools, an ${RBCG_LODE_ENSCONCE_BASE_LETTRINE} of the image's upstream base and a ${RBCG_DIRECTOR_FEOFF_BASE_LETTRINE} that elects it into the ${RBCG_VESSEL_POSSESSIVE} anchor, committed before the build, a ${RBCG_ARK_CONJURE_BASE_LETTRINE} of the image, a look at what the build recorded, a ${RBCG_ARK_SUMMON_BASE_LETTRINE} of the image to the ${BUBG_STATION_BASE_LETTRINE}, and finally the ${RBCG_ARK_ABJURE_BASE_LETTRINE} that removes it again."
  buz_enroll "${RBCG_RBHODA_DIRECTOR_AIRGAP_PEDIMENT}"      "${z_mod}" "rbhoda_director_airgap"      "buz_none" "Builds an image on the Airgap pool from inputs held in the ${RBCG_DEPOT_BASE}: an ${RBCG_LODE_ENSCONCE_BASE_LETTRINE} of its upstream base and a ${RBCG_DIRECTOR_FEOFF_BASE_LETTRINE} that elects it into the toolchain's anchor, committed before the build, a ${RBCG_ARK_CONJURE_BASE_LETTRINE} of that toolchain and then of the airgapped image above it, a ${RBCG_ARK_KLUDGE_BASE_LETTRINE} of the moriah ${RBCG_SENTRY_BASE_LETTRINE}, a teaching shortcut, and a ${RBCG_CHARGE_BASE_LETTRINE} of the moriah Crucible, and a comparison of what the two builds recorded."
  buz_enroll "${RBCG_RBHODB_DIRECTOR_ANNEX_PEDIMENT}"       "${z_mod}" "rbhodb_director_annex"       "buz_none" "Pins an upstream image by its digest rather than building it, and brings up the pluml Crucible, whose images mix the build modes."
  buz_enroll "${RBCG_RBHODG_DIRECTOR_GRAFT_PEDIMENT}"       "${z_mod}" "rbhodg_director_graft"       "buz_none" "${RBCG_ARK_GRAFT_BASE_LETTRINE} Cloud Build — push locally-built image, inspect ${RBCG_ARK_GRAFT_PAST_VERSAL} ${RBCG_ARK_VOUCH_BASE_LETTRINE} verdict"
  buz_enroll "${RBCG_RBHOPW_PAYOR_HANDBOOK_PEDIMENT}"       "${z_mod}" "rbhopw_payor_handbook"       "buz_none" "The ${RBCG_PAYOR_BASE_LETTRINE} track: establishing the ${RBCG_MANOR_BASE_LETTRINE} that pays for everything, and provisioning the first ${RBCG_DEPOT_BASE_LETTRINE} beneath it."

  # Foundry — registry artifact lifecycle (rbw-f, UPPER=mutates GAR, lower=read/local)
  buz_group "rbw-f" "Foundry — Registry artifact lifecycle"
  z_mod="rbf0/rbfd0_cli.sh"
  buz_enroll "${RBCG_ARK_ORDAIN_PEDIMENT}" "${z_mod}"         "rbfdo_ordain" "buz_param1" "${RBCG_ARK_ORDAIN_BASE_LETTRINE} ${RBCG_HALLMARK_BASE}: ${RBCG_ARK_CONJURE_BASE}, ${RBCG_VESSEL_MODE_ANNEX_BASE}, or ${RBCG_ARK_GRAFT_BASE} based on ${RBCG_VESSEL_BASE} mode"
  buz_enroll "${RBCG_ARK_KLUDGE_PEDIMENT}" "rbf0/rbfk_cli.sh" "rbfk_kludge"  "buz_param1" "${RBCG_ARK_KLUDGE_BASE_LETTRINE} a ${RBCG_VESSEL_BASE} image locally for development"
  z_mod="rbf0/rbfl0_cli.sh"
  buz_enroll "${RBCG_ARK_ABJURE_PEDIMENT}"     "${z_mod}" "rbfld_abjure" "buz_param1" "${RBCG_ARK_ABJURE_BASE_LETTRINE} a ${RBCG_HALLMARK_BASE} (delete artifacts from GAR)"
  buz_enroll "${RBCG_HALLMARK_TALLY_PEDIMENT}" "${z_mod}" "rbfln_tally"  "buz_none"   "${RBCG_HALLMARK_TALLY_BASE_LETTRINE} ${RBCG_HALLMARK_PLURAL} by health state"
  z_mod="rbf0/rbfv0_cli.sh"
  buz_enroll "${RBCG_DIRECTOR_VOUCH_PEDIMENT}" "${z_mod}" "rbfvb_batch_vouch" "buz_none" "Mode-aware ${RBCG_ARK_VOUCH_BASE}: SLSA (${RBCG_ARK_CONJURE_BASE}), digest-pin (${RBCG_VESSEL_MODE_ANNEX_BASE}), ${RBCG_ARK_GRAFT_PAST_VERSAL} (${RBCG_ARK_GRAFT_BASE})"
  z_mod="rbf0/rbfr_cli.sh"
  buz_enroll "${RBCG_ARK_SUMMON_PEDIMENT}" "${z_mod}" "rbfr_summon" "buz_param1" "${RBCG_ARK_SUMMON_BASE_LETTRINE} ${RBCG_ARK_VOUCH_PAST} ${RBCG_HALLMARK_BASE} image locally"
  z_mod="rbf0/rbfc0_cli.sh"
  buz_enroll "${RBCG_ARK_PLUMB_FULL_PEDIMENT}"    "${z_mod}" "rbfcp_plumb_full"    "buz_param1" "Full provenance display (SBOM, build info, Dockerfile)"
  buz_enroll "${RBCG_ARK_PLUMB_COMPACT_PEDIMENT}" "${z_mod}" "rbfcp_plumb_compact" "buz_param1" "Compact provenance summary"
  z_mod="rbf0/rbfh_cli.sh"
  buz_enroll "${RBCG_RBFH_CHECK_PEDIMENT}"        "${z_mod}" "rbfh_check"        "buz_param1" "Checks one Dockerfile, named by its path, against the FROM-line contract of rbfh_dockerfile_check, and fails where it does not hold."
  buz_enroll "${RBCG_RBFH_CHECK_VESSEL_PEDIMENT}" "${z_mod}" "rbfh_check_vessel" "buz_param1" "Check a ${RBCG_VESSEL_POSSESSIVE} ${RBCG_ARK_CONJURE_BASE} Dockerfile against the FROM-line hygiene contract"

  # Ifrit — attack binary (rbw-I)
  buz_group "rbw-I" "Ifrit — Attack binary"
  z_mod="rbo0/rbob_cli.sh"
  buz_enroll "${RBCG_RBOB_IFRIT_SORTIE_PEDIMENT}" "${z_mod}" "rbob_ifrit_sortie" "buz_imprint" "Runs the Ifrit adjutant inside the ${RBCG_BOTTLE_BASE_LETTRINE} Container of a running Crucible, handing it the arguments it is given, so each ${RBCG_SORTIE_BASE_LETTRINE} on the roster is mounted against the ${RBCG_SENTRY_BASE_LETTRINE} Container from inside. It answers with the adjutant's own exit status."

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
  buz_group "rbw-i" "Image — Container image operations"
  z_mod="rbf0/rbfl0_cli.sh"
  buz_enroll "${RBCG_RBFLN_LIST_PEDIMENT}"              "${z_mod}" "rbfln_list"            "buz_param1" "Lists what the Artifact Registry holds by raw path, as the ${RBCG_DIRECTOR_BASE_LETTRINE}: with no path, the top namespaces; with a prefix, its children; with a whole package, its tags and versions. It assumes no kind of content, so leftovers and legacy paths read as readily as current ones, and it refuses an image reference, which ${RBCG_RBSGO_IMAGE_RETRIEVE_MASCARON} and ${RBCG_RBSGO_IMAGE_DELETE_MASCARON} take instead."
  buz_enroll "${RBCG_IMAGE_RETRIEVE_LOCATOR_PEDIMENT}"  "${z_mod}" "rbflw_wrest"           "buz_param1" "Wrest any image from registry by raw ref (path-polymorphic)"
  buz_enroll "${RBCG_IMAGE_DELETE_LOCATOR_PEDIMENT}"    "${z_mod}" "rbfld_jettison"        "buz_param1" "Jettison any image tag/version from registry by raw ref (path-polymorphic)"
  buz_enroll "${RBCG_IMAGE_REKON_PEDIMENT}"             "${z_mod}" "rbfln_rekon_hallmark"  "buz_param1" "List ${RBCG_ARK_BASE} basenames present under a ${RBCG_HALLMARK_POSSESSIVE} GAR subtree"
  buz_enroll "${RBCG_IMAGE_AUDIT_PEDIMENT}"             "${z_mod}" "rbfln_audit_hallmarks" "buz_none"   "Audit ${RBCG_HALLMARK_PLURAL} — list all ${RBCG_HALLMARK_BASE} identifiers"
  buz_enroll "${RBCG_IMAGE_RETRIEVE_HALLMARK_PEDIMENT}" "${z_mod}" "rbflw_wrest"           "buz_param1" "Wrest a ${RBCG_HALLMARK_BASE} image from registry"
  buz_enroll "${RBCG_IMAGE_DELETE_HALLMARK_PEDIMENT}"   "${z_mod}" "rbfld_jettison"        "buz_param1" "Jettison a ${RBCG_HALLMARK_BASE} image tag from registry"

  # Marshal — lifecycle (rbw-M)
  buz_group "rbw-M" "Marshal — Lifecycle"
  buz_enroll "${RBCG_RBLM_ZERO_PEDIMENT}"  "rbl0/rblm_cli.sh" "rblm_zero"  "buz_param1" "Returns this tree's regimes to their blank template, the starting state the release qualification ladder expects. It takes the intended tree's directory name and refuses, before asking for any confirmation, wherever that is not the tree it runs in; it leaves the ${RBCG_PAYOR_BASE_LETTRINE} identity standing."
  buz_enroll "${RBCG_RBLM_FEIGN_PEDIMENT}" "rbl0/rblm_cli.sh" "rblm_feign" "buz_none"   "Writes visibly false stand-ins over the site fields a lustrated tree left blank, on the probe branch only, so the candidate can validate and run its own tests from a consumer's seat. Every value is invented, never borrowed from a live ${BUBG_STATION_BASE}."

  # Nameplate — cross-nameplate operations (rbw-n)
  buz_group "rbw-n" "${RBCG_NAMEPLATE_BASE_LETTRINE} — Cross-${RBCG_NAMEPLATE_BASE} operations"
  z_mod="rbr0/rbrn_cli.sh"
  buz_enroll "${RBCG_RBRN_LIST_PEDIMENT}"       "${z_mod}" "rbrn_list"   "buz_none"   "List all ${RBCG_NAMEPLATE_PLURAL}"
  buz_enroll "${RBCG_RBRN_SURVEY_PEDIMENT}"     "${z_mod}" "rbrn_survey" "buz_none"   "Survey ${RBCG_NAMEPLATE_BASE} status"
  buz_enroll "${RBCG_RBRN_AUDIT_PEDIMENT}"      "${z_mod}" "rbrn_audit"  "buz_none"   "Validate all ${RBCG_NAMEPLATE_PLURAL}"
  buz_enroll "${RBCG_NAMEPLATE_MITRE_PEDIMENT}" "${z_mod}" "rbrn_mitre"  "buz_param1" "${RBCG_NAMEPLATE_MITRE_BASE_LETTRINE} a freshly-built ${RBCG_HALLMARK_BASE} into a ${RBCG_NAMEPLATE_POSSESSIVE} RBRN_*_HALLMARK (express-or-chain; args: field ${RBCG_BOTTLE_BASE}|${RBCG_SENTRY_BASE} [${RBCG_HALLMARK_BASE}])"

  # Regime — config files (rbw-r)
  buz_group "rbw-r" "Regime — Config files"
  z_mod="rbr0/rbrn_cli.sh"
  buz_enroll "${RBCG_RBRN_RENDER_PEDIMENT}"   "${z_mod}" "rbrn_render"   "buz_param1" "The RBK Render of one ${RBCG_NAMEPLATE_BASE_LETTRINE}, named by its Moniker: validates its RBRN Regime first, refusing a file that fails as its RBK Validate refuses it, then displays every field."
  buz_enroll "${RBCG_RBRN_VALIDATE_PEDIMENT}" "${z_mod}" "rbrn_validate" "buz_param1" "The RBK Validate of one ${RBCG_NAMEPLATE_BASE_LETTRINE}, named by its Moniker: checks every field of its RBRN Regime against its declared type and constraints, and fails where one does not hold."
  z_mod="rbr0/rbrv_cli.sh"
  buz_enroll "${RBCG_RBRV_LIST_PEDIMENT}"     "${z_mod}" "rbrv_list"     "buz_none"   "List available ${RBCG_VESSEL_BASE} sigils"
  buz_enroll "${RBCG_RBRV_RENDER_PEDIMENT}"   "${z_mod}" "rbrv_render"   "buz_param1" "The RBK Render of one ${RBCG_VESSEL_BASE_LETTRINE}, named by its sigil: validates its RBRV Regime first, refusing a file that fails as its RBK Validate refuses it, then displays every field."
  buz_enroll "${RBCG_RBRV_VALIDATE_PEDIMENT}" "${z_mod}" "rbrv_validate" "buz_param1" "The RBK Validate of one ${RBCG_VESSEL_BASE_LETTRINE}, named by its sigil: checks every field of its RBRV Regime against its declared type and constraints, and fails where one does not hold."
  z_mod="rbf0/rbfl0_cli.sh"
  buz_enroll "${RBCG_DIRECTOR_YOKE_PEDIMENT}"   "${z_mod}" "rbfly_yoke"   "buz_param1" "${RBCG_DIRECTOR_YOKE_BASE_LETTRINE} a reliquary touchmark into every ${RBCG_VESSEL_POSSESSIVE} rbrv.env (wildcard fan-out)"
  buz_enroll "${RBCG_DIRECTOR_ANOINT_PEDIMENT}" "${z_mod}" "rbfla_anoint" "buz_param1" "${RBCG_DIRECTOR_ANOINT_BASE_LETTRINE} a ${RBCG_ARK_GRAFT_BASE} ${RBCG_VESSEL_BASE} with the previous build's ${RBCG_HALLMARK_BASE} (rewrites RBRV_GRAFT_IMAGE from chained facts)"
  buz_enroll "${RBCG_DIRECTOR_FEOFF_PEDIMENT}"  "${z_mod}" "rbflf_feoff"  "buz_param1" "${RBCG_DIRECTOR_FEOFF_BASE_LETTRINE} a ${RBCG_ARK_CONJURE_BASE} ${RBCG_VESSEL_BASE} - elect its base anchor from a bole ${RBCG_LODE_BASE_LETTRINE} touchmark (express-or-chain)"
  z_mod="rbr0/rbrr_cli.sh"
  buz_enroll "${RBCG_RBRR_RENDER_PEDIMENT}"   "${z_mod}" "rbrr_render"   "buz_none" "The RBK Render of the RBRR Regime: validates first, refusing a file that fails as its RBK Validate refuses it, then displays every field as the repository holds it."
  buz_enroll "${RBCG_RBRR_VALIDATE_PEDIMENT}" "${z_mod}" "rbrr_validate" "buz_none" "The RBK Validate of the RBRR Regime: checks every field against its declared type and constraints, and fails where one does not hold."
  z_mod="rbf0/rbfl0_cli.sh"
  buz_enroll "${RBCG_DIRECTOR_SEISE_PEDIMENT}" "${z_mod}" "rbfls_seise" "buz_param1" "${RBCG_DIRECTOR_SEISE_BASE_LETTRINE} the repo substrate reliquary - elect the reliquary the ${RBCG_VESSEL_BASE}-less substrate captures (${RBCG_LODE_UNDERPIN_BASE}, ${RBCG_LODE_IMMURE_BASE}) resolve tools from (express-or-chain)"
  z_mod="rbr0/rbrd_cli.sh"
  buz_enroll "${RBCG_RBRD_RENDER_PEDIMENT}"   "${z_mod}" "rbrd_render"   "buz_none" "The RBK Render of the RBRD Regime: validates first, refusing a file that fails as its RBK Validate refuses it, then displays every field as the repository holds it."
  buz_enroll "${RBCG_RBRD_VALIDATE_PEDIMENT}" "${z_mod}" "rbrd_validate" "buz_none" "The RBK Validate of the RBRD Regime: checks every field against its declared type and constraints, and fails where one does not hold."
  # The tripwire pair dispatches into the payor module — the standalone
  # absent-tripwire recovery self-authenticates as Payor (see rbgp_payor.sh),
  # so rbrd_cli.sh stays a pure local regime CLI.
  z_mod="rbg0/rbgp_cli.sh"
  buz_enroll "${RBCG_RBGP_INCUSE_PEDIMENT}"  "${z_mod}" "rbgp_incuse"  "buz_none" "Writes the RBRD Tripwire image into the registry on its own, the recovery for a ${RBCG_DEPOT_BASE_LETTRINE} whose tripwire is missing; it authenticates as the ${RBCG_PAYOR_BASE_LETTRINE} itself, needing no credential in hand."
  buz_enroll "${RBCG_RBGP_COLLATE_PEDIMENT}" "${z_mod}" "rbgp_collate" "buz_none" "Collate local rbrd.env against the incused tripwire standalone (self-authenticates as ${RBCG_PAYOR_BASE_LETTRINE})"
  z_mod="rbr0/rbrp_cli.sh"
  buz_enroll "${RBCG_RBRP_RENDER_PEDIMENT}"   "${z_mod}" "rbrp_render"   "buz_none" "The RBK Render of the RBRP Regime: validates first, refusing a file that fails as its RBK Validate refuses it, then displays every field as the repository holds it."
  buz_enroll "${RBCG_RBRP_VALIDATE_PEDIMENT}" "${z_mod}" "rbrp_validate" "buz_none" "The RBK Validate of the RBRP Regime: checks every field against its declared type and constraints, and fails where one does not hold."
  z_mod="rbr0/rbrf_cli.sh"
  buz_enroll "${RBCG_RBRF_RENDER_PEDIMENT}"   "${z_mod}" "rbrf_render"   "buz_none" "The RBK Render of the RBRF Regime of the active ${RBCG_FOEDUS_BASE_LETTRINE}: validates first, refusing a file that fails as its RBK Validate refuses it, then displays every field as the repository holds it."
  buz_enroll "${RBCG_RBRF_VALIDATE_PEDIMENT}" "${z_mod}" "rbrf_validate" "buz_none" "The RBK Validate of the RBRF Regime of the active ${RBCG_FOEDUS_BASE_LETTRINE}: checks every field against its declared type and constraints, and fails where one does not hold."
  z_mod="rbr0/rbrw_cli.sh"
  buz_enroll "${RBCG_RBRW_RENDER_PEDIMENT}"   "${z_mod}" "rbrw_render"   "buz_none" "The RBK Render of the RBRW Regime: validates first, refusing a file that fails as its RBK Validate refuses it, then displays every field as the repository holds it."
  buz_enroll "${RBCG_RBRW_VALIDATE_PEDIMENT}" "${z_mod}" "rbrw_validate" "buz_none" "The RBK Validate of the RBRW Regime: checks every field against its declared type and constraints, and fails where one does not hold."
  z_mod="rbr0/rbro_cli.sh"
  buz_enroll "${RBCG_RBRO_RENDER_PEDIMENT}"   "${z_mod}" "rbro_render"   "buz_none" "The RBK Render of the RBRO Regime: validates first, refusing a file that fails as its RBK Validate refuses it, then displays every field as the ${BUBG_STATION_BASE} holds it."
  buz_enroll "${RBCG_RBRO_VALIDATE_PEDIMENT}" "${z_mod}" "rbro_validate" "buz_none" "The RBK Validate of the RBRO Regime: checks every field against its declared type and constraints, and fails where one does not hold."

  # Theurge — test infrastructure (rbw-t). One pipeline: the theurge engine
  # (build/test/run/suite/single) dispatches through rbw_workbench like every
  # other rbw command — no second workbench. Suites fold the former
  # tP/tS/tT into rbw-ts imprints (gauntlet/skirmish/siege).
  buz_group "rbw-t" "Theurge — Test infrastructure"
  z_mod="rbt0/rbte_cli.sh"
  # Build/Test carry the buz_imprint channel solely to forward the caller's
  # args ("$@"); the 2-segment filename leaves BURD_TOKEN_3 empty, so no folio
  # is consumed. (buz_none would drop the args; buz_param1 would eat the first.)
  buz_enroll "${RBCG_RBTE_BUILD_PEDIMENT}"        "${z_mod}" "rbte_build"        "buz_imprint" "Builds the Theurge crate, first regenerating the files derived from the door registry, so the test engine every other door here runs is current."
  buz_enroll "${RBCG_RBTE_TEST_PEDIMENT}"         "${z_mod}" "rbte_test"         "buz_imprint" "Runs the unit tests of the Theurge crate itself, the engine's own checks, which need no container runtime and no cloud credential."
  buz_enroll "${RBCG_RBTE_LINT_PEDIMENT}"         "${z_mod}" "rbte_lint"         "buz_none"    "Lints the test engine's crate with every lint held to a warning, refusing only on a call the repository's lint list bars."
  buz_enroll "${RBCG_RBTE_CLEAN_PEDIMENT}"        "${z_mod}" "rbte_clean"        "buz_none"    "Removes the test engine's build output, so the next door that builds starts from nothing."
  buz_enroll "${RBCG_RBTE_FORMAT_CHECK_PEDIMENT}" "${z_mod}" "rbte_format_check" "buz_none"    "Checks every crate this repository tracks against rustfmt, changing nothing."
  buz_enroll "${RBCG_RBTE_FORMAT_PEDIMENT}"       "${z_mod}" "rbte_format"       "buz_none"    "Formats every crate this repository tracks in place under rustfmt, refusing an uncommitted tree."
  buz_enroll "${RBCG_RBTE_SUITE_PEDIMENT}"        "${z_mod}" "rbte_suite"        "buz_imprint" "Runs one named suite of fixtures, the suite chosen by the ${BUBG_TABTARGET_POSSESSIVE} file name, building the Theurge first; each Stratum of suites asks more of the ${BUBG_STATION_BASE} than the one beneath it."
  buz_enroll "${RBCG_RBTE_RUN_PEDIMENT}"          "${z_mod}" "rbte_run"          "buz_param1"  "Runs one named fixture whole: the setup its wrapper declares, every Case in it, and the teardown."
  buz_enroll "${RBCG_RBTE_SINGLE_PEDIMENT}"       "${z_mod}" "rbte_single"       "buz_param1"  "Runs one Case of a fixture against a Crucible that already stands ${RBCG_CHARGE_PAST_LETTRINE}, setting up and tearing down nothing; named with less, it lists the fixtures, or one fixture's cases."
  buz_enroll "${RBCG_RBTE_DOWSE_PEDIMENT}"        "${z_mod}" "rbte_dowse"        "buz_none"    "Reads the ${BUBG_STATION_POSSESSIVE} own run logs and reports how long each suite and each fixture has taken, so a run can be budgeted before it starts. It changes nothing."
  # Nihil does nothing by design — theurge-internal, zero cloud/filesystem side
  # effects. Sole consumer: the calibrant-coverage-* fixtures, which need a real
  # colophon to declare and invoke so the census enforcement has a subject.
  buz_enroll "${RBCG_RBTE_NIHIL_PEDIMENT}" "${z_mod}" "rbte_nihil" "buz_none" "Does nothing at all and exits clean; it exists so the calibrant cases that check door coverage have a door with no side effect to count."
  z_mod="rbq0/rbq_cli.sh"
  buz_enroll "${RBCG_RBQ_FAST_PEDIMENT}"       "${z_mod}" "rbq_fast"       "buz_none" "The quick health check: every ${BUBG_TABTARGET_BASE}, every enrolled colophon and every ${RBCG_NAMEPLATE_BASE_LETTRINE} in order, and the generated files current."
  buz_enroll "${RBCG_RBQ_RELEASE_PEDIMENT}"    "${z_mod}" "rbq_release"    "buz_none" "The full check owed before a release: everything the quick health check covers, then the shell lint over the whole tree and the full test suite."
  buz_enroll "${RBCG_RBQ_SHELLCHECK_PEDIMENT}" "${z_mod}" "rbq_shellcheck" "buz_none" "Runs the shell lint over the tree's bash under the project's own suppressions, and nothing more."

  # Voorloper — the two doors a fresh clone carries for a newcomer (rbw-v):
  # prepare (UPPER: writes the station file, run before any station stands, so
  # its tabtarget carries the no-log word) and leftovers (lower: reads, asking
  # the payor alone and changing nothing).
  buz_group "rbw-v" "Voorloper — Doors that prepare a fresh clone for a newcomer and ask whether a ${RBCG_DEPOT_BASE} under its cloud prefix still stands"
  z_mod="rbl0/rblm_cli.sh"
  buz_enroll "${RBCG_RBLM_VOORLOPER_PREPARE_PEDIMENT}"   "${z_mod}" "rblm_voorloper_prepare"   "buz_none" "Prepares a fresh clone for a newcomer: writes its ${BUBG_STATION_BASE} file, sets the fixed tincture, and validates the ${BUBG_STATION_BASE}."
  buz_enroll "${RBCG_RBLM_VOORLOPER_LEFTOVERS_PEDIMENT}" "${z_mod}" "rblm_voorloper_leftovers" "buz_none" "Asks, through this ${BUBG_STATION_POSSESSIVE} ${RBCG_PAYOR_BASE} credential, whether any ${RBCG_DEPOT_BASE} under this tree's cloud prefix still stands, answering by its exit: 0 where none stands, ${BUBG_BARRED_PSEPHOS} where one does, 1 where it could not ask."

  # Temp paths this module composes: the rest of the file name is appended on use.
  readonly ZRBZ_TEMP_PREFIX="${BURD_TEMP_DIR}/rbz_"

  readonly ZRBZ_KINDLED=1
}

######################################################################
# Rust const projection (machine names and budgets → RBTGEC_)

# rbz_emit_consts() - Emit the complete generated consts file to stdout.
# The single producer of rbtgec_consts.rs content, shared by the theurge build
# (rbz_generate_consts), rbq's freshness gate, and the release sterilizer, so no
# two of them can ever diverge. Three sections under one banner: the rbcc
# single-homed set, the rbpc freehold test-rig set, and the rbgc propagation
# budget. It carries no colophon: the theurge cites those from its own breviary.
# rbcc_emit_consts is reachable here because every caller sources rbcc
# alongside rbz; rbpc_emit_consts and rbgc_emit_consts by the same arrangement.
rbz_emit_consts() {
  zrbz_sentinel

  buc_doc_brief "Prints the whole generated constants file to standard output, writing nothing."
  buc_doc_shown || return 0

  printf '%s\n' "// Generated by the theurge build — rbcc + rbpc + rbgc constants. Do not edit." \
    || buc_die_now "rbz_emit_consts: banner write failed"
  printf '%s\n' "// Regenerate: tt/rbw-tb.Build.sh" || buc_die_now "rbz_emit_consts: banner write failed"
  printf '%s\n' "" || buc_die_now "rbz_emit_consts: separator write failed"
  rbcc_emit_consts || buc_die_now "rbz_emit_consts: rbcc emit failed"
  printf '%s\n' "" || buc_die_now "rbz_emit_consts: separator write failed"
  rbpc_emit_consts || buc_die_now "rbz_emit_consts: rbpc emit failed"
  printf '%s\n' "" || buc_die_now "rbz_emit_consts: separator write failed"
  rbgc_emit_consts || buc_die_now "rbz_emit_consts: rbgc emit failed"
}

# rbz_generate_consts() - Write the generated const file, only on difference.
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
    buc_log_args "Rust consts already up to date: ${z_target}"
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
