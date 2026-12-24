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

//! Hurdles for the python converge: a collar's project synced into the
//! loosebox, and the refusals a source build, an unanswered manifest and an
//! unhitched project meet.

use super::bkcrn_environed::bkcrn_python_at;
use super::bktre_resolve::bktre_lured;
use super::bktrq_haynet::bktrq_Stationed;
use super::bktrx_exemplar::bktrx_Bent;
use super::bktu_lure::bktu_Lure;
use crate::bkcrf_fence;
use crate::bkcru_uv;
use std::ffi::OsStr;
use std::path::PathBuf;

/// The pin the converge hurdles' project declares — an exact patch, which the
/// validation demands and the install is spelled with.
pub(crate) const BKTRN_PYTHON_PIN: &str = "3.12.7";

/// A dependency-free project declaring, in uv's own key, an environment no
/// station satisfies — so it is unhitched on every station, and the hurdles
/// reading it name no real platform.
pub(crate) const BKTRN_PYTHON_UNHITCHED: &str = "\
[project]
name = \"lure\"
version = \"0.0.1\"
requires-python = \">=3.12\"

[tool.uv]
environments = [\"sys_platform == 'nowhere'\"]
";

/// A lure carrying one dependency-free uv project, the estate's own uv kibble,
/// an installed interpreter and an authored lock — everything a converge needs
/// to have been done by somebody else.
pub(crate) struct bktrn_Seated {
    pub lure: bktu_Lure,
    /// The station seat the estate's own uv kibble was laid through, which a
    /// hurdle moving that declaration reaches it by again.
    pub station: bktrq_Stationed,
    pub collar: crate::bkcx_python::bkcx_Collar,
    pub seat: crate::bkcrs_seat::bkcrs_Seat,
    pub project: PathBuf,
}

/// The stated roster as the leash takes it.
fn zbktrn_borne<'a>(
    stated: &'a [(&'static str, std::ffi::OsString)],
) -> Vec<(&'static str, &'a OsStr)> {
    stated
        .iter()
        .map(|(name, value)| (*name, value.as_os_str()))
        .collect()
}

/// Compose a dependency-free project awaiting its first lock: the project, its
/// collar, the estate's own uv kibble and the seat — and nothing installed or
/// authored, so the first lock's whole order is the hurdle's own to drive.
pub(crate) fn bktrn_python_lockless(
    named: &str,
    requires: &str,
    dependencies: &str,
    baked: &str,
) -> bktrn_Seated {
    let lure = bktu_Lure::bktu_compose(named);

    let bent = bktrx_Bent {
        pin: BKTRN_PYTHON_PIN.to_string(),
        requires: requires.to_string(),
        lockless: true,
        baked: baked.to_string(),
        ..bktrx_Bent::default()
    };

    lure.bktrx_project("project", "suite-lure", &bent);

    // THE STATION'S OWN uv, reached at the residence heel already wrote: the
    // converge below spawns it through the kennel's reader, which this run poses
    // no root for.
    let station = lure.bktrq_stationed();
    station.bktrq_uv_seat(&lure);

    if !dependencies.is_empty() {
        lure.bktu_write("project/pyproject.toml", dependencies);
    }

    let collar =
        crate::bkcx_python::bkcx_resolve(lure.bktu_root(), &bktre_lured(&lure), "suite-lure")
            .expect("the seated collar resolves")
            .collar;

    let tackroom = bkcrf_fence::bkcrf_fenced(&super::bktre_resolve::bktre_suite())
        .expect("the suite runs through a door that states the tackroom");

    let seat = crate::bkcrs_seat::bkcrs_seat_at(lure.bktu_loosebox(), &tackroom, &collar);
    let project = lure.bktu_root().join(collar.bkcx_project());

    bktrn_Seated {
        lure,
        station,
        collar,
        seat,
        project,
    }
}

