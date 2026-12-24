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

//! Hurdles for the python family's palisade over uv's answers: an absent
//! environment, a seat whose record names no interpreter, and a project whose
//! lock declares this station away.

use crate::bkcx_python::bkcx_resolve;
use crate::bktre_resolve::bktre_lured;
use crate::bktrx_exemplar::bktrx_Bent;
use crate::bktx_python::{
    zbktx_seated, //
    ZBKTX_COLLAR,
};

#[test]
fn bktra_an_absent_environment_refuses_naming_the_converge() {
    let lure = zbktx_seated("verify-absent", &bktrx_Bent::default());
    let collar = bkcx_resolve(lure.bktu_root(), &bktre_lured(&lure), ZBKTX_COLLAR)
        .expect("the seated collar resolves")
        .collar;

    // THE SEAT IS POSED AT A DIRECTORY THAT STANDS AND HOLDS NOTHING, so the
    // refusal is about an absent environment rather than an absent root.
    let seat = crate::bkcrs_seat::bkcrs_seat_at(
        lure.bktu_loosebox(),
        std::path::Path::new("/posed/tackroom"),
        &collar,
    );

    let err = crate::bkcra_palisade::bkcra_verify_at(
        lure.bktu_root(),
        &bktre_lured(&lure),
        &collar,
        &seat,
    )
    .expect_err("an absent environment refuses");

    assert!(
        err.contains("heel"),
        "the refusal does not name the one door that writes an environment: {}",
        err, //
    );

    // AND IT SAYS WHY THERE IS NOTHING TO FIND BESIDE THE PROJECT, which is the
    // half a reader coming from a `.venv` habit actually needs.
    assert!(
        err.contains("outside the source tree"),
        "the refusal does not say where an environment stands: {}",
        err, //
    );
}

#[test]
fn bktra_a_posed_seat_with_no_marque_refuses_naming_heel() {
    let lure = zbktx_seated("marqueless", &bktrx_Bent::default());

    let collar = bkcx_resolve(lure.bktu_root(), &bktre_lured(&lure), ZBKTX_COLLAR)
        .expect("the seated collar resolves")
        .collar;

    // THE SEAT IS POSED RATHER THAN WRITTEN, on the kibble residence's own
    // precedent: the roots reading consults process-wide state every parallel
    // hurdle also reads, so a hurdle posing one by writing would decide its
    // neighbours' answers.
    let seat = crate::bkcrs_seat::bkcrs_seat_at(
        &lure.bktu_loosebox().join("posed"),
        &lure.bktu_root().join("tackroom"),
        &collar,
    );

    let err = crate::bkcra_palisade::bkcra_verify_at(
        lure.bktu_root(),
        &bktre_lured(&lure),
        &collar,
        &seat,
    )
    .expect_err("a seat carrying no environment refuses");

    assert!(
        err.contains("no environment stands"),
        "the refusal does not say what is missing: {}",
        err, //
    );

    // AND IT NAMES THE ONE DOOR THAT WRITES AN ENVIRONMENT. A python environment
    // stands outside the source tree by ruling, so a reader who is not sent to
    // the converge has nothing beside the project to find.
    assert!(
        err.contains("heel"),
        "the refusal does not name the converge: {}",
        err, //
    );
}

/// A PROJECT DECLARING AN ENVIRONMENT NO STATION SATISFIES IS UNHITCHED, read by
/// uv's sealed check ahead of every environment reading, and the verify refuses
/// naming the declaration rather than the converge, which cannot supply it.
///
/// THE CONTROL IS THE SAME SEATING UNDECLARED: installed and locked alike, it
/// reads nothing unhitched, so what the reading answered is the declaration.
#[test]
fn bktra_a_project_declaring_an_environment_no_station_satisfies_is_unhitched() {
    let control =
        crate::bktrn_environed::bktrn_python_seated("python-glandrop-control", ">=3.12", "", "");

    let read = crate::bkcra_palisade::bkcra_unhitched_at(
        control.lure.bktu_root(),
        &bktre_lured(&control.lure),
        &control.collar,
        &control.seat,
    )
    .expect("the reading over the control is taken");

    assert_eq!(
        read, None,
        concat!(
            "the control: an undeclared project read as declared out of this ",
            crate::bkg_breviary::bkg_bus_station_base!()
        ), //
    );

    let seated = crate::bktrn_environed::bktrn_python_seated(
        "python-glandrop",
        ">=3.12",
        crate::bktrn_environed::BKTRN_PYTHON_UNHITCHED,
        "",
    );

    let unhitched = crate::bkcra_palisade::bkcra_unhitched_at(
        seated.lure.bktu_root(),
        &bktre_lured(&seated.lure),
        &seated.collar,
        &seated.seat,
    )
    .expect("the reading over the declared project is taken")
    .unwrap_or_else(|| {
        panic!(concat!(
            "a project declaring an environment no ",
            crate::bkg_breviary::bkg_bus_station_base!(),
            " satisfies was not read as declared out of this ",
            crate::bkg_breviary::bkg_bus_station_base!()
        ))
    });

    assert!(
        unhitched.environments.contains("nowhere"),
        "the reading does not carry the project's own words: {:?}",
        unhitched, //
    );
    assert!(
        !seated.seat.environment.exists(),
        "the reading built an environment at {}",
        seated.seat.environment.display(), //
    );

    let refused = crate::bkcra_palisade::bkcra_verify_at(
        seated.lure.bktu_root(),
        &bktre_lured(&seated.lure),
        &seated.collar,
        &seated.seat,
    )
    .expect_err(concat!(
        "the verify passed a project declared out of this ",
        crate::bkg_breviary::bkg_bus_station_base!()
    ));

    assert!(
        refused.contains(crate::bkg_breviary::BKG_UNHITCHED_BASE) && refused.contains("nowhere"),
        "the verify's refusal does not name the declaration: {}",
        refused, //
    );
    assert!(
        !refused.contains(&crate::bkco_output::bkco_call(
            None,
            crate::bkco_output::BKCO_VERB_HEEL,
            Some(&seated.collar.name)
        )),
        "the verify's refusal names the converge, which cannot supply a declaration: {}",
        refused, //
    );
}

// eof
