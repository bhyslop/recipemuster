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

//! Hurdles for the kibble converge: a posed release served from a lure, its
//! bordereau and archive proven or refused, and the tackroom lock held per
//! haynet.

use super::bkcq_kibble::{
    bkcq_Feedroom,
    bkcq_Kibble,
    bkcq_feedroom_at,
    bkcq_findings, //
};
use super::bkcrc_channel::bkcrc_host;
use super::bkcrk_kibbled::{
    bkcrk_Kibbled,
    bkcrk_kibble, //
};
use super::bktrq_haynet::bktrq_Haynet;
use super::bktu_lure::bktu_Lure;
use brp::brprc_catena::brprc_admit;
use std::path::{
    Path,
    PathBuf, //
};

// ---------------------------------------------------------------------------
// The prebuilt kibble's converge.
//
// THE VENDOR'S RELEASE IS COMPOSED AND SERVED FROM A LOCAL PATH, which is what
// makes the whole road hurdle-able. A kibble declares the store its release
// stands under and the door joins the version and the document's name onto it;
// a `file://` store is a store like any other to curl, so the fetch, the seal,
// the triple lookup, the digest and the placement all run end to end with no
// vendor reached and no network touched. A hurdle pointed at a real release
// would be measuring GitHub's uptime.
//
// THE KIBBLE IS POSED IN HAND AND ITS ROOT IS THE HURDLE'S OWN. The tackroom
// stays the station's — the leash's fence refuses any other, and the toolchain
// a converge builds with stands there — but where a kibble lands is a haynet's
// root beneath the hurdle's own dispatch temp directory, so no hurdle here
// writes, clears or reads the station's kibble quarter.
//
// NOTHING HERE WRITES THE PROCESS ENVIRONMENT. The harness runs these in
// parallel threads with the rest of the suite, and a hurdle that stated a store
// would be deciding its neighbours' answers — a red three files away, already
// paid for once.

/// The version every posed release carries, and the name its binary wears.
/// Plainly fabricated: a hurdle carrying uv's real pin would be a second home
/// for it, and a reader meeting the estate's own digest here would take these
/// for statements about uv where what they prove is what the DOOR does.
const ZBKTRK_POSED_VERSION: &str = "0.0.1-posed";

const ZBKTRK_POSED_BYNAME: &str = "posed-uv";

/// A triple no `rustc` declares, for the hurdle proving a release that serves
/// this station nothing.
const ZBKTRK_FOREIGN_TRIPLE: &str = "moonstone-unknown-none-posed";

/// The repository these hurdles read a pin and a host triple through, which is
/// the tree this suite was built from.
fn zbktrk_repository() -> PathBuf {
    zbktrk_crate()
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .expect("the crate stands at an address beneath a kit directory inside its repository")
}

/// This crate's own directory, which is its address beneath the kit directory.
///
/// TAKEN FROM THE MANIFEST RATHER THAN SPELLED, so a hurdle reads the seat it was
/// built from and no re-spelling of the kit directory or the address can part
/// from it.
fn zbktrk_crate() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// The host triple this station's pinned toolchain declares — asked for by the
/// same road the door takes.
///
/// ASKED RATHER THAN SPELLED, because a hurdle that wrote a triple into a
/// composed release would pass on this station and fail on every other, and
/// would be measuring agreement with itself rather than the lookup.
fn zbktrk_host() -> String {
    let repository = zbktrk_repository();

    bkcrc_host(
        &repository,
        &super::bktre_resolve::bktre_suite(),
        &zbktrk_crate(),
    )
    .expect("the pinned toolchain declares a host triple")
}

/// The dispatch's temp directory, which a haynet's root is admitted beneath, as
/// the suite's own dispatch file names it.
const ZBKTRK_TEMP_VAR: &str = "BURD_TEMP_DIR";

/// The sha256 of one file, taken the way the door takes it.
fn zbktrk_digest(path: &Path) -> String {
    let opened = std::fs::File::open(path).unwrap_or_else(|err| {
        panic!(
            "could not read {}: {}",
            path.display(),
            err, //
        )
    });

    let out = std::process::Command::new("openssl")
        .arg("dgst")
        .arg("-sha256")
        .stdin(std::process::Stdio::from(opened))
        .output()
        .unwrap_or_else(|err| {
            panic!(
                "could not run openssl: {}",
                err, //
            )
        });

    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .next_back()
        .unwrap_or_else(|| panic!("openssl said nothing a digest can be read out of"))
        .to_string()
}

