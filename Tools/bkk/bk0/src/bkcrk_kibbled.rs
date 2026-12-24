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

//! The kibble converge: one kibble of either kind fetched, proven against its
//! seal, built or unpacked, and landed at its residence, under the tackroom's
//! lock.
//!
//! A KIBBLE IS FOREIGN BYTES PROVEN BEFORE THEY STAND. Every archive is checked
//! against the digest its declaration carries before anything is unpacked or
//! built from it, and a converge that cannot prove one refuses naming both
//! digests rather than landing what it fetched.

use crate::bkch_heel::{
    bkch_voiced_build,
    zbkch_lock, //
    ZBKCH_FEATURES_FLAG,
    ZBKCH_TARGET_DIR,
};
use crate::bkcl_leash;
use crate::bkcrc_channel;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf, //
};

/// The station tools this door spawns, none of them a kibble: a station tool
/// is the ground the kennel stands on rather than an artifact it answers for.
/// Absent, each refuses by naming itself.
const ZBKCRK_CURL: &str = "curl";

const ZBKCRK_TAR: &str = "tar";

const ZBKCRK_OPENSSL: &str = "openssl";

/// Cargo's own verb for building a binary out of an unpacked crate, and the
/// flags a kibble's build is spelled with.
///
/// `--no-default-features` IS THE REGIME'S LAW AND NOT A KIBBLE'S CHOICE, which
/// is why it is spelled here rather than declared per instance. A kibble's
/// build has its self-update feature off so that one seal pins the whole
/// closure; a program that can update itself is a program whose version stops
/// being the one the pin declares, which is the entire failure the regime
/// exists to close. What a kibble declares is the
/// features it wants BACK, in `BKRK_FEATURES`.
const ZBKCRK_NO_DEFAULTS: &str = "--no-default-features";

const ZBKCRK_RELEASE: &str = "--release";

const ZBKCRK_BIN_FLAG: &str = "--bin";

/// The profile directory cargo leaves a `--release` build in.
const ZBKCRK_KIBBLE_DIR: &str = "release";

/// What a kibble converge did, for a caller that must report it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum bkcrk_Kibbled {
    /// The declared version already stood at its residence; nothing was fetched
    /// and nothing was built.
    Current,
    /// The archive was fetched, proven, and the binary placed — carrying the
    /// archive it came from.
    ///
    /// THE URL IS CARRIED RATHER THAN RECOMPOSED, because the two kinds reach
    /// their archives by roads that share nothing: a source kibble joins its
    /// version onto a registry base, and a prebuilt one is told the archive's
    /// name by a document it fetched. A caller that spelled the road itself
    /// could only spell one of them, and would report the wrong one for the
    /// other kind while looking entirely correct.
    Placed(String),
}

/// Converge one kibble of either kind, and land its binary at its residence.
///
/// THE TWO KINDS ARE TWO ROADS TO ONE ACT. A source kibble fetches a published
/// crate archive against its own seal and builds it through the leash; a
/// prebuilt one fetches a sealed vendor bordereau, reads out of it the archive
/// this station's host triple is served by, and proves that archive against the
/// digest the document states. What they share is everything after: the same
/// lock, the same scratch directory, the same rename onto the same residence.
///
/// THE ONE DOOR THAT WRITES A KIBBLE INTO THE TACKROOM, and everything about the
/// act is shaped by that. Every other door tests the residence path and refuses
/// naming this one. Rebed reaches a kibble only by spawning this door; it lays
/// the toolchains itself and fetches the registry through the leash.
///
/// THE SEAL IS PROVEN BEFORE ANYTHING IS UNPACKED, which is the whole order of
/// the act rather than a step in it. An archive whose digest does not answer is
/// not a wrong build, it is an unknown artifact — so it is never unpacked, never
/// built, and nothing is placed. The refusal names BOTH digests, because a
/// reader told only that a seal failed cannot tell a bumped version from a
/// tampered archive, and those are different emergencies.
///
/// THE LANDING IS A RENAME, UNDER THE LOCK. A residence written in place reads
/// as whole the moment its first byte lands, so a second door testing the path
/// while a build is copying would spawn a truncated binary. The build lands
/// beside the residence and is renamed onto it, which is atomic within one
/// filesystem, and the lock is what keeps two converges of one kibble from
/// racing at all.
///
/// A CURRENT RESIDENCE IS ANSWERED WITHOUT THE LOCK, deliberately: the ordinary
/// call is the one that has nothing to do, and making it queue behind another
/// clone's download would price the common case at the rare one's cost. The
/// test is repeated inside the lock, where it is the one that decides.
///
/// THE ROOT IS HANDED IN, read once at the door's face. Every residence and the
/// lock stand beneath it, so a converge over a root one hurdle poses shares
/// neither with the station's store nor with any other hurdle's.
pub fn bkcrk_kibble(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    kibble: &crate::bkcq_kibble::bkcq_Kibble,
    feedroom: &crate::bkcq_kibble::bkcq_Feedroom,
) -> Result<bkcrk_Kibbled, String> {
    let residence = kibble.bkcq_residence(feedroom);

    if residence.is_file() {
        return Ok(bkcrk_Kibbled::Current);
    }

    let held = zbkch_lock(feedroom)?;
    let landed = zbkcrk_kibble_held(repository, dispatch, kibble, &residence);
    held.zbkch_release();

    landed
}

