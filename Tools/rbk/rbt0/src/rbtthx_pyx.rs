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
// RBTTHX — unit tests for the pyx link-anchor judgment. Every text is planted
// in memory: no case writes a violation into the repository.

use std::collections::BTreeMap;

use super::rbtchx_pyx::{
    zrbtchx_Finding,
    zrbtchx_LinkCall,
    zrbtchx_Reference,
    zrbtchx_anchor_judgment,
    zrbtchx_link_calls,
    zrbtchx_references,
    zrbtchx_ruled_form,
    ZRBTCHX_ANCHOR_GLOSSARY,
    ZRBTCHX_ANCHOR_README, //
};

/// The common vocabulary's path, where the kit's link table stands.
const ZRBTTHX_TABLE: &str = "Tools/rbk/rby0/rbyc_common.sh";

/// A handbook's path: a file other than the link table.
const ZRBTTHX_HANDBOOK: &str = "Tools/rbk/rbh0/rbhozz_planted.sh";

/// Generated constants declaring one linked term's page and fragment, a fragment
/// no page defines, one the README alone defines, and a page that does not stand.
const ZRBTTHX_CONSTANTS: &str = "readonly RBCG_PLINCH_PAGE=\"Tools/rbk/GLOSSARY.md\"\n\
     readonly RBCG_PLINCH_FRAGMENT=\"rb.plinch\"\n\
     readonly RBCG_LOST_FRAGMENT=\"rb.lost\"\n\
     readonly RBCG_SECTION_FRAGMENT=\"rb.pavel-stave\"\n\
     readonly RBCG_GONE_PAGE=\"Tools/rbk/GONE.md\"\n";

/// A README defining a section's id alone, its term's link opening the glossary.
const ZRBTTHX_README: &str = "<a id=\"rb.pavel-stave\"></a>\n## Pavel Stave\n\nSee [the plinch](Tools/rbk/GLOSSARY.md#rb.plinch).\n";

/// A glossary page defining the one term and linking to it from its own text.
const ZRBTTHX_GLOSSARY: &str =
    "<a id=\"rb.plinch\"></a>\n**Plinch**\n\nSee [the plinch](#rb.plinch).\n";

/// A link-table line citing the constants, as the kit spells one.
const ZRBTTHX_GOOD_CALL: &str = "  buym_link_yawp \"${RBYC_DOCS_BASE}/${RBCG_PLINCH_PAGE}\" \"${RBCG_PLINCH_FRAGMENT}\" \"Plinch\"; local -r z_plinch=\"${z_buym_yelp}\"\n";

fn zrbtthx_sources(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(path, text)| (path.to_string(), text.to_string()))
        .collect()
}

/// The judgment's findings over the given sources and the two pages' texts.
fn zrbtthx_judge(
    sources: &[(&str, &str)],
    readme: &str,
    glossary: &str,
    constants: &str,
) -> Vec<zrbtchx_Finding> {
    let pages = BTreeMap::from([
        (ZRBTCHX_ANCHOR_README.to_string(), readme.to_string()),
        (ZRBTCHX_ANCHOR_GLOSSARY.to_string(), glossary.to_string()),
    ]);
    zrbtchx_anchor_judgment(&zrbtthx_sources(sources), &pages, constants).0
}

/// The findings over an agreeing link table beside one planted handbook line.
fn zrbtthx_judge_call(call: &str) -> Vec<zrbtchx_Finding> {
    zrbtthx_judge(
        &[(ZRBTTHX_TABLE, ZRBTTHX_GOOD_CALL), (ZRBTTHX_HANDBOOK, call)],
        ZRBTTHX_README,
        ZRBTTHX_GLOSSARY,
        ZRBTTHX_CONSTANTS,
    )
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
        ZRBTTHX_GLOSSARY,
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
    let findings = zrbtthx_judge_call(
        "  buym_link_yawp \"${RBYC_DOCS_BASE}/${RBCG_PLINCH_PAGE}\" \"${RBCG_LOST_FRAGMENT}\" \"Lost\"\n",
    );
    zrbtthx_one_refusal(&findings, ZRBTTHX_HANDBOOK, "\"rb.lost\", which no id");
    assert_eq!(findings[0].line, 1, "the refusal names the call's line");
}

/// The README defines the fragment and the page the call opens does not, so a
/// judgment against any page but the opened one would pass it.
#[test]
fn rbtthx_refuses_fragment_standing_on_another_page_alone() {
    let findings = zrbtthx_judge_call(
        "  buym_link_yawp \"${RBYC_DOCS_BASE}/${RBCG_PLINCH_PAGE}\" \"${RBCG_SECTION_FRAGMENT}\" \"Section\"\n",
    );
    zrbtthx_one_refusal(
        &findings,
        ZRBTTHX_HANDBOOK,
        "\"rb.pavel-stave\", which no id Tools/rbk/GLOSSARY.md defines",
    );
}

