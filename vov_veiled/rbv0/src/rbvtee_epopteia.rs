// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// RBVTEE — the landing reading's pure parts: the controls that halt it, the
// landing judgment, the judgment of a page served, the pause between loads, the
// kit's link calls and their bash, the relocation onto the ref read, the JSON
// reader and the election.

use std::path::Path;
use std::time::Duration;

use crate::rbvcee_epopteia::{
    rbvcee_Call,
    rbvcee_Json,
    rbvcee_Kind,
    rbvcee_Reading,
    rbvcee_Refusal,
    rbvcee_Sight,
    rbvcee_calls,
    rbvcee_controls,
    rbvcee_elect,
    rbvcee_glossary_addressed,
    rbvcee_json,
    rbvcee_kind_held,
    rbvcee_kind_judged,
    rbvcee_landed,
    rbvcee_parted,
    rbvcee_pause_before,
    rbvcee_printed,
    rbvcee_quoted,
    rbvcee_readme_judged,
    rbvcee_relocate,
    rbvcee_repository_of,
    rbvcee_script,
    RBVCEE_LOAD_PAUSE,
    RBVCEE_MISSED_EXIT,
    RBVCEE_NOT_README_EXIT,
    RBVCEE_NOWHERE, //
};

/// A reading of `fragment` on a loaded page, its target at `top` (or absent),
/// the page scrolled to `scroll_y`.
fn zrbvtee_reading(fragment: &str, top: Option<i64>, scroll_y: i64) -> rbvcee_Reading {
    rbvcee_Reading {
        url: format!(
            "https://github.com/o/r/blob/main/README.md#{}",
            fragment, //
        ),
        fragment: fragment.to_string(),
        loaded: true,
        found: top.is_some(),
        top,
        scroll_y,
        inner_height: 900,
        heading: "mark-plain-heading".to_string(),
        prefix: "user-content-".to_string(),
        title: "README.md at main".to_string(),
        terms: Vec::new(),
        links: Vec::new(),
    }
}

/// The two controls reading as they must: the heading's link landed by moving
/// the page, the fragment standing nowhere missed.
fn zrbvtee_true_controls() -> (rbvcee_Reading, rbvcee_Reading) {
    (
        zrbvtee_reading("mark-plain-heading", Some(48), 48534),
        zrbvtee_reading(RBVCEE_NOWHERE, None, 0),
    )
}

#[test]
fn rbvtee_true_controls_let_the_reading_go_on() {
    let (positive, negative) = zrbvtee_true_controls();
    assert_eq!(rbvcee_controls(&positive, &negative), Ok(()));
}

#[test]
fn rbvtee_positive_control_missing_halts() {
    let (_, negative) = zrbvtee_true_controls();
    let positive = zrbvtee_reading("mark-plain-heading", Some(48534), 0);
    let refusal = rbvcee_controls(&positive, &negative)
        .expect_err("a positive control that missed must halt");
    assert!(
        refusal.contains("the positive control did not land"),
        "{}",
        refusal
    );
}

#[test]
fn rbvtee_positive_control_landing_without_scroll_halts() {
    let (_, negative) = zrbvtee_true_controls();
    let positive = zrbvtee_reading("mark-plain-heading", Some(48), 0);
    let refusal = rbvcee_controls(&positive, &negative)
        .expect_err("a positive control that never moved the page must halt");
    assert!(
        refusal.contains("the positive control did not land"),
        "{}",
        refusal
    );
}

#[test]
fn rbvtee_positive_control_never_loaded_halts() {
    let (mut positive, negative) = zrbvtee_true_controls();
    positive.loaded = false;
    let refusal = rbvcee_controls(&positive, &negative)
        .expect_err("a positive control whose page never loaded must halt");
    assert!(refusal.contains("never loaded"), "{}", refusal);
}

#[test]
fn rbvtee_negative_control_landing_halts() {
    let (positive, _) = zrbvtee_true_controls();
    let negative = zrbvtee_reading(RBVCEE_NOWHERE, Some(50), 3000);
    let refusal = rbvcee_controls(&positive, &negative)
        .expect_err("a negative control that landed must halt");
    assert!(
        refusal.contains("the negative control landed"),
        "{}",
        refusal
    );
}