/// The converge proper, performed with the lock held.
fn zbkcrk_kibble_held(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    kibble: &crate::bkcq_kibble::bkcq_Kibble,
    residence: &Path,
) -> Result<bkcrk_Kibbled, String> {
    // THE TEST THAT DECIDES, taken inside the lock. The one above it is an
    // economy; this one is the answer, because another clone may have placed the
    // very residence this call waited behind.
    if residence.is_file() {
        return Ok(bkcrk_Kibbled::Current);
    }

    let home = residence.parent().ok_or_else(|| {
        format!(
            "the residence {} names no directory",
            residence.display(), //
        )
    })?;

    let work = home.join(zbkcrk_work(kibble));

    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|err| {
        format!(
            "could not make {}: {}",
            work.display(),
            err, //
        )
    })?;

    // THE KIND DECIDES THE ROAD AND NOTHING ELSE HERE DOES. Everything around
    // this branch — the lock, the scratch directory, the rename onto the
    // residence, the sweep afterward — is one act performed identically for both
    // kinds, which is what makes a prebuilt residence indistinguishable from a
    // built one once it stands.
    let (struck, from) = if kibble.bkcq_source() {
        zbkcrk_kibble_source(repository, dispatch, kibble, &work)?
    } else {
        zbkcrk_kibble_prebuilt(repository, dispatch, kibble, &work)?
    };

    // LANDED BY RENAME, which is what makes a half-written residence
    // unobservable: the file appears whole or not at all.
    std::fs::rename(&struck, residence).map_err(|err| {
        format!(
            "could not land {} at {}: {}",
            struck.display(),
            residence.display(),
            err, //
        )
    })?;

    let _ = std::fs::remove_dir_all(&work);

    Ok(bkcrk_Kibbled::Placed(from))
}

/// The source kind's road: fetch the published crate archive, prove it against
/// the kibble's own seal, unpack it, and build it through the leash.
fn zbkcrk_kibble_source(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    kibble: &crate::bkcq_kibble::bkcq_Kibble,
    work: &Path,
) -> Result<(PathBuf, String), String> {
    let from = kibble.bkcq_archive();
    let archive = work.join(format!(
        "{}.crate",
        kibble.bkcq_unpacked(), //
    ));

    zbkcrk_fetch(&from, &archive)?;
    zbkcrk_sealed(
        kibble,
        &archive,
        kibble.bkcq_field("BKRK_SEAL").trim(),
        ZBKCRK_THE_ARCHIVE,
        &from,
    )?;
    zbkcrk_unpack(&archive, work)?;

    let unpacked = work.join(kibble.bkcq_unpacked());
    let struck = zbkcrk_kibble_build(repository, dispatch, kibble, &unpacked)?;

    Ok((struck, from))
}