/// Compose one gzipped tar carrying the declared binary, nested under a
/// directory as a vendor's own archives are.
fn zbktrk_tarball(release: &Path, archive: &str) -> PathBuf {
    let nest = release.join("nested");
    std::fs::create_dir_all(&nest).expect("the nest stands");

    let binary = nest.join(ZBKTRK_POSED_BYNAME);
    std::fs::write(&binary, "#!/bin/sh\necho posed\n").expect("the posed binary stands");

    let at = release.join(archive);

    let out = std::process::Command::new("tar")
        .arg("-czf")
        .arg(&at)
        .arg("-C")
        .arg(release)
        .arg("nested")
        .output()
        .unwrap_or_else(|err| {
            panic!(
                "could not run tar: {}",
                err, //
            )
        });

    assert!(
        out.status.success(),
        "the posed archive composes", //
    );

    at
}

/// A whole posed release, and the kibble that reaches it.
struct zbktrk_Posed {
    kibble: bkcq_Kibble,
    residence: PathBuf,
}

/// Compose a release on a haynet's lure and pose the kibble that declares it,
/// named as the caller names it.
///
/// KEYED ON THE SEAT, NEVER ON THE NAME. The release stands beside the haynet
/// beneath the lure's own temp directory, and the residence a converge over the
/// haynet lands is the haynet's, so two hurdles holding one kibble name own two
/// residences. Nothing is cleared to make the residence cold: the haynet's root
/// has never stood.
///
/// `digest` AND `seal` ARE THE CALLER'S, which is the whole point of this face.
/// A hurdle proving the converge lets both stand true; one proving a refusal
/// moves exactly one of them, the bytes being identical in either case — so
/// what the two drives differ in is a declaration and nothing else.
#[allow(clippy::too_many_arguments)]
fn zbktrk_pose(
    lure: &bktu_Lure,
    haynet: &bktrq_Haynet,
    kibble: &str,
    archive: &str,
    triple: &str,
    lay_archive: bool,
    digest: Option<&str>,
    seal: Option<&str>,
) -> zbktrk_Posed {
    let root = lure.bktu_temp().join(ZBKTRK_RELEASE);

    let posed = zbktrk_release(&root, kibble, archive, triple, lay_archive, digest, seal);

    let residence = haynet
        .bktrq_root()
        .join(kibble)
        .join(ZBKTRK_POSED_VERSION)
        .join(ZBKTRK_POSED_BYNAME);

    zbktrk_Posed {
        kibble: posed,
        residence,
    }
}

/// Where a haynet's release is composed, beside the haynet itself.
const ZBKTRK_RELEASE: &str = "flomish";

/// Converge a posed kibble over its haynet.
fn zbktrk_converge(haynet: &bktrq_Haynet, kibble: &bkcq_Kibble) -> Result<bkcrk_Kibbled, String> {
    bkcrk_kibble(
        &zbktrk_repository(),
        &super::bktre_resolve::bktre_suite(),
        kibble,
        &bktrk_feedroom(haynet),
    )
}

/// The kibble root a haynet carries, read through the kennel's own admission
/// against this run's dispatch temp directory — the same reading a child kennel
/// takes of the root the haynet's drive states.
pub(crate) fn bktrk_feedroom(haynet: &bktrq_Haynet) -> bkcq_Feedroom {
    let temp = super::bktri_drive::bktri_suite_said(ZBKTRK_TEMP_VAR).unwrap_or_else(|| {
        panic!(
            "the suite's dispatch names no {}, and a haynet stands beneath it or nowhere",
            ZBKTRK_TEMP_VAR, //
        )
    });

    bkcq_feedroom_at(Some(haynet.bktrq_root()), Some(Path::new(&temp)), None).unwrap_or_else(
        |err| {
            panic!(
                "the haynet's root is not admitted: {}",
                err, //
            )
        },
    )
}