#[test]
fn rbvtee_landing_reads_the_target_in_the_viewport() {
    assert!(rbvcee_landed(&zrbvtee_reading("rb.depot", Some(50), 4000)));
    assert!(
        rbvcee_landed(&zrbvtee_reading("rb.depot", Some(429), 4000)),
        "a centred target lands"
    );
    assert!(rbvcee_landed(&zrbvtee_reading("rb.depot", Some(-10), 4000)));
    assert!(!rbvcee_landed(&zrbvtee_reading(
        "rb.depot",
        Some(-11),
        4000
    )));
    assert!(
        !rbvcee_landed(&zrbvtee_reading("rb.depot", Some(14000), 0)),
        "a target left below misses"
    );
    assert!(!rbvcee_landed(&zrbvtee_reading("rb.depot", Some(900), 0)));
    assert!(
        !rbvcee_landed(&zrbvtee_reading("rb.depot", None, 0)),
        "an absent target misses"
    );
}

const ZRBVTEE_CALL_LINE: &str = "  buym_link_yawp \"${RBYC_DOCS_BASE}/${RBCG_DEPOT_PAGE}\" \"${RBCG_DEPOT_FRAGMENT}\" \"Depot\"; local -r z_depot=\"${z_buym_yelp}\"";

#[test]
fn rbvtee_calls_read_page_and_fragment_as_written() {
    let text = format!(
        "# buym_link_yawp \"x\" \"y\"\nx=buym_link_yawp_other\n{}\n",
        ZRBVTEE_CALL_LINE, //
    );
    let calls = rbvcee_calls("Tools/rbk/rby0/rbyc_common.sh", &text)
        .expect("a kit-shaped call must be read");
    assert_eq!(
        calls,
        vec![rbvcee_Call {
            file: "Tools/rbk/rby0/rbyc_common.sh".to_string(),
            line: 3,
            page: "\"${RBYC_DOCS_BASE}/${RBCG_DEPOT_PAGE}\"".to_string(),
            fragment: "\"${RBCG_DEPOT_FRAGMENT}\"".to_string(),
        }],
    );
}

#[test]
fn rbvtee_calls_refuse_an_argument_bash_must_not_run() {
    for bad in [
        "  buym_link_yawp \"$(touch x)\" \"${RBCG_DEPOT_FRAGMENT}\"",
        "  buym_link_yawp ${RBYC_DOCS_BASE} \"${RBCG_DEPOT_FRAGMENT}\"",
        "  buym_link_yawp \"${RBYC_DOCS_BASE}\" \"a;b\"",
        "  buym_link_yawp \"${RBYC_DOCS_BASE}\"",
    ] {
        assert!(rbvcee_calls("f.sh", bad).is_err(), "must refuse: {}", bad);
    }
}

#[test]
fn rbvtee_script_joins_page_and_fragment_as_the_call_does() {
    let calls = rbvcee_calls("f.sh", ZRBVTEE_CALL_LINE).expect("call must read");
    let script = rbvcee_script(&calls);
    assert!(script.starts_with("set -euo pipefail\n"));
    assert!(script.contains("zrbyc_kindle\n"));
    assert!(
        script.contains("printf '%s#%s\\n' \"${RBYC_DOCS_BASE}/${RBCG_DEPOT_PAGE}\" \"${RBCG_DEPOT_FRAGMENT}\"\n"),
        "{}",
        script, //
    );
}

#[test]
fn rbvtee_relocation_keeps_page_and_fragment() {
    let printed = "https://github.com/scaleinv/recipebottle/blob/0.4.0/README.md#rb.depot";
    assert_eq!(
        rbvcee_repository_of(
            "https://github.com/scaleinv/recipebottle/blob/0.4.0",
            "0.4.0"
        ),
        Ok("https://github.com/scaleinv/recipebottle".to_string()),
    );
    assert!(rbvcee_repository_of(
        "https://github.com/scaleinv/recipebottle/blob/main",
        "0.4.0"
    )
    .is_err());
    assert_eq!(
        rbvcee_relocate(
            printed,
            "https://github.com/scaleinv/recipebottle",
            "0.4.0",
            "https://github.com/o/stand-in",
            "0.4.0",
        ),
        Ok("https://github.com/o/stand-in/blob/0.4.0/README.md#rb.depot".to_string()),
    );
    assert_eq!(
        rbvcee_relocate(
            printed,
            "https://github.com/scaleinv/recipebottle",
            "0.4.0",
            "https://github.com/scaleinv/recipebottle",
            "main",
        ),
        Ok("https://github.com/scaleinv/recipebottle/blob/main/README.md#rb.depot".to_string()),
    );
    assert!(rbvcee_relocate(
        printed,
        "https://github.com/other/repo",
        "0.4.0",
        "x",
        "main"
    )
    .is_err());
    assert_eq!(
        rbvcee_parted(printed),
        Ok((
            "https://github.com/scaleinv/recipebottle/blob/0.4.0/README.md".to_string(),
            "rb.depot".to_string(),
        )),
    );
    assert!(rbvcee_parted("https://github.com/o/r/blob/main/README.md").is_err());
}