/// The prebuilt kind's road: fetch the vendor bordereau, prove the seal over
/// IT, read the archive this station's host triple is served by, fetch that
/// archive, prove it against the digest the bordereau states, and take the
/// binary out of it.
///
/// THE SEAL IS OVER THE DOCUMENT AND THE DOCUMENT ANSWERS FOR THE ARCHIVES,
/// which is what lets one declared digest pin a release the kennel has no
/// platform table for. The kennel maintains one hash per version; the table is
/// the vendor's, and it is sealed rather than kept true by hand.
///
/// THE TRIPLE IS JOINED AND NEVER COMPARED. What rustc declared is looked up in
/// the bordereau as opaque text: a host the document does not carry refuses by
/// naming the TRIPLE, never a platform, because the kennel has read no platform
/// out of it and could not name one honestly.
///
/// NOTHING IS BUILT ON THIS ROAD, and the whole reason the kind exists is that
/// building would fail: uv asks a rustc above the estate's pin and cmake for the
/// TLS library it links.
fn zbkcrk_kibble_prebuilt(
    repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    kibble: &crate::bkcq_kibble::bkcq_Kibble,
    work: &Path,
) -> Result<(PathBuf, String), String> {
    let triple =
        bkcrc_channel::bkcrc_host(repository, dispatch, &repository.join(&kibble.instance))?;

    let source = kibble.bkcq_bordereau();
    let bordereau = work.join(ZBKCRK_BORDEREAU_FILE);

    zbkcrk_fetch(&source, &bordereau)?;
    zbkcrk_sealed(
        kibble,
        &bordereau,
        kibble.bkcq_field("BKRK_SEAL").trim(),
        ZBKCRK_THE_BORDEREAU,
        &source,
    )?;

    let said = std::fs::read_to_string(&bordereau).map_err(|err| {
        format!(
            "could not read {}: {}",
            bordereau.display(),
            err, //
        )
    })?;

    let (name, digest) = zbkcrk_borne(kibble, &said, &triple, &source)?;

    // THE FORMAT IS REFUSED BY NAME AND BEFORE THE FETCH. uv publishes a zip for
    // every windows triple and a gzipped tar everywhere else, so this is not a
    // hypothetical shape — it is the one archive a station on the wrong host
    // would actually be handed. MVP unpacks a gzipped tar and nothing else, and
    // a refusal naming the format tells its reader what would have to be built,
    // where a failure inside tar would not.
    if !name.ends_with(ZBKCRK_TARBALL) {
        return Err(format!(
            "the bordereau serves {} for the host triple {} and the kennel unpacks {} alone at \
             MVP, so NOTHING was fetched. The format is the vendor's own election per triple and \
             not a thing this kibble can restate; what is missing is an unpacker, and the \
             declaration is sound",
            name,
            triple,
            ZBKCRK_TARBALL, //
        ));
    }

    let from = kibble.bkcq_beside(&name);
    let archive = work.join(&name);

    zbkcrk_fetch(&from, &archive)?;
    zbkcrk_sealed(kibble, &archive, &digest, ZBKCRK_THE_ARCHIVE, &from)?;

    let unpacked = work.join(ZBKCRK_UNPACKED_DIR);
    std::fs::create_dir_all(&unpacked).map_err(|err| {
        format!(
            "could not make {}: {}",
            unpacked.display(),
            err, //
        )
    })?;

    zbkcrk_unpack(&archive, &unpacked)?;

    let byname = kibble.bkcq_field("BKRK_BYNAME");
    let struck = zbkcrk_borrowed(&unpacked, byname).ok_or_else(|| {
        format!(
            "the archive {} carries no file named '{}', which is what this kibble declares its \
             binary is called — nothing was placed. The declared name is what a residence is \
             composed from and what every door spawns, so a placement under any other name would \
             stand at a path no door looks at",
            name,
            byname, //
        )
    })?;

    Ok((struck, from))
}