#[test]
fn rbtthx_refuses_page_that_does_not_stand() {
    let findings = zrbtthx_judge_call(
        "  buym_link_yawp \"${RBYC_DOCS_BASE}/${RBCG_GONE_PAGE}\" \"${RBCG_PLINCH_FRAGMENT}\" \"Plinch\"\n",
    );
    zrbtthx_one_refusal(
        &findings,
        ZRBTTHX_HANDBOOK,
        "opens page \"Tools/rbk/GONE.md\", which does not stand",
    );
}

#[test]
fn rbtthx_refuses_page_spelled_by_hand() {
    let findings = zrbtthx_judge_call(
        "  buym_link_yawp \"${RBYC_DOCS_BASE}/README.md\" \"${RBCG_PLINCH_FRAGMENT}\" \"Plinch\"\n",
    );
    zrbtthx_one_refusal(
        &findings,
        ZRBTTHX_HANDBOOK,
        "spells its page \"README.md\" by hand",
    );
}

#[test]
fn rbtthx_refuses_id_off_ruled_form() {
    let glossary = format!(
        "{}<a id=\"Plinch\"></a>\n**Plinch, spelled the old way**\n",
        ZRBTTHX_GLOSSARY, //
    );
    let findings = zrbtthx_judge(
        &[(ZRBTTHX_TABLE, ZRBTTHX_GOOD_CALL)],
        ZRBTTHX_README,
        &glossary,
        ZRBTTHX_CONSTANTS,
    );
    zrbtthx_one_refusal(
        &findings,
        ZRBTCHX_ANCHOR_GLOSSARY,
        "defines anchor \"Plinch\", off the ruled form",
    );
}

#[test]
fn rbtthx_refuses_fragment_off_ruled_form() {
    let constants = "readonly RBCG_PLINCH_PAGE=\"Tools/rbk/GLOSSARY.md\"\nreadonly RBCG_PLINCH_FRAGMENT=\"rb.Plinch\"\n";
    let glossary =
        "<a id=\"rb.plinch\"></a>\n<a id=\"rb.Plinch\"></a>\nSee [the plinch](#rb.plinch).\n";
    let findings = zrbtthx_judge(
        &[(ZRBTTHX_TABLE, ZRBTTHX_GOOD_CALL)],
        ZRBTTHX_README,
        glossary,
        constants,
    );
    assert!(
        findings.iter().any(|f| f.file == ZRBTTHX_TABLE
            && f.detail
                .contains("carries fragment \"rb.Plinch\", off the ruled form")),
        "a fragment off the ruled form must be refused at its call: {:?}",
        findings, //
    );
}

#[test]
fn rbtthx_refuses_hand_spelled_name_outside_table() {
    let findings = zrbtthx_judge_call(
        "  buym_link_yawp \"${RBYC_DOCS_BASE}/${RBCG_PLINCH_PAGE}\" \"rb.plinch\" \"Plinch\"\n",
    );
    zrbtthx_one_refusal(
        &findings,
        ZRBTTHX_HANDBOOK,
        "spells its anchor \"rb.plinch\" by hand",
    );
}

#[test]
fn rbtthx_refuses_undeclared_constant() {
    let findings = zrbtthx_judge_call(
        "  buym_link_yawp \"${RBYC_DOCS_BASE}/${RBCG_PLINCH_PAGE}\" \"${RBCG_NOWHERE_FRAGMENT}\" \"Nowhere\"\n",
    );
    zrbtthx_one_refusal(
        &findings,
        ZRBTTHX_HANDBOOK,
        "\"RBCG_NOWHERE_FRAGMENT\", which",
    );
}