#[test]
fn rbvtee_json_reads_what_the_pipe_and_the_api_send() {
    let text = r#"{"id":7,"result":{"result":{"type":"string","value":"{\"found\":true,\"top\":-3}"}},"list":[1,2.5,null,false,"\u00e9\ud83d\ude00\n"]}"#;
    let json = rbvcee_json(text).expect("valid JSON must read");
    assert_eq!(
        json.rbvcee_get("id").and_then(|i| i.rbvcee_whole()),
        Some(7)
    );
    let value = json
        .rbvcee_get("result")
        .and_then(|r| r.rbvcee_get("result"))
        .and_then(|r| r.rbvcee_get("value"))
        .and_then(|v| v.rbvcee_text())
        .expect("the nested text must read");
    let inner = rbvcee_json(value).expect("the inner JSON must read");
    assert_eq!(inner.rbvcee_get("found"), Some(&rbvcee_Json::Flag(true)));
    assert_eq!(
        inner.rbvcee_get("top").and_then(|t| t.rbvcee_whole()),
        Some(-3)
    );
    assert_eq!(
        json.rbvcee_get("list"),
        Some(&rbvcee_Json::List(vec![
            rbvcee_Json::Number(1.0),
            rbvcee_Json::Number(2.5),
            rbvcee_Json::Null,
            rbvcee_Json::Flag(false),
            rbvcee_Json::Text("\u{e9}\u{1f600}\n".to_string()),
        ])),
    );
    for bad in ["", "{", "[1,]", "{\"a\" 1}", "\"open", "tru", "{} {}"] {
        assert!(rbvcee_json(bad).is_err(), "must refuse: {:?}", bad);
    }
}

#[test]
fn rbvtee_quoting_reads_back_whole() {
    let text = "a \"quoted\" back\\slash\nline\ttab\u{1}";
    let quoted = rbvcee_quoted(text);
    assert_eq!(
        rbvcee_json(&quoted),
        Ok(rbvcee_Json::Text(text.to_string()))
    );
}

fn zrbvtee_args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

#[test]
fn rbvtee_election_takes_a_world_and_a_ref() {
    let palaestra = crate::rbvgeb_breviary::RBVGEB_PALAESTRA_BASE;
    let agora = crate::rbvgeb_breviary::RBVGEB_AGORA_BASE;
    assert_eq!(
        rbvcee_elect("epopteia", &zrbvtee_args(&[agora, "0.4.0"])),
        Ok("0.4.0".to_string()),
    );
    assert_eq!(
        rbvcee_elect("epopteia", &zrbvtee_args(&[agora, "main"])),
        Ok("main".to_string()),
    );
    let refused = rbvcee_elect("epopteia", &zrbvtee_args(&[palaestra, "main"]))
        .expect_err("the practice world must be refused");
    assert!(
        refused.contains(palaestra) && refused.contains("alone"),
        "{}",
        refused
    );
    for bad in [
        vec![],
        vec![agora],
        vec![agora, "main", "extra"],
        vec!["elsewhere", "main"],
        vec![agora, "-x"],
        vec![agora, "a/b"],
        vec![agora, ""],
    ] {
        assert!(
            rbvcee_elect("epopteia", &zrbvtee_args(&bad)).is_err(),
            "must refuse: {:?}",
            bad
        );
    }
}

/// The kit this repository carries prints its links through its own bash for a
/// name given: every one opens beneath the public repository at that name, and
/// carries a fragment in the ruled form.
#[test]
fn rbvtee_the_kit_prints_its_links_for_a_name() {
    let top = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the crate stands two directories below the repository root")
        .to_path_buf();
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!(
            "rbvtee_printed_{}",
            std::process::id(), //
        ));
    std::fs::create_dir_all(&scratch).expect("scratch must be creatable");
    let (repository, links) =
        rbvcee_printed(&top, &scratch, "7.8.9").expect("the kit must print its links");
    assert_eq!(repository, "https://github.com/scaleinv/recipebottle");
    assert!(!links.is_empty());
    for link in &links {
        let (page, fragment) =
            rbvcee_parted(link).expect("each link carries a page and a fragment");
        assert!(
            page.starts_with("https://github.com/scaleinv/recipebottle/blob/7.8.9/"),
            "{}",
            link
        );
        assert!(fragment.starts_with("rb."), "{}", link);
    }
    std::fs::remove_dir_all(&scratch).expect("scratch must be removable");
}