/// The archive one host triple is served by, read out of the bordereau: its
/// name and the digest the document states for it.
///
/// THE DOCUMENT'S SHAPE IS THE VENDOR'S AND IS READ DEFENSIVELY. This is the
/// Palisade — a schema nobody here elected — so every step of the descent that
/// does not answer produces a refusal naming what was missing, rather than a
/// default that would send the fetch somewhere unintended.
fn zbkcrk_borne(
    kibble: &crate::bkcq_kibble::bkcq_Kibble,
    said: &str,
    triple: &str,
    source: &str,
) -> Result<(String, String), String> {
    let read = crate::bkcj_json::bkcj_read(said).map_err(|err| {
        format!(
            "the bordereau at {} is not readable JSON: {}",
            source,
            err, //
        )
    })?;

    let Some(crate::bkcj_json::bkcj_Value::Object(artifacts)) = read.bkcj_field(ZBKCRK_ARTIFACTS)
    else {
        return Err(format!(
            "the bordereau at {} carries no '{}' object, so it names no archive for any host — \
             either the release publishes a document of another shape, or the declared one is not \
             the document that enumerates archives",
            source,
            ZBKCRK_ARTIFACTS, //
        ));
    };

    let mut carried: Vec<&str> = Vec::new();

    for (name, artifact) in artifacts {
        let Some(triples) = artifact
            .bkcj_field(ZBKCRK_TRIPLES)
            .and_then(|held| held.bkcj_array())
        else {
            continue;
        };

        let mut answers = false;

        for held in triples {
            let Some(said) = held.bkcj_string() else {
                continue;
            };
            carried.push(said);
            if said == triple {
                answers = true;
            }
        }

        if !answers {
            continue;
        }

        let Some(digest) = artifact
            .bkcj_field(ZBKCRK_CHECKSUMS)
            .and_then(|held| held.bkcj_field(ZBKCRK_SHA256))
            .and_then(|held| held.bkcj_string())
        else {
            continue;
        };

        return Ok((name.clone(), digest.to_string()));
    }

    carried.sort_unstable();
    carried.dedup();

    Err(format!(
        "the bordereau at {} names no sealed archive for the host triple {}, so the kibble '{}' \
         cannot be placed on this station and NOTHING was fetched. The triple is what rustc \
         declared and is joined as text — the kennel reads no platform out of it and keeps no \
         table of its own, so what is missing is a publication rather than support. The document \
         carries: {}",
        source,
        triple,
        kibble.name,
        if carried.is_empty() {
            "no triple at all".to_string()
        } else {
            carried.join(", ")
        }, //
    ))
}

/// The declared binary, found inside an unpacked archive.
///
/// SEARCHED FOR RATHER THAN COMPOSED, because where a vendor puts a binary
/// inside its own archive is that vendor's shape and not a fact this kennel may
/// hold: uv nests its two executables under a directory named for the triple,
/// and a kennel that spelled that layout would be carrying a second copy of the
/// vendor's decisions for the pin's seal to be unable to protect.
fn zbkcrk_borrowed(root: &Path, byname: &str) -> Option<PathBuf> {
    let mut standing = vec![root.to_path_buf()];

    while let Some(at) = standing.pop() {
        let listing = std::fs::read_dir(&at).ok()?;

        for held in listing.flatten() {
            let path = held.path();

            if path.is_dir() {
                standing.push(path);
                continue;
            }

            if path.file_name().map(|name| name == byname).unwrap_or(false) {
                return Some(path);
            }
        }
    }

    None
}

/// What the bordereau is called on disk while it is being proven, the shape of
/// the archive MVP unpacks, and the vendor keys the document is read by.
///
/// THE VENDOR'S KEYS KEEP THEIR VENDOR SPELLING, as the JSON reader's own
/// charter has it: these are names this estate did not choose.
const ZBKCRK_BORDEREAU_FILE: &str = "bordereau.json";

const ZBKCRK_UNPACKED_DIR: &str = "unpacked";

const ZBKCRK_TARBALL: &str = ".tar.gz";

const ZBKCRK_ARTIFACTS: &str = "artifacts";

const ZBKCRK_TRIPLES: &str = "target_triples";

const ZBKCRK_CHECKSUMS: &str = "checksums";

const ZBKCRK_SHA256: &str = "sha256";

/// What a sealed file is called in the refusal that names it. Spelled here so
/// the two roads' refusals differ in the noun alone.
const ZBKCRK_THE_ARCHIVE: &str = "the archive";