/// Compose everything a converge hurdle needs to have happened already: the
/// project, the kibble, the interpreter, and the lock.
///
/// THE INTERPRETER IS INSTALLED BEFORE THE LOCK IS AUTHORED, AND THE ORDER IS THE
/// ROUTINE-DOWNLOAD RULING SHOWING ITSELF. The lock-authoring door resolves
/// against an interpreter and stands in the REACHING posture, which may reach an
/// index and may NOT fetch an interpreter — so on a station whose store is cold
/// there is no lock to author until the converge's install step has run. That is
/// not a wrinkle of this hurdle: it is the ordering the ruling imposes in
/// service, observed here because a cold store is what a hurdle meets.
///
/// EACH STEP IS ASSERTED LANDED RATHER THAN MERELY REACHED. A setup step that
/// failed quietly would leave the hurdle proving something about an absent lock
/// while reading as a statement about a stale one — which is exactly the false
/// green this testbench's own charter warns against.
pub(crate) fn bktrn_python_seated(
    named: &str,
    requires: &str,
    dependencies: &str,
    baked: &str,
) -> bktrn_Seated {
    let seated = bktrn_python_lockless(named, requires, dependencies, baked);

    bktrn_python_installed(&seated);

    // THE LOCK IS AUTHORED HERE, standing in for the lock-authoring door, so that
    // the converge driven below is converging a resolution somebody else settled
    // — which is the posture the converge actually holds in service. AUTHORED
    // PLAIN, under no bar: what stands is a lock written outside the door, which
    // is exactly what a converge meets in service and what the door's own fresh
    // resolution is proven against.
    let reaching =
        crate::bkcrs_seat::bkcrs_stated(&seated.seat, crate::bkcrs_seat::bkcrs_Posture::Reaching);

    let authored = bkcru_uv::bkcru_uv(
        seated.lure.bktu_root(),
        &bktre_lured(&seated.lure),
        &seated.project,
        [
            OsStr::new("lock"),
            OsStr::new("--project"),
            seated.project.as_os_str(),
        ],
        &zbktrn_borne(&reaching),
    )
    .expect("the lock-authoring invocation reaches uv");

    assert!(
        authored.bkcl_landed(),
        "the lock was not authored, so there is nothing to converge: {}",
        authored.spelling, //
    );

    seated
}

/// The install step, standing in for the converge's own, over a seated project.
///
/// The store is the station's real one and is never cleared: it is immutable and
/// content-keyed, so it passes the kibble sheaf's placement test and is shared
/// exactly as the toolchain store beside it — a hurdle clearing it would make
/// every other clone on the station pay for this one's cold drive.
pub(crate) fn bktrn_python_installed(seated: &bktrn_Seated) {
    let fetching =
        crate::bkcrs_seat::bkcrs_stated(&seated.seat, crate::bkcrs_seat::bkcrs_Posture::Fetching);

    let installed = bkcru_uv::bkcru_uv(
        seated.lure.bktu_root(),
        &bktre_lured(&seated.lure),
        seated.lure.bktu_root(),
        [
            OsStr::new("python"),
            OsStr::new("install"),
            OsStr::new("--no-bin"),
            OsStr::new(BKTRN_PYTHON_PIN),
        ],
        &zbktrn_borne(&fetching),
    )
    .expect("the install invocation reaches uv");

    assert!(
        installed.bkcl_landed(),
        "the pinned interpreter was not installed, so nothing below proves what it claims: {}",
        installed.spelling, //
    );
}

/// The manifest of a project drawing one dependency from a local simple index.
pub(crate) fn bktrn_served_manifest(dependency: &str, url: &str, uv: &str) -> String {
    format!(
        "[project]\nname = \"lure\"\nversion = \"0.0.1\"\nrequires-python = \">=3.12\"\n\
         dependencies = [\"{}\"]\n\n[tool.uv]\n{}\n[[tool.uv.index]]\nname = \"served\"\nurl = \"{}\"\n\
         default = true\n",
        dependency, uv, url, //
    )
}