/// Compose a release served from a local path under `root`, and the kibble that
/// declares it.
fn zbktrk_release(
    root: &Path,
    name: &str,
    archive: &str,
    triple: &str,
    lay_archive: bool,
    digest: Option<&str>,
    seal: Option<&str>,
) -> bkcq_Kibble {
    let release = root.join(ZBKTRK_POSED_VERSION);
    std::fs::create_dir_all(&release).expect("the posed release stands");

    let truth = if lay_archive {
        let at = zbktrk_tarball(&release, archive);
        zbktrk_digest(&at)
    } else {
        // AN ARCHIVE THE RELEASE NEVER PUBLISHED, so a drive that reached the
        // fetch at all would fail differently from the refusal under test —
        // which is how these hurdles observe that NOTHING was fetched.
        String::new()
    };

    let stated = digest.map(str::to_string).unwrap_or(truth);

    let bordereau = format!(
        "{{\n  \"artifacts\": {{\n    \"{}\": {{\n      \"kind\": \"executable-zip\",\n      \
         \"target_triples\": [\"{}\"],\n      \"checksums\": {{ \"sha256\": \"{}\" }}\n    }}\n  \
         }}\n}}\n",
        archive,
        triple,
        stated, //
    );

    let at = release.join("bordereau.json");
    std::fs::write(&at, &bordereau).expect("the posed bordereau stands");

    let sealed = seal
        .map(str::to_string)
        .unwrap_or_else(|| zbktrk_digest(&at));

    let declared = format!(
        "BKRK_KIBBLE=\"{}\"\n\
         BKRK_KIND=\"bknre_prebuilt\"\n\
         BKRK_PROGRAM=\"{}\"\n\
         BKRK_VERSION=\"{}\"\n\
         BKRK_SEAL=\"{}\"\n\
         BKRK_BYNAME=\"{}\"\n\
         BKRK_LARDER=\"file://{}\"\n\
         BKRK_BORDEREAU=\"bordereau.json\"\n",
        name,
        ZBKTRK_POSED_BYNAME,
        ZBKTRK_POSED_VERSION,
        sealed,
        ZBKTRK_POSED_BYNAME,
        root.display(), //
    );

    let kibble = bkcq_Kibble {
        name: name.to_string(),
        instance: PathBuf::from("Tools").join("bkk"),
        regime: brprc_admit(&declared, "a posed prebuilt kibble").expect("the posed text admits"),
    };

    assert!(
        bkcq_findings(&kibble).is_empty(),
        "the control: a posed prebuilt kibble conforms before any converge is asked of it", //
    );

    kibble
}

#[test]
fn bktrk_a_prebuilt_kibble_is_fetched_against_its_bordereau_and_placed() {
    let triple = zbktrk_host();
    let archive = format!(
        "posed-{}.tar.gz",
        triple, //
    );
    let lure = bktu_Lure::bktu_compose("heel-kibble-placed");
    let haynet = lure.bktrq_haynet();
    let posed = zbktrk_pose(
        &lure,
        &haynet,
        ZBKTRK_KIBBLE,
        &archive,
        &triple,
        true,
        None,
        None,
    );

    let landed = zbktrk_converge(&haynet, &posed.kibble).unwrap_or_else(|err| {
        panic!(
            "the converge refused: {}",
            err, //
        )
    });

    assert!(
        matches!(landed, bkcrk_Kibbled::Placed(_)),
        "a cold residence answered {:?} rather than a placement",
        landed, //
    );

    assert!(
        posed.residence.is_file(),
        "nothing stands at {}",
        posed.residence.display(), //
    );

    // THE VERSION IS IN THE PATH, which is what makes the pin a path test.
    assert!(
        posed
            .residence
            .to_string_lossy()
            .contains(ZBKTRK_POSED_VERSION),
        "the residence {} does not carry the declared version",
        posed.residence.display(), //
    );

    // DRIVEN AGAIN IT FETCHES NOTHING. The store the release was served from is
    // taken away first, so a second converge that reached for it would refuse
    // rather than quietly re-place — which is the only way this hurdle can tell
    // a residence test from a repeated download.
    let _ = std::fs::remove_dir_all(lure.bktu_temp().join(ZBKTRK_RELEASE));

    let again = zbktrk_converge(&haynet, &posed.kibble).unwrap_or_else(|err| {
        panic!(
            "the second converge refused: {}",
            err, //
        )
    });

    assert_eq!(
        again,
        bkcrk_Kibbled::Current,
        "a standing residence answered {:?} rather than current",
        again, //
    );
}

#[test]
fn bktrk_a_bordereau_that_does_not_answer_its_seal_refuses_naming_both_digests() {
    let triple = zbktrk_host();
    let archive = format!(
        "posed-{}.tar.gz",
        triple, //
    );

    // THE ARCHIVE IS NEVER LAID DOWN, so a drive that got past the seal would
    // refuse on a missing file and say so — which is how this hurdle observes
    // that no archive was fetched.
    let lure = bktu_Lure::bktu_compose("heel-kibble-unsealed");
    let haynet = lure.bktrq_haynet();
    let posed = zbktrk_pose(
        &lure,
        &haynet,
        ZBKTRK_KIBBLE,
        &archive,
        &triple,
        false,
        Some(ZBKTRK_WRONG_DIGEST),
        Some(ZBKTRK_WRONG_SEAL),
    );

    let said = zbktrk_converge(&haynet, &posed.kibble)
        .expect_err("a bordereau that does not answer its seal refuses");

    assert!(
        said.contains(ZBKTRK_WRONG_SEAL),
        "the refusal does not name the declared digest: {}",
        said, //
    );
    assert!(
        said.contains("bordereau"),
        "the refusal does not say which file failed: {}",
        said, //
    );
    assert!(
        !said.contains(&archive),
        "the refusal names the archive, so the fetch was reached: {}",
        said, //
    );
    assert!(
        !posed.residence.exists(),
        "something stands at {}",
        posed.residence.display(), //
    );
    assert!(
        haynet.bktrq_root().is_dir(),
        "the haynet's root does not stand at {}, so the converge never read it",
        haynet.bktrq_root().display(), //
    );
}