const ZBKCRK_THE_BORDEREAU: &str = "the bordereau";

/// The scratch directory one converge unpacks and builds in, named for the
/// kibble so two converges under one quarter cannot collide.
fn zbkcrk_work(kibble: &crate::bkcq_kibble::bkcq_Kibble) -> String {
    format!(
        "{}.work",
        kibble.bkcq_unpacked(), //
    )
}

/// Fetch one archive.
///
/// THE TOOL IS THE STATION'S AND IS NAMED WHEN IT IS ABSENT. Curl stands outside
/// every declaration the kennel reads, so a station without one meets a sentence
/// naming curl rather than a failure to fetch.
fn zbkcrk_fetch(from: &str, to: &Path) -> Result<(), String> {
    let asked = std::process::Command::new(ZBKCRK_CURL)
        .arg("--fail")
        .arg("--location")
        .arg("--silent")
        .arg("--show-error")
        .arg("--output")
        .arg(to)
        .arg(from)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|err| {
            format!(
                "no '{}' answered on this station: {}. A source kibble is fetched as its published \
                 archive, and the kennel provisions nothing it spawns — converge it through the \
                 station's own packaging",
                ZBKCRK_CURL, err, //
            )
        })?;

    if !asked.status.success() {
        return Err(format!(
            "could not fetch {}: {}",
            from,
            String::from_utf8_lossy(&asked.stderr).trim(), //
        ));
    }

    Ok(())
}

/// Prove one archive against the seal its kibble declares.
///
/// HASHED BY OPENSSL IN THE STDIN FORM: the file is fed on stdin so the answer
/// carries the digest alone and never a filename whose spelling would differ by
/// platform.
fn zbkcrk_sealed(
    kibble: &crate::bkcq_kibble::bkcq_Kibble,
    file: &Path,
    declared: &str,
    what: &str,
    from: &str,
) -> Result<(), String> {
    let opened = std::fs::File::open(file).map_err(|err| {
        format!(
            "could not read {}: {}",
            file.display(),
            err, //
        )
    })?;

    let asked = std::process::Command::new(ZBKCRK_OPENSSL)
        .arg("dgst")
        .arg("-sha256")
        .stdin(std::process::Stdio::from(opened))
        .output()
        .map_err(|err| {
            format!(
                "no '{}' answered on this station: {}. A kibble's archive is proven by its sha256 \
                 before anything is unpacked, and the kennel provisions nothing it spawns — \
                 converge it through the station's own packaging",
                ZBKCRK_OPENSSL,
                err, //
            )
        })?;

    if !asked.status.success() {
        return Err(format!(
            "'{}' could not hash {}: {}",
            ZBKCRK_OPENSSL,
            file.display(),
            String::from_utf8_lossy(&asked.stderr).trim(), //
        ));
    }

    let said = String::from_utf8_lossy(&asked.stdout);

    let Some(found) = zbkcrk_digest(&said) else {
        return Err(format!(
            "'{}' answered something this kennel cannot read a digest out of: {}",
            ZBKCRK_OPENSSL,
            said.trim(), //
        ));
    };

    if found == declared {
        return Ok(());
    }

    Err(format!(
        "{} fetched for the kibble '{}' does not answer the digest stated for it, so NOTHING was \
         unpacked, built or placed.\n  stated:  {}\n  fetched: {}\nIt is {}. A digest that does \
         not answer is an UNKNOWN artifact rather than a wrong one: either the declared version \
         moved under its own name, or what arrived is not what the vendor published, and those \
         are different emergencies — which is why both digests stand here rather than a verdict",
        what,
        kibble.name,
        declared,
        found,
        from, //
    ))
}

/// The digest openssl's stdin form answers with, which is the last
/// whitespace-delimited word of its one line.
///
/// CITED FROM A CAPTURED LINE rather than from a memory of the format. On this
/// station, 260906:
///
/// ```text
/// SHA2-256(stdin)= d8a41c206ff63dc9f9d45514ed3309adf4704ddd74f57dacacd5f7e613af9a98
/// ```
///
/// The label before the digest is openssl's own and has changed spelling across
/// its releases — `SHA256(stdin)=` in older builds, `SHA2-256(stdin)=` here — so
/// the reading takes the LAST word and never the label, which is the one part of
/// that line this estate can be sure of.
fn zbkcrk_digest(said: &str) -> Option<String> {
    said.lines()
        .next()?
        .split_whitespace()
        .next_back()
        .map(str::to_string)
}

