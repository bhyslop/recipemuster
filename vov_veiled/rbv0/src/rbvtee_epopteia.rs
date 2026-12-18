// Copyright 2026 Scale Invariant, Inc.
// All rights reserved.
// SPDX-License-Identifier: LicenseRef-Proprietary
//
// RBVTEE — the landing reading's pure parts: the controls that halt it, the
// landing judgment, the kit's link calls and their bash, the relocation onto
// the ref read, the JSON reader, the election and the identity's settings.

use std::path::{
    Path,
    PathBuf, //
};

use crate::rbvcee_epopteia::{
    rbvcee_Call,
    rbvcee_Json,
    rbvcee_Reading,
    rbvcee_calls,
    rbvcee_controls,
    rbvcee_door,
    rbvcee_elect,
    rbvcee_identity_judged,
    rbvcee_invitation_for,
    rbvcee_json,
    rbvcee_landed,
    rbvcee_owner_and_name,
    rbvcee_parted,
    rbvcee_printed,
    rbvcee_quoted,
    rbvcee_relocate,
    rbvcee_repository_of,
    rbvcee_script,
    RBVCEE_GUIDE_COLOPHON,
    RBVCEE_NOWHERE,
    RBVCEE_READING_COLOPHON, //
};
use crate::rbvcew_world::rbvcew_World;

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
    assert_eq!(
        rbvcee_owner_and_name("https://github.com/bhyslop/recipebottle-grandstand-practice"),
        Ok((
            "bhyslop".to_string(),
            "recipebottle-grandstand-practice".to_string()
        )),
    );
    assert!(rbvcee_owner_and_name("https://example.com/o/r").is_err());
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

#[test]
fn rbvtee_invitation_is_found_by_its_repository() {
    let list = rbvcee_json(
        r#"[{"id":11,"repository":{"full_name":"o/other"}},{"id":12,"repository":{"full_name":"o/stand-in"}}]"#,
    )
    .expect("the list must read");
    assert_eq!(rbvcee_invitation_for(&list, "o/stand-in"), Some(12));
    assert_eq!(rbvcee_invitation_for(&list, "o/absent"), None);
}

fn zrbvtee_args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

#[test]
fn rbvtee_election_takes_a_world_and_a_ref() {
    let palaestra = crate::rbvgeb_breviary::RBVGEB_PALAESTRA_BASE;
    let agora = crate::rbvgeb_breviary::RBVGEB_AGORA_BASE;
    assert_eq!(
        rbvcee_elect("epopteia", &zrbvtee_args(&[palaestra, "main"])),
        Ok((rbvcew_World::Palaestra, "main".to_string())),
    );
    assert_eq!(
        rbvcee_elect("epopteia", &zrbvtee_args(&[agora, "0.4.0"])),
        Ok((rbvcew_World::Agora, "0.4.0".to_string())),
    );
    for bad in [
        vec![],
        vec![palaestra],
        vec![palaestra, "main", "extra"],
        vec!["elsewhere", "main"],
        vec![palaestra, "-x"],
        vec![palaestra, "a/b"],
        vec![palaestra, ""],
    ] {
        assert!(
            rbvcee_elect("epopteia", &zrbvtee_args(&bad)).is_err(),
            "must refuse: {:?}",
            bad
        );
    }
}

#[test]
fn rbvtee_identity_settings_are_judged() {
    let top = Path::new("/work/rb");
    let identity = rbvcee_identity_judged(
        "someone-mystagogue",
        "/home/someone/rbvi_profile",
        "rbvi.env",
        top,
    )
    .expect("good settings must take");
    assert_eq!(identity.account, "someone-mystagogue");
    assert_eq!(
        identity.profile,
        PathBuf::from("/home/someone/rbvi_profile")
    );
    for (account, profile) in [
        ("", "/home/someone/p"),
        ("-lead", "/home/someone/p"),
        ("trail-", "/home/someone/p"),
        ("a_b", "/home/someone/p"),
        ("someone", "relative/p"),
        ("someone", "/work/rb/profile"),
    ] {
        assert!(
            rbvcee_identity_judged(account, profile, "rbvi.env", top).is_err(),
            "must refuse: {:?} {:?}",
            account,
            profile, //
        );
    }
}

/// The doors are looked up by colophon and world beneath the repository's tt.
#[test]
fn rbvtee_doors_are_found_by_colophon() {
    let top = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the crate stands two directories below the repository root")
        .to_path_buf();
    let palaestra = crate::rbvgeb_breviary::RBVGEB_PALAESTRA_BASE;
    let reading = rbvcee_door(&top, RBVCEE_READING_COLOPHON, Some(palaestra));
    assert!(reading.starts_with("tt/rbvw-l."), "{}", reading);
    assert!(
        reading.ends_with(&format!(".{}.sh", palaestra)),
        "{}",
        reading
    );
    let guide = rbvcee_door(&top, RBVCEE_GUIDE_COLOPHON, None);
    assert!(guide.starts_with("tt/rbvw-i."), "{}", guide);
    let absent = rbvcee_door(&top, "rbvw-absent", None);
    assert!(absent.contains("no file of it stands"), "{}", absent);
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

/// The stand-in's recreate steps the essai prints end by inviting the machine
/// identity at the stand-in's collaborators page, by hand: no tool invites it.
#[test]
fn rbvtee_recreate_steps_invite_the_identity_by_hand() {
    let standin = "git@github.com:bhyslop/recipebottle-grandstand-practice.git";
    let steps = crate::rbvcce_essai::zrbvcce_standin_steps(
        standin,
        "git@github.com:scaleinv/recipebottle.git",
    );
    let invite = steps
        .find("Then invite the landing reading's machine identity onto it")
        .expect("the steps must invite the identity");
    let page = steps
        .find("https://github.com/bhyslop/recipebottle-grandstand-practice/settings/access")
        .expect("the steps must name the collaborators page");
    let reread = steps
        .find("git ls-remote git@github.com:bhyslop/recipebottle-grandstand-practice.git")
        .expect("the steps must re-read the stand-in");
    assert!(
        reread < invite && invite < page,
        "the invitation follows the seed and its re-read: {}",
        steps
    );
    assert!(
        steps.contains(crate::rbvcee_epopteia::RBVCEE_SETTINGS_FILE),
        "{}",
        steps
    );
}