/// A page that shows no heading link of its own is no README: it is refused
/// with an exit of its own, apart from a wrong control's and a missed link's,
/// naming the title it came to rest under; one that shows one goes on.
#[test]
fn rbvtee_a_page_with_no_heading_link_is_refused() {
    let (positive, _) = zrbvtee_true_controls();
    assert_eq!(rbvcee_readme_judged(&positive), Ok(()));
    let mut planted = zrbvtee_reading("rb.depot", None, 0);
    planted.heading = String::new();
    planted.prefix = String::new();
    planted.title = "A page of some other kind".to_string();
    let refusal =
        rbvcee_readme_judged(&planted).expect_err("a page with no heading link must be refused");
    assert_eq!(refusal.exit, RBVCEE_NOT_README_EXIT);
    assert_ne!(refusal.exit, 1);
    assert_ne!(refusal.exit, RBVCEE_MISSED_EXIT);
    assert!(
        refusal.said.contains("\"A page of some other kind\""),
        "{}",
        refusal.said
    );
}

/// A reading of `fragment` on a glossary page as github.com serves one: no
/// heading link, its terms' ids under the served prefix, and a link among them.
fn zrbvtee_glossary(fragment: &str, top: Option<i64>, scroll_y: i64) -> rbvcee_Reading {
    rbvcee_Reading {
        url: format!(
            "https://github.com/o/r/blob/main/Tools/k/GLOSSARY.md#{}",
            fragment, //
        ),
        heading: String::new(),
        prefix: String::new(),
        title: "GLOSSARY.md at main".to_string(),
        terms: ["rb.firstterm", "rb.midterm", "rb.lastterm"]
            .iter()
            .map(|id| {
                format!(
                    "user-content-{}",
                    id, //
                )
            })
            .collect(),
        links: vec!["start-of-content".to_string(), "rb.midterm".to_string()],
        ..zrbvtee_reading(fragment, top, scroll_y)
    }
}

/// The glossary page's two controls reading as they must, the positive at the
/// fragment the page's own judgment chose.
fn zrbvtee_glossary_controls() -> (rbvcee_Reading, rbvcee_Reading) {
    let sight = rbvcee_kind_judged(&zrbvtee_glossary("", None, 0))
        .expect("a page bearing the glossary's mark must be judged one");
    (
        zrbvtee_glossary(&sight.control, Some(125), 16163),
        zrbvtee_glossary(RBVCEE_NOWHERE, None, 0),
    )
}

/// The page is refused with the exit of its own, its title named.
fn zrbvtee_refused<T: std::fmt::Debug>(outcome: Result<T, rbvcee_Refusal>, title: &str) {
    let refusal = outcome.expect_err("the page must be refused");
    assert_eq!(refusal.exit, RBVCEE_NOT_README_EXIT);
    assert!(refusal.said.contains(title), "{}", refusal.said);
}

/// A glossary page is judged one by its mark, its control its last term and its
/// prefix what its ids carry ahead of the fragments its links name; its controls
/// reading true, the reading goes on.
#[test]
fn rbvtee_glossary_true_controls_let_the_reading_go_on() {
    let (positive, negative) = zrbvtee_glossary_controls();
    assert_eq!(
        rbvcee_kind_judged(&positive),
        Ok(rbvcee_Sight {
            kind: rbvcee_Kind::Glossary,
            control: "rb.lastterm".to_string(),
            prefix: "user-content-".to_string(),
        }),
    );
    assert_eq!(rbvcee_kind_held(rbvcee_Kind::Glossary, &positive), Ok(()));
    assert_eq!(rbvcee_kind_held(rbvcee_Kind::Glossary, &negative), Ok(()));
    assert_eq!(rbvcee_controls(&positive, &negative), Ok(()));
}

#[test]
fn rbvtee_glossary_control_found_out_of_view_halts() {
    let (mut positive, negative) = zrbvtee_glossary_controls();
    positive.top = Some(16288);
    positive.scroll_y = 0;
    assert!(positive.found);
    assert!(rbvcee_controls(&positive, &negative).is_err());
    positive.scroll_y = 300;
    assert!(
        rbvcee_controls(&positive, &negative).is_err(),
        "a page that moved, its target still out of view, must halt"
    );
}

#[test]
fn rbvtee_glossary_control_landing_without_scroll_halts() {
    let (mut positive, negative) = zrbvtee_glossary_controls();
    positive.scroll_y = 0;
    assert!(rbvcee_landed(&positive));
    assert!(rbvcee_controls(&positive, &negative).is_err());
}

#[test]
fn rbvtee_glossary_control_never_loaded_halts() {
    let (mut positive, negative) = zrbvtee_glossary_controls();
    positive.loaded = false;
    let refusal = rbvcee_controls(&positive, &negative)
        .expect_err("a glossary control whose page never loaded must halt");
    assert!(refusal.contains("never loaded"), "{}", refusal);
}

