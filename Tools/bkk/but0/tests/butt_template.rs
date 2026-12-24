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

//! The bootstrap seed's hand-placed shapes are what the kit's own doors emit.
//!
//! A first repository has a bootstrap to break: no door runs before a tabtarget
//! exists to reach it, so the first is placed by hand. The starter kit carries
//! it as a template, and a template is a COPY — the tabtarget doors in
//! `buut_tabtarget.sh` are the only authority on the shape. This hurdle is what
//! keeps the copy honest: it drives those doors for the seed's own name and
//! holds the template, its header stripped, byte for byte against what they
//! wrote.
//!
//! THE TEMPLATES ARE REACHED BY PATH AND NEVER COPIED, on the same ground the
//! substrate is. The starter kit stands beside the substrate under the tools
//! directory this suite was built from, so the hurdle judges the templates a
//! parcel would carry rather than a second spelling of them kept here.
//!
//! THIS HURDLE RIDES A COURSE OF ITS OWN, `bun_template`, and never the
//! substrate's. A repository may carry the substrate without the starter kit,
//! so the target is declared out of the manifest's default run and its collar
//! ships in the starter kit's brood: where that kit stands the course runs and
//! the templates are judged, and where it does not the course is never weaned.
//! A tree whose course runs without the kit is red naming the file it lacks.
//!
//! THE STRIP IS THE RECEIVER'S OWN INSTRUCTION, applied mechanically. Each
//! template names its header as every line after the first through the blank
//! line that ends it; the strip below deletes exactly that and nothing else, so
//! a template whose header outgrew its instruction fails here rather than
//! leaving its receiver with a file the doors would never have written.
//!
//! OBSERVED FROM OUTSIDE THE DISPATCH, as every hurdle here is.

#![deny(warnings)]

use but::buth_hurdle::buth_Bench;
use but::buts_seat::buts_substrate;

/// The modules the emitting doors need, and no more. The validation module and
/// the dispatch and config regimes are the command module's to load: the seat's
/// dispatch hands its coordinator the pointer, so they stand kindled.
const BUTT_MODULES: &[&str] = &[
    "buy0/buym_yelp.sh",
    "buc0/buc_command.sh",
    "buu0/buut_tabtarget.sh", //
];

/// Where the coordinator lays what the doors wrote, relative to the seat.
const BUTT_EMITTED: &str = "emitted";

/// The seed tabtarget's name, which the template's header names as its target.
const BUTT_SEED_TABTARGET: &str = "buw-tt-cbl.CreateTabTargetBatchLogging";

/// A name the positive control writes under, standing for no door.
const BUTT_CONTROL_TABTARGET: &str = "bujt-control.NologControl";

/// The line every template's header carries, so the strip can prove it removed
/// a header rather than an arbitrary run of lines.
const BUTT_HEADER_MARK: &str = "# TEMPLATE";

/// Drive the two tabtarget doors in a composed seat, and return the seat so its
/// files can be read.
///
/// THE DOORS ARE THE KIT'S EXTERNAL FUNCTIONS, called as their workbench calls
/// them, with the folio in `BUZ_FOLIO`: the workbench's path beneath the tools
/// directory, which the doors find standing there. Each writes its tabtarget
/// beneath the working directory, so the coordinator stands at the repository
/// root the dispatch composed.
fn zbutt_emit() -> buth_Bench {
    let bench = buth_Bench::buth_seat(
        "substrate-seed-templates",
        BUTT_MODULES,
        &format!(
            "buc_context \"bujt\"\n\
             zbuut_kindle\n\
             cd \"${{BURD_CONFIG_DIR}}/..\"\n\
             mkdir -p tt {emitted}\n\
             BUZ_FOLIO=buk/buw0/buw0_workbench.sh buut_tabtarget_batch_logging {seed}\n\
             BUZ_FOLIO=buk/buw0/buw0_workbench.sh buut_tabtarget_batch_nolog {control}\n\
             cp tt/{seed}.sh {emitted}/tabtarget.sh\n\
             cp tt/{control}.sh {emitted}/control.sh\n",
            emitted = BUTT_EMITTED,
            seed = BUTT_SEED_TABTARGET,
            control = BUTT_CONTROL_TABTARGET, //
        ),
    );
    bench.buth_drive(&[]).buth_thrived();
    bench
}

/// A starter kit template, its header stripped as the template instructs.
fn zbutt_template(basename: &str) -> String {
    let path = buts_substrate()
        .parent()
        .expect("the substrate stands under a tools directory")
        .join("bpk")
        .join("bpt0")
        .join(basename);
    let whole = std::fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!(
            "the tree carries no {}: {}",
            path.display(),
            err, //
        )
    });

    let mut lines = whole.split_inclusive('\n');
    let first = lines.next().expect("a template has a first line");

    let mut header = String::new();
    let mut ended = false;
    for line in lines.by_ref() {
        if line == "\n" {
            ended = true;
            break;
        }
        header.push_str(line);
    }
    assert!(
        ended,
        "{} carries no blank line ending its header",
        path.display(), //
    );
    assert!(
        header.contains(BUTT_HEADER_MARK),
        "what {} strips as its header carries no {:?} line:\n{}",
        path.display(),
        BUTT_HEADER_MARK,
        header, //
    );

    let mut kept = first.to_string();
    kept.extend(lines);
    kept
}

#[test]
fn butt_the_seed_templates_are_what_the_doors_emit() {
    let bench = zbutt_emit();

    assert_eq!(
        zbutt_template("bpt_tabtarget.sh"),
        bench.buth_read(&format!(
            "{}/tabtarget.sh",
            BUTT_EMITTED, //
        )),
        "the {} template, stripped, is what the batch door keeping a {} writes",
        bkk::bkg_breviary::BKG_BUS_TABTARGET_BASE,
        bkk::bkg_breviary::BKG_BUS_STATION_LOG_BASE, //
    );

    // THE POSITIVE CONTROL. The nolog door writes the same stub with one flag
    // line more, so a comparison that could not tell those two apart — an empty
    // read, a strip that swallowed the body, an emission that never happened —
    // would pass above and fail here.
    let control = bench.buth_read(&format!(
        "{}/control.sh",
        BUTT_EMITTED, //
    ));
    assert!(
        !control.is_empty(),
        "the control door wrote something", //
    );
    assert_ne!(
        zbutt_template("bpt_tabtarget.sh"),
        control,
        "the {} template differs from the nolog door's output",
        bkk::bkg_breviary::BKG_BUS_TABTARGET_BASE, //
    );
}

// eof
