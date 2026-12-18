// Copyright 2026 Scale Invariant, Inc.
// SPDX-License-Identifier: Apache-2.0
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// Author: Brad Hyslop <bhyslop@scaleinvariant.org>
//
// RBTTHX — unit tests for the pyx README-anchor judgment. Every text is planted
// in memory: no case writes a violation into the repository.

use super::rbtchx_pyx::{
    zrbtchx_Finding,
    zrbtchx_LinkCall,
    zrbtchx_anchor_judgment,
    zrbtchx_link_calls,
    zrbtchx_ruled_form, //
};

/// The common vocabulary's path, where the kit's link table stands.
const ZRBTTHX_TABLE: &str = "Tools/rbk/rby0/rbyc_common.sh";

/// A handbook's path: a file other than the link table.
const ZRBTTHX_HANDBOOK: &str = "Tools/rbk/rbh0/rbhozz_planted.sh";

/// Generated constants declaring one linked term's page and fragment.
const ZRBTTHX_CONSTANTS: &str = "readonly RBCG_DEPOT_PAGE=\"README.md\"\n\
                                 readonly RBCG_DEPOT_FRAGMENT=\"rb.depot\"\n\
                                 readonly RBCG_LOST_FRAGMENT=\"rb.lost\"\n";

/// A README defining the one id and linking to it from its own text.
const ZRBTTHX_README: &str = "<a id=\"rb.depot\"></a>\n**Depot**\n\nSee [the depot](#rb.depot).\n";

/// A link-table line citing the constants, as the kit spells one.
const ZRBTTHX_GOOD_CALL: &str = "  buym_link_yawp \"${RBYC_DOCS_BASE}/${RBCG_DEPOT_PAGE}\" \"${RBCG_DEPOT_FRAGMENT}\" \"Depot\"; local -r z_depot=\"${z_buym_yelp}\"\n";

fn zrbtthx_sources(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(path, text)| (path.to_string(), text.to_string()))
        .collect()
}

/// The judgment's findings over the given sources and texts.
fn zrbtthx_judge(sources: &[(&str, &str)], readme: &str, constants: &str) -> Vec<zrbtchx_Finding> {
    zrbtchx_anchor_judgment(&zrbtthx_sources(sources), readme, constants).0
}

/// Exactly one finding stands, in `file`, its detail carrying `words`.
fn zrbtthx_one_refusal(findings: &[zrbtchx_Finding], file: &str, words: &str) {
    assert_eq!(
        findings.len(),
        1,
        "exactly one refusal is owed: {:?}",
        findings, //
    );
    assert_eq!(findings[0].file, file, "the refusal names the wrong file");
    assert!(
        findings[0].detail.contains(words),
        "the refusal lacks {:?}: {:?}",
        words,
        findings[0].detail, //
    );
}

#[test]
fn rbtthx_agreeing_tree_passes() {
    let findings = zrbtthx_judge(
        &[(ZRBTTHX_TABLE, ZRBTTHX_GOOD_CALL)],
        ZRBTTHX_README,
        ZRBTTHX_CONSTANTS,
    );
    assert!(
        findings.is_empty(),
        "an agreeing tree must pass: {:?}",
        findings
    );
}

#[test]
fn rbtthx_refuses_fragment_no_id_equals() {
    let call = "  buym_link_yawp \"${RBYC_DOCS_BASE}/${RBCG_DEPOT_PAGE}\" \"${RBCG_LOST_FRAGMENT}\" \"Lost\"\n";
    let findings = zrbtthx_judge(
        &[(ZRBTTHX_TABLE, ZRBTTHX_GOOD_CALL), (ZRBTTHX_HANDBOOK, call)],
        ZRBTTHX_README,
        ZRBTTHX_CONSTANTS,
    );
    zrbtthx_one_refusal(&findings, ZRBTTHX_HANDBOOK, "\"rb.lost\", which no id");
    assert_eq!(findings[0].line, 1, "the refusal names the call's line");
}

#[test]
fn rbtthx_refuses_id_off_ruled_form() {
    let readme = format!(
        "{}<a id=\"Depot\"></a>\n**Depot, spelled the old way**\n",
        ZRBTTHX_README, //
    );
    let findings = zrbtthx_judge(
        &[(ZRBTTHX_TABLE, ZRBTTHX_GOOD_CALL)],
        &readme,
        ZRBTTHX_CONSTANTS,
    );
    zrbtthx_one_refusal(
        &findings,
        "README.md",
        "defines anchor \"Depot\", off the ruled form",
    );
}