/// The one converge hurdle that reaches the station, on the prebuilt kibble's
/// own precedent.
///
/// IT DRIVES A DEPENDENCY-FREE PROJECT, which is what keeps it a converge hurdle
/// rather than a resolution one: nothing is fetched from an index, so what it
/// proves is the interpreter install, the environment's placement and the lock
/// enforcement — and a dependency-bearing sync is proven on the record by a real
/// consumer's environment rather than here.
///
/// WHAT IS THIS HURDLE'S OWN IS THE ENVIRONMENT, which stands under the lure's
/// own loosebox and dies with it; the interpreter store it draws on is the
/// station's and outlives every drive.
#[test]
fn bktrn_a_python_collar_converges_its_project_into_the_loosebox() {
    let seated = bktrn_python_seated("heel-python-converge", ">=3.12", "", "");

    let environed = bkcrn_python_at(
        seated.lure.bktu_root(),
        &bktre_lured(&seated.lure),
        &seated.collar,
        &seated.seat,
    )
    .unwrap_or_else(|err| {
        panic!(
            "the converge refused: {}",
            err, //
        )
    });

    assert_eq!(
        environed.pinned,
        BKTRN_PYTHON_PIN,
        "the converge installed {} where the project pins {}",
        environed.pinned,
        BKTRN_PYTHON_PIN, //
    );

    // THE ENVIRONMENT STANDS UNDER THE LOOSEBOX AND NOWHERE ELSE.
    assert!(
        environed
            .environment
            .starts_with(seated.lure.bktu_loosebox()),
        "the environment landed at {}, outside the checkout's own derived root",
        environed.environment.display(), //
    );

    assert!(
        environed.environment.join("pyvenv.cfg").is_file(),
        "no environment stands at {}",
        environed.environment.display(), //
    );

    // AND NOTHING LANDED BESIDE THE PROJECT, which is the placement ruling read
    // from the other side: uv's own default would have put a `.venv` here.
    assert!(
        !seated.project.join(".venv").exists(),
        "an environment landed beside the project at {}, so the stated path did not hold",
        seated.project.display(), //
    );

    // THE VERIFY POSTURE AGREES WITH THE CONVERGE THAT JUST RAN, which is the
    // only assertion proving the two read one environment rather than two.
    crate::bkcra_palisade::bkcra_verify_at(
        seated.lure.bktu_root(),
        &bktre_lured(&seated.lure),
        &seated.collar,
        &seated.seat,
    )
    .unwrap_or_else(|err| {
        panic!(
            "the verify posture refused a freshly converged tree: {}",
            err, //
        )
    });

    // DRIVEN AGAIN IT IS CURRENT AND FETCHES NOTHING. The sealed posture can
    // reach neither an index nor a download, so a second converge needing either
    // would refuse rather than quietly succeed — which is how this hurdle tells a
    // converged environment from a repeated one.
    let sealed =
        crate::bkcrs_seat::bkcrs_stated(&seated.seat, crate::bkcrs_seat::bkcrs_Posture::Sealed);

    let again = bkcru_uv::bkcru_uv(
        seated.lure.bktu_root(),
        &bktre_lured(&seated.lure),
        &seated.project,
        [
            OsStr::new("sync"),
            OsStr::new("--locked"),
            OsStr::new("--project"),
            seated.project.as_os_str(),
        ],
        &zbktrn_borne(&sealed),
    )
    .expect("the second sync reaches uv");

    assert!(
        again.bkcl_landed(),
        "a converged environment did not answer a sealed sync, so the first converge left \
         something to fetch: {}",
        again.spelling, //
    );
}