/// Unpack one archive into a directory.
fn zbkcrk_unpack(archive: &Path, into: &Path) -> Result<(), String> {
    let asked = std::process::Command::new(ZBKCRK_TAR)
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(into)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|err| {
            format!(
                "no '{}' answered on this station: {}. A published crate archive is a gzipped tar, \
                 and the kennel provisions nothing it spawns — converge it through the station's \
                 own packaging",
                ZBKCRK_TAR, err, //
            )
        })?;

    if !asked.status.success() {
        return Err(format!(
            "could not unpack {}: {}",
            archive.display(),
            String::from_utf8_lossy(&asked.stderr).trim(), //
        ));
    }

    Ok(())
}

/// Build the unpacked crate through the leash, and answer where cargo left the
/// binary.
///
/// THROUGH THE LEASH LIKE EVERY OTHER BUILD, which is what makes the seal pin
/// the whole closure rather than the top crate alone: the archive ships its own
/// `Cargo.lock`, and the leash's `--locked` is what refuses to resolve anything
/// the lock does not already answer for. A build that reached cargo around the
/// chokepoint would resolve whatever the registry offered that day, and the
/// declared version would name a binary nobody could reproduce.
///
/// THE CHANNEL IS THE KIBBLE'S OWN, stated by a pin written beside the unpacked
/// manifest. The leash reads the nearest pin at or above the crate's directory
/// and is bounded by the repository it is given — and the repository here is the
/// unpacked crate itself, standing in the tackroom and outside every repository
/// on the station, so the pin this writes is the ONLY one the walk can reach.
/// That is the point rather than a convenience: a foreign crate must be built at
/// the channel its kibble declares, and nothing about where the tackroom
/// happens to sit may answer that question.
fn zbkcrk_kibble_build(
    _repository: &Path,
    dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch,
    kibble: &crate::bkcq_kibble::bkcq_Kibble,
    unpacked: &Path,
) -> Result<PathBuf, String> {
    let channel = kibble.bkcq_field("BKRK_CHANNEL").trim();

    std::fs::write(
        unpacked.join(bkcl_leash::BKCL_PIN_FILE),
        format!(
            "[toolchain]\nchannel = \"{}\"\n",
            channel, //
        ),
    )
    .map_err(|err| {
        format!(
            "could not state the kibble's channel at {}: {}",
            unpacked.display(),
            err, //
        )
    })?;

    let manifest = unpacked.join("Cargo.toml");
    let target = kibble.bkcq_field("BKRK_TARGET");

    let mut rest: Vec<OsString> = vec![
        OsString::from(ZBKCRK_RELEASE),
        OsString::from(ZBKCRK_BIN_FLAG),
        OsString::from(target),
        OsString::from(ZBKCRK_NO_DEFAULTS),
    ];

    let features = kibble.bkcq_field("BKRK_FEATURES");
    if !features.trim().is_empty() {
        rest.push(OsString::from(ZBKCH_FEATURES_FLAG));
        rest.push(OsString::from(
            features.split_whitespace().collect::<Vec<&str>>().join(" "),
        ));
    }

    let (run, built) = bkch_voiced_build(unpacked, dispatch, &manifest, &rest, &[])?;

    if !built {
        return Err(format!(
            "the kibble '{}' did not build, so nothing was placed: {}",
            kibble.name,
            run.spelling, //
        ));
    }

    let struck = unpacked
        .join(ZBKCH_TARGET_DIR)
        .join(ZBKCRK_KIBBLE_DIR)
        .join(target);

    if !struck.is_file() {
        return Err(format!(
            "the kibble '{}' built and nothing stands at {} — that path is where cargo's own \
             layout says a release binary of the declared target lands. Refused rather than \
             placing whatever else may be lying around",
            kibble.name,
            struck.display(), //
        ));
    }

    Ok(struck)
}
