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

//! Hurdles for a python collar's seat: where its environment and stores stand,
//! and what the kennel states to uv under each posture.

use crate::bkcx_python::bkcx_resolve;
use crate::bktre_resolve::bktre_lured;
use crate::bktrl_lockfile::zbktrl_lock;
use crate::bktrx_exemplar::bktrx_Bent;
use crate::bktu_lure::bktu_Lure;
use crate::bktx_python::{
    zbktx_seated, //
    ZBKTX_AT,
    ZBKTX_COLLAR,
};

/// The seat every composition hurdle below poses, over roots that stand nowhere.
///
/// POSED AND NEVER READ FROM THE ENVIRONMENT, which is the whole reason the
/// composition was split at its edge: the reading consults process-wide state
/// that every parallel neighbour also reads, and a hurdle writing it would be
/// deciding their answers.
fn zbktrs_posed_seat(lure: &bktu_Lure) -> crate::bkcrs_seat::bkcrs_Seat {
    let collar = bkcx_resolve(lure.bktu_root(), &bktre_lured(lure), ZBKTX_COLLAR)
        .expect("the seated collar resolves")
        .collar;

    crate::bkcrs_seat::bkcrs_seat_at(
        std::path::Path::new("/posed/derived"),
        std::path::Path::new("/posed/tackroom"),
        &collar,
    )
}

#[test]
fn bktrs_the_environment_stands_under_the_loosebox_and_never_in_the_project() {
    let lure = zbktx_seated("seat-environment", &bktrx_Bent::default());
    let seat = zbktrs_posed_seat(&lure);

    let said = seat.environment.to_string_lossy().into_owned();

    assert!(
        said.starts_with("/posed/derived"),
        "the environment stands at {} rather than under the derived root",
        said, //
    );

    // THE KENNEL'S QUARTER STANDS BETWEEN THE ROOT AND THE PROJECT, which is what
    // says whose the directory is in a root the kennel shares with other tenants.
    assert!(
        said.contains("/bkk/"),
        "the environment {} names no kennel quarter",
        said, //
    );

    // KEYED ON THE PROJECT'S PATH AND NOT ON THE COLLAR'S NAME, which is the
    // ruling that lets several collars share one project without each getting a
    // full copy of its environment.
    assert!(
        said.ends_with(ZBKTX_AT),
        "the environment {} is not keyed on the project's own path",
        said, //
    );

    assert!(
        !said.contains(ZBKTX_COLLAR),
        "the environment {} is keyed on the collar, so two collars over one project would build \
         two environments",
        said, //
    );
}

#[test]
fn bktrs_the_stores_stand_in_the_tackroom_quarter_and_the_executables_do_not() {
    let lure = zbktx_seated("seat-stores", &bktrx_Bent::default());
    let seat = zbktrs_posed_seat(&lure);

    for (label, path) in [("store", &seat.store), ("cache", &seat.cache)] {
        let said = path.to_string_lossy().into_owned();
        assert!(
            said.starts_with("/posed/tackroom/bkk/"),
            "the {} stands at {} rather than in the kennel's tackroom quarter",
            label,
            said, //
        );
    }

    // THE EXECUTABLE DIRECTORY IS A GUARD AND STANDS WITH THE CHECKOUT, never in
    // the shared store: what it exists to displace is uv's default, a directory
    // on the operator's own PATH in the operator's own home, and a guard placed
    // in the tackroom would be shared by every checkout on the station.
    let executables = seat.executables.to_string_lossy().into_owned();
    assert!(
        executables.starts_with("/posed/derived"),
        "the executable guard stands at {} rather than under the derived root",
        executables, //
    );
}