#[test]
fn bktrk_an_archive_that_does_not_answer_the_bordereau_refuses_and_places_nothing() {
    let triple = zbktrk_host();
    let archive = format!(
        "posed-{}.tar.gz",
        triple, //
    );

    // THE SEAL IS TRUE AND THE STATED ARCHIVE DIGEST IS NOT, which is the one
    // variation between this hurdle and the placement above.
    let lure = bktu_Lure::bktu_compose("heel-kibble-mismatched");
    let haynet = lure.bktrq_haynet();
    let posed = zbktrk_pose(
        &lure,
        &haynet,
        ZBKTRK_KIBBLE,
        &archive,
        &triple,
        true,
        Some(ZBKTRK_WRONG_DIGEST),
        None,
    );

    let said = zbktrk_converge(&haynet, &posed.kibble)
        .expect_err("an archive that does not answer the bordereau refuses");

    assert!(
        said.contains(ZBKTRK_WRONG_DIGEST),
        "the refusal does not name the stated digest: {}",
        said, //
    );
    assert!(
        said.contains(&archive),
        "the refusal does not name the archive it fetched: {}",
        said, //
    );
    assert!(
        !posed.residence.exists(),
        "something stands at {}",
        posed.residence.display(), //
    );
    assert!(
        haynet.bktrq_root().is_dir(),
        "the haynet's root does not stand at {}, so the converge never read it",
        haynet.bktrq_root().display(), //
    );
}

#[test]
fn bktrk_a_bordereau_lacking_the_host_triple_refuses_naming_the_triple() {
    let triple = zbktrk_host();
    let archive = format!(
        "posed-{}.tar.gz",
        ZBKTRK_FOREIGN_TRIPLE, //
    );

    let lure = bktu_Lure::bktu_compose("heel-kibble-hostless");
    let haynet = lure.bktrq_haynet();
    let posed = zbktrk_pose(
        &lure,
        &haynet,
        ZBKTRK_KIBBLE,
        &archive,
        ZBKTRK_FOREIGN_TRIPLE,
        false,
        None,
        None,
    );

    let said = zbktrk_converge(&haynet, &posed.kibble)
        .expect_err("a bordereau serving no archive for this host refuses");

    assert!(
        said.contains(&triple),
        "the refusal does not name the host triple rustc declared: {}",
        said, //
    );
    assert!(
        said.contains(ZBKTRK_FOREIGN_TRIPLE),
        "the refusal does not name what the document does carry: {}",
        said, //
    );
    assert!(
        !posed.residence.exists(),
        "something stands at {}",
        posed.residence.display(), //
    );
    assert!(
        haynet.bktrq_root().is_dir(),
        "the haynet's root does not stand at {}, so the converge never read it",
        haynet.bktrq_root().display(), //
    );
}

#[test]
fn bktrk_a_zip_archive_refuses_naming_the_format() {
    let triple = zbktrk_host();
    let archive = format!(
        "posed-{}.zip",
        triple, //
    );

    // A ZIP IS WHAT UV ACTUALLY PUBLISHES FOR EVERY WINDOWS TRIPLE, so this is
    // the archive a station on the wrong host would really be handed rather than
    // a shape invented to be refused.
    let lure = bktu_Lure::bktu_compose("heel-kibble-zipped");
    let haynet = lure.bktrq_haynet();
    let posed = zbktrk_pose(
        &lure,
        &haynet,
        ZBKTRK_KIBBLE,
        &archive,
        &triple,
        false,
        None,
        None,
    );

    let said = zbktrk_converge(&haynet, &posed.kibble)
        .expect_err("an archive format MVP does not unpack refuses");

    assert!(
        said.contains(".tar.gz"),
        "the refusal does not name the format the kennel unpacks: {}",
        said, //
    );
    assert!(
        said.contains(&archive),
        "the refusal does not name the archive it would have fetched: {}",
        said, //
    );
    assert!(
        !posed.residence.exists(),
        "something stands at {}",
        posed.residence.display(), //
    );
    assert!(
        haynet.bktrq_root().is_dir(),
        "the haynet's root does not stand at {}, so the converge never read it",
        haynet.bktrq_root().display(), //
    );
}