/// The converge refuses a dependency it would have to build from its source,
/// and names the rivet; uv's own account names the package.
///
/// THE LOCK IS A FIXTURE, as the converge rule's own shape demands: the
/// lock-authoring door is barred from writing a lock over a package with no
/// wheel, so the lock a converge could meet carrying one is a lock written
/// outside that door — composed here by hand, exactly as such a lock would be.
/// The package is served from a simple index as an sdist alone, a placeholder
/// the bar keeps uv from ever opening.
///
/// TWO READINGS, EACH PROVING ITS OWN HALF. The door's refusal is the kennel's
/// sentence, which cites the rivet; uv's sentence goes to the terminal under
/// the door, so it is recalled here under the door's own roster, where it names
/// the package and says it has no binary distribution.
#[test]
fn bktrn_the_converge_refuses_a_dependencys_source_build_naming_it_and_the_rivet() {
    let seated = bktrn_python_lockless("heel-python-source-build", ">=3.12", "", "lure-marrow");

    let url = seated.lure.bktrx_simple_index(
        "lure-marrow",
        &[(
            "lure_marrow-1.0.tar.gz".to_string(),
            b"not an archive\n".to_vec(),
        )],
    );

    seated.lure.bktu_write(
        "project/pyproject.toml",
        &bktrn_served_manifest("lure-marrow", &url, ""),
    );

    let registry = url.trim_start_matches("file://").to_string();
    let served = seated
        .lure
        .bktu_temp()
        .join("index")
        .join("files")
        .join("lure_marrow-1.0.tar.gz");

    seated.lure.bktu_write(
        "project/uv.lock",
        &format!(
            "version = 1\nrevision = 3\nrequires-python = \">=3.12\"\n\n\
             [[package]]\nname = \"lure\"\nversion = \"0.0.1\"\nsource = {{ virtual = \".\" }}\n\
             dependencies = [\n    {{ name = \"lure-marrow\" }},\n]\n\n\
             [package.metadata]\nrequires-dist = [{{ name = \"lure-marrow\" }}]\n\n\
             [[package]]\nname = \"lure-marrow\"\nversion = \"1.0\"\nsource = {{ registry = \"{}\" }}\n\
             sdist = {{ path = \"{}\" }}\n",
            registry,
            served.display(), //
        ),
    );

    bktrn_python_installed(&seated);

    let lock = seated.project.join("uv.lock");
    let before = std::fs::read(&lock).expect("the fixture lock reads");

    let err = bkcrn_python_at(
        seated.lure.bktu_root(),
        &bktre_lured(&seated.lure),
        &seated.collar,
        &seated.seat,
    )
    .expect_err("a dependency with no wheel refuses the converge rather than being built");

    assert!(
        err.contains("BKr_hpt"),
        "the refusal does not cite the rule that bars the build: {}",
        err, //
    );

    assert_eq!(
        before,
        std::fs::read(&lock).expect("the lock still reads"),
        "the converge moved the lock at {} while refusing",
        lock.display(), //
    );

    // UV'S OWN SENTENCE, under the roster the door states: every lock package
    // but the project's own barred from building.
    let barred = crate::bkcrl_lockfile::bkcrl_lock_packages(&seated.project)
        .expect("the fixture lock's packages read");

    assert_eq!(
        barred,
        vec!["lure-marrow".to_string()],
        "the roster is read off the lock", //
    );

    let mut syncing =
        crate::bkcrs_seat::bkcrs_stated(&seated.seat, crate::bkcrs_seat::bkcrs_Posture::Reaching);
    syncing.push(crate::bkcrs_seat::bkcrs_barred(&barred));

    let recalled = bkcru_uv::bkcru_uv_recall(
        seated.lure.bktu_root(),
        &bktre_lured(&seated.lure),
        &seated.project,
        [
            OsStr::new("sync"),
            OsStr::new("--locked"),
            OsStr::new("--project"),
            seated.project.as_os_str(),
        ],
        &zbktrn_borne(&syncing),
    )
    .expect("the sync reaches uv");

    assert!(
        !recalled.run.bkcl_landed(),
        "uv synced a package it was barred from building: {}",
        recalled.grievance, //
    );

    assert!(
        recalled.grievance.contains("lure-marrow")
            && recalled.grievance.contains("no binary distribution"),
        "uv's account does not name the package and the absent wheel: {}",
        recalled.grievance, //
    );
}