#[test]
fn bktrs_the_stated_roster_names_every_root_the_seat_carries() {
    let lure = zbktx_seated("stated-roots", &bktrx_Bent::default());
    let seat = zbktrs_posed_seat(&lure);

    let stated = crate::bkcrs_seat::bkcrs_stated(&seat, crate::bkcrs_seat::bkcrs_Posture::Sealed);

    let held = |name: &str| -> String {
        stated
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.to_string_lossy().into_owned())
            .unwrap_or_else(|| {
                panic!(
                    "the roster states no {}",
                    name, //
                )
            })
    };

    assert_eq!(
        held("UV_PROJECT_ENVIRONMENT"),
        seat.environment.to_string_lossy()
    );
    assert_eq!(held("UV_PYTHON_INSTALL_DIR"), seat.store.to_string_lossy());
    assert_eq!(held("UV_CACHE_DIR"), seat.cache.to_string_lossy());
    assert_eq!(
        held("UV_PYTHON_BIN_DIR"),
        seat.executables.to_string_lossy()
    );

    // PYTHON'S OWN NAME, AND THE ONLY ONE ON THIS ROSTER THAT IS. It stands here
    // because the roster is what reaches the child's child: what the kennel
    // spawns is uv, and what uv spawns is an interpreter that would otherwise
    // write a `__pycache__` beside every module it imports — inside the source
    // tree, which was observed leaving a lure dirty enough that the next drive
    // refused the repository it had just run over.
    assert_eq!(held("PYTHONPYCACHEPREFIX"), seat.bytecode.to_string_lossy());

    // THE PREFERENCE AND THE SUPPRESSION ARE STATED ON EVERY POSTURE, the second
    // being the guard that must not depend on a door remembering a flag.
    assert_eq!(held("UV_PYTHON_PREFERENCE"), "only-managed");
    assert_eq!(held("UV_PYTHON_INSTALL_BIN"), "0");

    // AND SO IS THE GLOBAL BUILD BAR, false here: a door inheriting it from its
    // launcher would refuse the project's own build and read as a build fault.
    assert_eq!(held("UV_NO_BUILD"), "0");
}

#[test]
fn bktrs_only_the_fetching_posture_lifts_downloads_and_only_the_sealed_one_is_offline() {
    let lure = zbktx_seated("postures", &bktrx_Bent::default());
    let seat = zbktrs_posed_seat(&lure);

    let read = |posture: crate::bkcrs_seat::bkcrs_Posture, name: &str| -> String {
        crate::bkcrs_seat::bkcrs_stated(&seat, posture)
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.to_string_lossy().into_owned())
            .unwrap_or_else(|| {
                panic!(
                    "the roster states no {}",
                    name, //
                )
            })
    };

    use crate::bkcrs_seat::bkcrs_Posture;

    // THE ROUTINE-DOWNLOAD RULING, READ OFF THE ROSTER. Only the converge's
    // install step may fetch an interpreter, and it is the only posture that
    // lifts the download knob.
    assert_eq!(read(bkcrs_Posture::Sealed, "UV_PYTHON_DOWNLOADS"), "never");
    assert_eq!(
        read(bkcrs_Posture::Reaching, "UV_PYTHON_DOWNLOADS"),
        "never"
    );
    assert_eq!(
        read(bkcrs_Posture::Authoring, "UV_PYTHON_DOWNLOADS"),
        "never"
    );
    assert_eq!(
        read(bkcrs_Posture::Fetching, "UV_PYTHON_DOWNLOADS"),
        "manual"
    );

    // EVERY POSTURE STATES THE OFFLINE KNOB, and the reaching ones state it
    // FALSE rather than leaving it off: uv refuses an empty boolean outright, so
    // clearing one by stating nothing is not available, and an unstated knob
    // would be inherited from whatever door launched this one.
    assert_eq!(read(bkcrs_Posture::Sealed, "UV_OFFLINE"), "1");
    assert_eq!(read(bkcrs_Posture::Reaching, "UV_OFFLINE"), "0");
    assert_eq!(read(bkcrs_Posture::Authoring, "UV_OFFLINE"), "0");
    assert_eq!(read(bkcrs_Posture::Fetching, "UV_OFFLINE"), "0");

    // THE GLOBAL BUILD BAR IS TRUE AT THE LOCK-AUTHORING DOOR ALONE. The
    // converge's sync reaches as the lock door does and is NOT barred globally,
    // because the global form refuses the project's own editable build; its bar
    // is per package and rides beside the roster.
    assert_eq!(read(bkcrs_Posture::Authoring, "UV_NO_BUILD"), "1");
    assert_eq!(read(bkcrs_Posture::Reaching, "UV_NO_BUILD"), "0");
    assert_eq!(read(bkcrs_Posture::Sealed, "UV_NO_BUILD"), "0");
    assert_eq!(read(bkcrs_Posture::Fetching, "UV_NO_BUILD"), "0");
}