/// The one kibble name every haynet hurdle poses, which keys nothing: two
/// hurdles holding it own two residences because they hold two seats.
const ZBKTRK_KIBBLE: &str = "kibble-haynet";

#[test]
fn bktrk_a_cold_haynet_places_a_kibble_another_haynet_already_holds() {
    let triple = zbktrk_host();
    let archive = format!(
        "posed-{}.tar.gz",
        triple, //
    );

    let holding = bktu_Lure::bktu_compose("heel-haynet-holding");
    let held = holding.bktrq_haynet();
    let first = zbktrk_pose(
        &holding,
        &held,
        ZBKTRK_KIBBLE,
        &archive,
        &triple,
        true,
        None,
        None,
    );

    let cold = bktu_Lure::bktu_compose("heel-haynet-cold");
    let empty = cold.bktrq_haynet();
    let second = zbktrk_pose(
        &cold,
        &empty,
        ZBKTRK_KIBBLE,
        &archive,
        &triple,
        true,
        None,
        None,
    );

    zbktrk_converge(&held, &first.kibble).unwrap_or_else(|err| {
        panic!(
            "the holding haynet's converge refused: {}",
            err, //
        )
    });

    let said = zbktrk_converge(&empty, &second.kibble).unwrap_or_else(|err| {
        panic!(
            "the cold haynet's converge refused: {}",
            err, //
        )
    });

    // THE ASSERTION THAT REDDENED, asserted before any other: one kibble name
    // standing placed in another seat says nothing about this one.
    assert!(
        matches!(said, bkcrk_Kibbled::Placed(_)),
        "a cold residence answered {:?} rather than a placement",
        said, //
    );

    assert!(
        second.residence.is_file(),
        "nothing stands at {}",
        second.residence.display(), //
    );
    assert!(
        first.residence.is_file(),
        "the holding haynet's residence is gone from {}",
        first.residence.display(), //
    );
}

#[test]
fn bktrk_a_lock_held_in_one_haynet_does_not_stall_a_converge_in_another() {
    let triple = zbktrk_host();
    let archive = format!(
        "posed-{}.tar.gz",
        triple, //
    );

    // A LOCK STANDS IN ONE ROOT and no converge there is running, which is the
    // shape a converge interrupted mid-act leaves behind.
    let holding = bktu_Lure::bktu_compose("heel-haynet-locked");
    let held = holding.bktrq_haynet();
    let lock = held.bktrq_root().join(super::bkch_heel::BKCH_HELD);
    std::fs::create_dir_all(&lock).expect("the stranded lock stands");

    let free = bktu_Lure::bktu_compose("heel-haynet-unlocked");
    let open = free.bktrq_haynet();
    let posed = zbktrk_pose(
        &free,
        &open,
        ZBKTRK_KIBBLE,
        &archive,
        &triple,
        true,
        None,
        None,
    );

    let said = zbktrk_converge(&open, &posed.kibble).unwrap_or_else(|err| {
        panic!(
            "the converge in the unlocked haynet refused: {}",
            err, //
        )
    });

    assert!(
        posed.residence.is_file(),
        "the converge answered {:?} and nothing stands beneath its own root at {}",
        said,
        posed.residence.display(), //
    );
    assert!(
        matches!(said, bkcrk_Kibbled::Placed(_)),
        "a cold residence answered {:?} rather than a placement",
        said, //
    );
    assert!(
        lock.is_dir(),
        "the lock in the other haynet was released by a converge that never held it: {}",
        lock.display(), //
    );
}

#[test]
fn bktrk_the_lures_posed_root_variable_is_the_kennels_own() {
    // THE LURE SPELLS IT RATHER THAN IMPORTING IT, being compiled a second time
    // into the integration crate where the kennel is another crate; this is what
    // holds the two spellings together.
    assert_eq!(
        super::bktri_drive::BKTRI_FEEDROOM_VAR,
        super::bkcq_kibble::BKCQ_FEEDROOM_VAR
    );
}

/// Sixty-four hex characters and nothing's sha256, for the two hurdles that
/// declare a digest deliberately wrong.
const ZBKTRK_WRONG_DIGEST: &str =
    "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

const ZBKTRK_WRONG_SEAL: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

// eof