#[test]
fn rbvtee_glossary_negative_control_landing_halts() {
    let (positive, _) = zrbvtee_glossary_controls();
    let negative = zrbvtee_glossary(RBVCEE_NOWHERE, Some(125), 3000);
    let refusal = rbvcee_controls(&positive, &negative)
        .expect_err("a negative control that landed must halt");
    assert!(
        refusal.contains("the negative control landed"),
        "{}",
        refusal
    );
}

/// Neither address admits a page by itself: one showing no heading link and no
/// term its own links name is refused at both, terms no link names and terms
/// served beneath two prefixes among them.
#[test]
fn rbvtee_a_page_of_neither_kind_is_refused() {
    let mut astray = zrbvtee_glossary("", None, 0);
    astray.title = "Page not found".to_string();
    astray.terms = Vec::new();
    zrbvtee_refused(rbvcee_kind_judged(&astray), "\"Page not found\"");
    astray.url = zrbvtee_reading("", None, 0).url;
    zrbvtee_refused(rbvcee_kind_judged(&astray), "\"Page not found\"");

    let mut unlinked = zrbvtee_glossary("", None, 0);
    unlinked.links = vec!["start-of-content".to_string()];
    zrbvtee_refused(rbvcee_kind_judged(&unlinked), "\"GLOSSARY.md at main\"");

    let mut parted = zrbvtee_glossary("", None, 0);
    parted.terms.push("other-rb.midterm".to_string());
    zrbvtee_refused(rbvcee_kind_judged(&parted), "\"GLOSSARY.md at main\"");
}

/// The README carries anchored bold terms beside its headings: shown without a
/// heading link at the README's address, they do not make it a glossary page.
#[test]
fn rbvtee_the_readme_address_showing_terms_alone_is_refused() {
    let mut planted = zrbvtee_glossary("", None, 0);
    planted.url = zrbvtee_reading("", None, 0).url;
    planted.title = "README.md at main".to_string();
    zrbvtee_refused(rbvcee_kind_judged(&planted), "\"README.md at main\"");
}

#[test]
fn rbvtee_a_page_changing_kind_between_loads_is_refused() {
    let glossary = zrbvtee_glossary("rb.firstterm", Some(125), 4000);
    let mut headed = glossary.clone();
    headed.heading = "mark-plain-heading".to_string();
    zrbvtee_refused(
        rbvcee_kind_held(rbvcee_Kind::Glossary, &headed),
        "\"GLOSSARY.md at main\"",
    );
    zrbvtee_refused(
        rbvcee_kind_held(rbvcee_Kind::Readme, &glossary),
        "\"GLOSSARY.md at main\"",
    );
    let mut neither = glossary.clone();
    neither.terms = Vec::new();
    zrbvtee_refused(
        rbvcee_kind_held(rbvcee_Kind::Glossary, &neither),
        "\"GLOSSARY.md at main\"",
    );
    let readme = zrbvtee_reading("rb.firstterm", Some(125), 4000);
    assert_eq!(rbvcee_kind_held(rbvcee_Kind::Readme, &readme), Ok(()));
}

/// Every page this repository's kit prints a link into opens a README or a
/// glossary page by its address, so no link of it meets a page the reading has
/// no kind for.
#[test]
fn rbvtee_every_page_the_kit_prints_has_a_kind() {
    let top = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the crate stands two directories below the repository root")
        .to_path_buf();
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!(
            "rbvtee_kinds_{}",
            std::process::id(), //
        ));
    std::fs::create_dir_all(&scratch).expect("scratch must be creatable");
    let (_, links) =
        rbvcee_printed(&top, &scratch, "7.8.9").expect("the kit must print its links");
    for link in &links {
        let (page, _) = rbvcee_parted(link).expect("each link carries a page and a fragment");
        assert!(
            page.ends_with("/README.md") || rbvcee_glossary_addressed(&page),
            "{}",
            link
        );
    }
    std::fs::remove_dir_all(&scratch).expect("scratch must be removable");
}

/// No pause before the run's first load, and ten seconds or more before every
/// load after it.
#[test]
fn rbvtee_loads_are_paced() {
    assert_eq!(rbvcee_pause_before(0), Duration::ZERO);
    assert!(RBVCEE_LOAD_PAUSE >= Duration::from_secs(10));
    for loads_made in [1, 2, 3, 97, 1000] {
        assert!(
            rbvcee_pause_before(loads_made) >= Duration::from_secs(10),
            "after {} load(s)",
            loads_made
        );
    }
}