#[test]
fn bktrn_a_manifest_the_lock_does_not_answer_refuses_and_authors_nothing() {
    let seated = bktrn_python_seated("heel-python-stale", ">=3.12", "", "");

    let lock = seated.project.join("uv.lock");

    assert!(
        lock.is_file(),
        "the control: a lock stands at {} before the manifest is moved past it",
        seated.project.display(), //
    );

    let before = std::fs::read(&lock).expect("the authored lock reads");

    // THE MANIFEST MOVES OUT FROM UNDER THE LOCK, by declaring a dependency the
    // authored resolution never accounted for.
    seated.lure.bktu_write(
        "project/pyproject.toml",
        "[project]\nname = \"lure\"\nversion = \"0.0.1\"\nrequires-python = \">=3.12\"\n\
         dependencies = [\"a-name-no-index-carries\"]\n",
    );

    let err = bkcrn_python_at(
        seated.lure.bktu_root(),
        &bktre_lured(&seated.lure),
        &seated.collar,
        &seated.seat,
    )
    .expect_err("a manifest the lock does not answer refuses the converge");

    // WHAT THIS HURDLE PROVES IS THE KENNEL'S HALF, AND ITS NAME SAYS SO. Which
    // sentence uv gave — a lock that would have to change, a name no index
    // carries, a pin the requirement excludes — is uv's own and does not reach
    // this refusal at all: the converge hands uv this process's streams, so uv's
    // account goes to the operator's terminal rather than into the error. An
    // assertion here naming the lock's staleness would be reading a sentence
    // nothing in this process ever saw, which is how the first draft of this
    // hurdle went green while proving something about an absent lock. The stale
    // lock's own sentence is proven on the bench instead.
    assert!(
        err.contains("did not sync"),
        "the refusal is not the converge's own: {}",
        err, //
    );

    // AND IT NAMES THE DOOR ENTITLED TO RE-DERIVE A LOCK, rather than re-deriving.
    assert!(
        err.contains("lock-authoring door"),
        "the refusal does not name where a lock is authored: {}",
        err, //
    );

    // THE LOAD-BEARING ASSERTION: THE LOCK IS UNTOUCHED. This is the property the
    // whole posture exists for and the only one that would catch a converge that
    // quietly relocked to make itself succeed — a refusal can be read from the
    // exit, but authorship can only be read from the bytes.
    let after = std::fs::read(&lock).expect("the lock still reads");

    assert_eq!(
        before,
        after,
        "the converge re-derived the lock at {} instead of refusing, so a resolution nobody \
         reviewed would have landed under a green exit",
        lock.display(), //
    );
}

/// THE CONVERGE REFUSES AN UNHITCHED PROJECT, naming its declaration, and leaves
/// no environment standing. uv's real sync creates the environment before it
/// refuses a station outside the lock's supported environments, so a converge
/// that reached the sync would leave one standing hollow; the reading stands
/// between the install and the sync.
#[test]
fn bktrn_the_converge_refuses_an_unhitched_project_and_builds_no_environment() {
    let seated = bktrn_python_seated("heel-python-glandrop", ">=3.12", BKTRN_PYTHON_UNHITCHED, "");

    let refused = match bkcrn_python_at(
        seated.lure.bktu_root(),
        &bktre_lured(&seated.lure),
        &seated.collar,
        &seated.seat,
    ) {
        Ok(environed) => panic!(
            concat!(
                "the converge synced a project whose declaration no ",
                crate::bkg_breviary::bkg_bus_station_base!(),
                " satisfies, at {}"
            ),
            environed.environment.display(), //
        ),
        Err(refused) => refused,
    };

    assert!(
        refused.contains(crate::bkg_breviary::BKG_UNHITCHED_BASE) && refused.contains("nowhere"),
        "the converge's refusal does not name the declaration: {}",
        refused, //
    );
    assert!(
        !seated.seat.environment.exists(),
        "the converge left an environment standing at {}",
        seated.seat.environment.display(), //
    );
}

// eof