#[test]
fn rbtthx_refuses_fragment_off_ruled_form() {
    let constants =
        "readonly RBCG_DEPOT_PAGE=\"README.md\"\nreadonly RBCG_DEPOT_FRAGMENT=\"rb.Depot\"\n";
    let readme = "<a id=\"rb.depot\"></a>\n<a id=\"rb.Depot\"></a>\nSee [the depot](#rb.depot).\n";
    let findings = zrbtthx_judge(&[(ZRBTTHX_TABLE, ZRBTTHX_GOOD_CALL)], readme, constants);
    assert!(
        findings.iter().any(|f| f.file == ZRBTTHX_TABLE
            && f.detail
                .contains("carries fragment \"rb.Depot\", off the ruled form")),
        "a fragment off the ruled form must be refused at its call: {:?}",
        findings, //
    );
}

#[test]
fn rbtthx_refuses_hand_spelled_name_outside_table() {
    let planted = "  buym_link_yawp \"${RBYC_DOCS_BASE}/README.md\" \"rb.depot\" \"Depot\"\n";
    let findings = zrbtthx_judge(
        &[
            (ZRBTTHX_TABLE, ZRBTTHX_GOOD_CALL),
            (ZRBTTHX_HANDBOOK, planted),
        ],
        ZRBTTHX_README,
        ZRBTTHX_CONSTANTS,
    );
    zrbtthx_one_refusal(
        &findings,
        ZRBTTHX_HANDBOOK,
        "spells its anchor \"rb.depot\" by hand",
    );
}

#[test]
fn rbtthx_refuses_undeclared_constant() {
    let call = "  buym_link_yawp \"${RBYC_DOCS_BASE}/README.md\" \"${RBCG_NOWHERE_FRAGMENT}\" \"Nowhere\"\n";
    let findings = zrbtthx_judge(
        &[(ZRBTTHX_TABLE, ZRBTTHX_GOOD_CALL), (ZRBTTHX_HANDBOOK, call)],
        ZRBTTHX_README,
        ZRBTTHX_CONSTANTS,
    );
    zrbtthx_one_refusal(
        &findings,
        ZRBTTHX_HANDBOOK,
        "\"RBCG_NOWHERE_FRAGMENT\", which",
    );
}

#[test]
fn rbtthx_refuses_readme_reference_no_id_equals() {
    let readme = format!(
        "{}See [the lost](#rb.lost).\n",
        ZRBTTHX_README, //
    );
    let findings = zrbtthx_judge(
        &[(ZRBTTHX_TABLE, ZRBTTHX_GOOD_CALL)],
        &readme,
        ZRBTTHX_CONSTANTS,
    );
    zrbtthx_one_refusal(&findings, "README.md", "\"rb.lost\", which no id");
}

#[test]
fn rbtthx_refuses_when_no_call_is_found() {
    let findings = zrbtthx_judge(
        &[(ZRBTTHX_TABLE, "# no call here\n")],
        ZRBTTHX_README,
        ZRBTTHX_CONSTANTS,
    );
    zrbtthx_one_refusal(&findings, "Tools/rbk", "the extractor matched nothing");
}

#[test]
fn rbtthx_link_calls_read_command_words_alone() {
    let text = "# buym_link_yawp \"a\" \"rb.comment\"\n\
                x=buym_link_yawp_other\n\
                if true; then buym_link_yawp \"u\" \"${RBCG_DEPOT_FRAGMENT}\"; fi\n\
                buym_link_yawp\n";
    assert_eq!(
        zrbtchx_link_calls(text),
        vec![
            zrbtchx_LinkCall {
                line: 3,
                argument: "${RBCG_DEPOT_FRAGMENT}".to_string(),
            }, //
        ],
    );
}

#[test]
fn rbtthx_link_call_without_second_argument_is_refused() {
    let call = "  buym_link_yawp \"${RBYC_DOCS_BASE}/README.md\"\n";
    let findings = zrbtthx_judge(
        &[(ZRBTTHX_TABLE, ZRBTTHX_GOOD_CALL), (ZRBTTHX_HANDBOOK, call)],
        ZRBTTHX_README,
        ZRBTTHX_CONSTANTS,
    );
    zrbtthx_one_refusal(&findings, ZRBTTHX_HANDBOOK, "by hand");
}

#[test]
fn rbtthx_ruled_form_reads_cipher_mark_and_lowercase() {
    for good in ["rb.depot", "rb.rbrr", "rb.a1"] {
        assert!(
            zrbtchx_ruled_form(good),
            "{} must stand in the ruled form",
            good
        );
    }
    for bad in [
        "rb.",
        "rb.Depot",
        "rb-depot",
        "Depot",
        "depot",
        "jj.depot",
        "rb.de-pot",
        "rb.de.pot",
        "",
    ] {
        assert!(
            !zrbtchx_ruled_form(bad),
            "{} must stand off the ruled form",
            bad
        );
    }
}