/// A page's own reference and the README's reference into the glossary page are
/// each held to the page they open.
#[test]
fn rbtthx_refuses_page_reference_no_id_equals() {
    let lost = "See [the lost](#rb.lost).\n";
    let astray = "See [the section](Tools/rbk/GLOSSARY.md#rb.pavel-stave).\n";
    let gone = "See [the gone](Tools/rbk/GONE.md#rb.plinch).\n";
    for (readme_tail, glossary_tail, file, words) in [
        (
            "",
            lost,
            ZRBTCHX_ANCHOR_GLOSSARY,
            "\"rb.lost\", which no id",
        ),
        (lost, "", ZRBTCHX_ANCHOR_README, "\"rb.lost\", which no id"),
        (
            astray,
            "",
            ZRBTCHX_ANCHOR_README,
            "\"rb.pavel-stave\", which no id Tools/rbk/GLOSSARY.md defines",
        ),
        (
            gone,
            "",
            ZRBTCHX_ANCHOR_README,
            "\"Tools/rbk/GONE.md\", which",
        ),
    ] {
        let readme = format!(
            "{}{}",
            ZRBTTHX_README,
            readme_tail, //
        );
        let glossary = format!(
            "{}{}",
            ZRBTTHX_GLOSSARY,
            glossary_tail, //
        );
        let findings = zrbtthx_judge(
            &[(ZRBTTHX_TABLE, ZRBTTHX_GOOD_CALL)],
            &readme,
            &glossary,
            ZRBTTHX_CONSTANTS,
        );
        zrbtthx_one_refusal(&findings, file, words);
    }
}

#[test]
fn rbtthx_refuses_when_no_call_is_found() {
    let findings = zrbtthx_judge(
        &[(ZRBTTHX_TABLE, "# no call here\n")],
        ZRBTTHX_README,
        ZRBTTHX_GLOSSARY,
        ZRBTTHX_CONSTANTS,
    );
    zrbtthx_one_refusal(&findings, "Tools/rbk", "the extractor matched nothing");
}

#[test]
fn rbtthx_refuses_page_carrying_no_reference() {
    let findings = zrbtthx_judge(
        &[(ZRBTTHX_TABLE, ZRBTTHX_GOOD_CALL)],
        "<a id=\"rb.pavel-stave\"></a>\n## Pavel Stave\n",
        ZRBTTHX_GLOSSARY,
        ZRBTTHX_CONSTANTS,
    );
    zrbtthx_one_refusal(
        &findings,
        ZRBTCHX_ANCHOR_README,
        "the extractor matched nothing",
    );
}

#[test]
fn rbtthx_references_read_the_page_each_opens() {
    let text = "[a](#rb.a) [b](../../README.md#rb.b) [c](NOTES.md#rb.c)\n\
                [no fragment](../../README.md) [outside](https://example.com/x#rb.d)\n";
    let reference = |page: &str, fragment: &str| zrbtchx_Reference {
        page: page.to_string(),
        fragment: fragment.to_string(),
    };
    let read: Vec<zrbtchx_Reference> = zrbtchx_references(ZRBTCHX_ANCHOR_GLOSSARY, text)
        .into_iter()
        .collect();
    assert_eq!(
        read,
        vec![
            reference(ZRBTCHX_ANCHOR_README, "rb.b"),
            reference(ZRBTCHX_ANCHOR_GLOSSARY, "rb.a"),
            reference("Tools/rbk/NOTES.md", "rb.c"), //
        ],
    );
}

#[test]
fn rbtthx_link_calls_read_command_words_alone() {
    let text = "# buym_link_yawp \"a\" \"rb.comment\"\n\
                x=buym_link_yawp_other\n\
                if true; then buym_link_yawp \"u\" \"${RBCG_PLINCH_FRAGMENT}\"; fi\n\
                buym_link_yawp\n";
    assert_eq!(
        zrbtchx_link_calls(text),
        vec![
            zrbtchx_LinkCall {
                line: 3,
                page: "u".to_string(),
                fragment: "${RBCG_PLINCH_FRAGMENT}".to_string(),
            }, //
        ],
    );
}

#[test]
fn rbtthx_link_call_without_second_argument_is_refused() {
    let findings =
        zrbtthx_judge_call("  buym_link_yawp \"${RBYC_DOCS_BASE}/${RBCG_PLINCH_PAGE}\"\n");
    zrbtthx_one_refusal(&findings, ZRBTTHX_HANDBOOK, "by hand");
}

#[test]
fn rbtthx_ruled_form_reads_cipher_mark_and_hyphened_lowercase() {
    for good in [
        "rb.plinch",
        "rb.rbrr",
        "rb.a1",
        "rb.pavel-plinch",
        "rb.pavel-plinch-a1",
    ] {
        assert!(
            zrbtchx_ruled_form(good),
            "{} must stand in the ruled form",
            good
        );
    }
    for bad in [
        "rb.",
        "rb.Plinch",
        "rb-plinch",
        "Plinch",
        "plinch",
        "jj.plinch",
        "rb.-plinch",
        "rb.plinch-",
        "rb.pavel--plinch",
        "rb.-",
        "rb.pavel.plinch",
        "rb.pavel_plinch",
        "",
    ] {
        assert!(
            !zrbtchx_ruled_form(bad),
            "{} must stand off the ruled form",
            bad
        );
    }
}