#[test]
fn bktrs_the_per_package_bar_names_the_lock_packages_but_the_projects_own() {
    let lure = zbktx_seated("barred-roster", &bktrx_Bent::default());

    // A LOCK CARRYING THE PROJECT, A WHEELED PACKAGE AND A SOURCED ONE: the
    // roster names both packages and never the project, whatever each carries.
    lure.bktu_write(
        &format!(
            "{}/uv.lock",
            ZBKTX_AT, //
        ),
        &zbktrl_lock(&["alpha"], &["beta"], &["alpha"], &["beta"]),
    );

    let barred = crate::bkcrl_lockfile::bkcrl_lock_packages(&lure.bktu_root().join(ZBKTX_AT))
        .expect("the posed lock reads");

    assert_eq!(barred, vec!["alpha".to_string(), "beta".to_string()]);

    let (name, value) = crate::bkcrs_seat::bkcrs_barred(&barred);
    assert_eq!(name, "UV_NO_BUILD_PACKAGE");
    assert_eq!(value.to_string_lossy(), "alpha beta");

    // AN EMPTY ROSTER IS STATED EMPTY, uv accepting it, so a dependency-free
    // project meets the same variable every other one does.
    let (_, empty) = crate::bkcrs_seat::bkcrs_barred(&[]);
    assert!(empty.is_empty());
}

#[test]
fn bktrs_no_stated_value_is_empty_because_uv_refuses_an_empty_boolean() {
    let lure = zbktx_seated("stated-nonempty", &bktrx_Bent::default());
    let seat = zbktrs_posed_seat(&lure);

    use crate::bkcrs_seat::bkcrs_Posture;

    // DRIVEN AT THE BENCH AND HELD HERE. uv answers an empty boolean with
    // `expected a boolish value` and refuses the whole invocation, so a roster
    // that cleared a knob by stating nothing would kill every converge under it
    // — and would do it in a sentence naming uv rather than this kennel.
    for posture in [
        bkcrs_Posture::Sealed,
        bkcrs_Posture::Reaching,
        bkcrs_Posture::Authoring,
        bkcrs_Posture::Fetching,
    ] {
        for (name, value) in crate::bkcrs_seat::bkcrs_stated(&seat, posture) {
            assert!(
                !value.is_empty(),
                "{} is stated empty under {:?}, and uv refuses an empty value",
                name,
                posture, //
            );
        }
    }
}

#[test]
fn bktrs_the_bytecode_root_stands_under_the_loosebox_and_never_beside_the_sources() {
    let lure = zbktx_seated("bytecode", &bktrx_Bent::default());

    let collar = bkcx_resolve(lure.bktu_root(), &bktre_lured(&lure), ZBKTX_COLLAR)
        .expect("the seated collar resolves")
        .collar;

    let loosebox = lure.bktu_loosebox().join("posed");
    let seat =
        crate::bkcrs_seat::bkcrs_seat_at(&loosebox, &lure.bktu_root().join("tackroom"), &collar);

    assert!(
        seat.bytecode.starts_with(&loosebox),
        "the bytecode root stands outside the derived root: {}",
        seat.bytecode.display(), //
    );

    // AND NEVER INSIDE THE CHECKOUT, which is the property that matters: bytecode
    // written beside a module is bytecode written into a tracked tree, and the
    // door refuses a repository carrying it.
    assert!(
        !seat.bytecode.starts_with(lure.bktu_root()),
        "the bytecode root stands inside the source tree: {}",
        seat.bytecode.display(), //
    );
}

// eof
