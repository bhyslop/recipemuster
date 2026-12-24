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

//! The substrate seat a lure lays down inside itself: the trampoline, moorings,
//! station file, coordinator and tabtarget a dispatch needs, so the substrate is
//! driven through its own door rather than sourced bare.

use super::bktrh_toolchain::BKTRH_TACKROOM_STEM;
use super::bktri_drive::{
    zbktri_strip, //
    BKTRI_FEEDROOM_VAR,
    ZBKTRI_FOLIO_FAMILY,
};
use super::bktu_lure::{
    bktu_Lure, //
    ZBKTU_MOORINGS,
};
use std::path::{
    Path,
    PathBuf, //
};
use std::process::{
    Command,
    Output, //
};

/// What a COMPOSED SEAT does not inherit, which is every channel the substrate
/// speaks across an exec.
///
/// WIDE ON PURPOSE, and the mirror of the roster a bare kennel spawn is stripped
/// by: a composed seat is a repository of its own and re-establishes every one of
/// these for itself, so a value the outer dispatch set that survived into it would
/// make the hurdle's verdict a function of the driver. `BURE_` passes untouched, being the
/// substrate's operator-ambient channel by design. `BUC_` crosses nothing now,
/// and comes off because a runner launched under an older dispatch still holds
/// that dispatch's command-module verbosity exported.
const ZBKTRB_SEAT_STRIPPED: &[&str] = &[
    "BUC_",
    "BURC_",
    "BURD_",
    "BURS_",
    "BURV_",
    ZBKTRI_FOLIO_FAMILY,
    BKTRI_FEEDROOM_VAR, //
];

/// The seat's own door: the tabtarget a hurdle dispatches through, and the only
/// way into the seat. The colophon is the lure's own word, so nothing in a
/// composed tree can be mistaken for an estate door.
const ZBKTRB_TABTARGET: &str = "tt/lure-t.Trivial.sh";

/// The colophon `ZBKTRB_TABTARGET` carries, which the dispatch splits out and
/// hands the coordinator as its first argument. Named here because a hurdle
/// asserting that the command reached the coordinator asserts against the same
/// string the inscription spells.
pub const BKTRB_COLOPHON: &str = "lure-t";

fn zbktrb_substrate() -> PathBuf {
    // TWO SEGMENTS UP, not one: the kennel's manifest stands at the crate's own
    // address, the address stands beneath the kit directory, and the kit
    // directory is what a tools directory carries. The kit directory is a
    // delivery name and constrains nothing, so the walk counts segments rather
    // than reading either name.
    let substrate = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .unwrap_or_else(|| {
            panic!(
                "the kennel's manifest stands at an address beneath a kit directory, \
                 and that kit directory under a tools directory: {}",
                env!("CARGO_MANIFEST_DIR"), //
            )
        })
        .to_path_buf();

    let gate = substrate.join("buk").join("bul0/bul_turnpike.sh");
    assert!(
        gate.is_file(),
        "no substrate stands at {}: a seat is composed against the kit in the tree \
         the hurdle runs in, and this tree carries none",
        gate.display(), //
    );

    substrate
}

/// The word that climbs from a tools directory to a file standing outside it:
/// the relative path from the one to the other, both settled first, so the
/// trampoline's join of the tools directory onto the word lands on the file.
fn zbktrb_climb(tools: &Path, file: &Path) -> String {
    let settle = |path: &Path| {
        std::fs::canonicalize(path).unwrap_or_else(|e| {
            panic!(
                "{} does not settle: {}",
                path.display(),
                e, //
            )
        })
    };
    let from = settle(tools);
    let parent = settle(file.parent().expect("the file stands in a directory"));
    let to = parent.join(file.file_name().expect("the file has a name"));
    let from: Vec<_> = from.components().collect();
    let to: Vec<_> = to.components().collect();
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut climb: Vec<String> = vec!["..".to_string(); from.len() - shared];
    climb.extend(
        to[shared..]
            .iter()
            .map(|part| part.as_os_str().to_string_lossy().into_owned()),
    );
    climb.join("/")
}

impl bktu_Lure {
    /// Lay a substrate seat down in this lure: a tree the substrate can be
    /// dispatched in, and hand back the tabtarget that enters it.
    ///
    /// What a seat must carry is the substrate's own law, and this restates none
    /// of it. What it composes is that law's answer for a tree standing under the
    /// temp root: the trampoline, the moorings with their regime and station
    /// files, the coordinator whose body the hurdle supplies, and one tabtarget.
    ///
    /// THE SUBSTRATE IS REACHED BY PATH AND NEVER COPIED. `BURC_TOOLS_DIR` names
    /// the tools directory of the tree the hurdle is running in, so the kit under
    /// test is the one standing in that tree — the same bytes the suite was built
    /// from, rather than a copy free to drift from them.
    ///
    /// THE COORDINATOR STANDS OUTSIDE THE TOOLS DIRECTORY, in the seat's
    /// moorings, so the door names it by a word that climbs out of that
    /// directory: the relative path from the tools directory to it, which the
    /// trampoline's join resolves. Every hurdle dispatching through a seat
    /// therefore drives the climbing form.
    pub fn bktrb_substrate_seat(&self, coordinator: &str) -> PathBuf {
        let substrate = zbktrb_substrate();

        // The seat's own trampoline. It is the SOLE FILE THAT KNOWS THIS SEAT'S
        // moorings directory name, which is why a composed seat carries one of
        // its own rather than borrowing the estate's.
        self.zbktu_program(
            "tt/z-coachman.sh",
            &format!(
                r##"#!/bin/bash
# The seat's own tabtarget trampoline.
set -u

z_dir="${{BASH_SOURCE[0]%/*}}"
case "${{z_dir}}" in
  /*) ;;
  *)  z_dir="${{PWD}}/${{z_dir}}" ;;
esac

z_moorings_dir="{moorings}"

z_canonical="set -- '<kit>/<id>_workbench.sh[ buuc_…]' \"\$@\""

z_workbench=""
test "$#" -lt 2 || z_workbench="${{2%% *}}"
case "${{z_workbench}}" in
  /*) z_workbench="" ;;
  *_workbench.sh) ;;
  *) z_workbench="" ;;
esac
test -n "${{z_workbench}}" || {{
  echo "z-coachman: no configuration naming a workbench was handed; it is said on one line ahead of the exec: ${{z_canonical}}" >&2
  exit 1
}}

cd -P "${{z_dir}}/.." || {{ echo "z-coachman: cannot cd to repo root" >&2; exit 1; }}

z_regime="${{PWD}}/${{z_moorings_dir}}/burc.env"
z_tools=""
z_line=""
while IFS= read -r z_line || test -n "${{z_line}}"; do
  case "${{z_line}}" in
    BURC_TOOLS_DIR=*) z_tools="${{z_line#BURC_TOOLS_DIR=}}" ;;
  esac
done < "${{z_regime}}" || {{ echo "z-coachman: cannot read ${{z_regime}}" >&2; exit 1; }}
case "${{z_tools}}" in
  ''|*[\"\'\$\`\\#[:space:]]*)
    echo "z-coachman: ${{z_regime}} names no literal tools directory" >&2
    exit 1
    ;;
esac

test -f "${{z_tools}}/${{z_workbench}}" || {{
  echo "z-coachman: no workbench '${{z_workbench}}' (looked for ${{z_tools}}/${{z_workbench}} beneath ${{PWD}}), named by the configuration line: ${{z_canonical}}" >&2
  exit 1
}}

exec "${{z_tools}}/buk/bul0/bul_turnpike.sh" "${{z_tools}}/${{z_workbench}}" "${{2}}" "${{PWD}}" "${{PWD}}/${{z_moorings_dir}}" "${{1}}" "${{@:3}}"
"##,
                moorings = ZBKTU_MOORINGS, //
            ),
        );

        // The regime file. The temp, output and log roots stand INSIDE the lure:
        // a seat that borrowed the suite's own would write its record into the
        // tree under test and take that tree's temp directory for its scratch.
        // The endonym is the lure's own, stated: the regime requires one and
        // derives it from nothing.
        self.bktu_write(
            &format!(
                "{}/burc.env",
                ZBKTU_MOORINGS, //
            ),
            &format!(
                "BURC_STATION_FILE={moorings}/burs.env\n\
                 BURC_TABTARGET_DIR=tt\n\
                 BURC_TABTARGET_DELIMITER=.\n\
                 BURC_TOOLS_DIR={substrate}\n\
                 BURC_PROJECT_ROOT=..\n\
                 BURC_ENDONYM=buon_lure\n\
                 BURC_MANAGED_KITS=buk\n\
                 BURC_TEMP_ROOT_DIR=temp\n\
                 BURC_OUTPUT_ROOT_DIR=output\n\
                 BURC_LOOSEBOX_ROOT_DIR=loosebox\n\
                 BURC_LOG_LAST=last\n\
                 BURC_LOG_EXT=txt\n",
                moorings = ZBKTU_MOORINGS,
                substrate = substrate.display(), //
            ),
        );

        // The station file the BURS regime names. A dispatch that cannot find one
        // refuses, which is the substrate's law rather than a defect to route
        // around, so the seat provides exactly the fields the regime enrolls.
        self.bktu_write(
            &format!(
                "{}/burs.env",
                ZBKTU_MOORINGS, //
            ),
            &format!(
                "BURS_LOG_DIR=logs\nBURS_USER=kennel\nBURS_TINCTURE=k\nBURS_TACKROOM=../{}base\n",
                BKTRH_TACKROOM_STEM, //
            ),
        );

        // The coordinator: the seat's own formulary, and the hurdle's to write.
        // The dispatch hands it the colophon as its first argument.
        self.zbktu_program(
            &format!(
                "{}/lure_workbench.sh",
                ZBKTU_MOORINGS, //
            ),
            coordinator,
        );

        // The door, naming the coordinator by the word that climbs from the
        // tools directory to it.
        let climb = zbktrb_climb(
            &substrate,
            &self.root.join(ZBKTU_MOORINGS).join("lure_workbench.sh"),
        );
        self.zbktu_program(
            ZBKTRB_TABTARGET,
            &format!(
                "#!/bin/bash\n\
                 set -- '{climb}' \"$@\"\n\
                 exec \"${{BASH_SOURCE[0]%/*}}/z-coachman.sh\" \"${{0##*/}}\" \"${{@}}\"\n",
            ),
        );

        // What the dispatch composes as it runs, which a seat keeps out of its own
        // commit exactly as a consumer tree keeps them out of its own.
        self.bktu_write(".gitignore", "logs/\noutput/\ntemp/\n");

        self.bktu_commit("lay down the substrate seat");

        self.root.join(ZBKTRB_TABTARGET)
    }

    /// Dispatch a tabtarget the seat composed and hand back what the child said.
    ///
    /// OBSERVED FROM OUTSIDE THE SHELL. The child's exit code and both its streams
    /// are read here, in a process the dispatch cannot reach, which is the posture
    /// a harness asserting on a bash process is required to hold.
    ///
    /// THE SEAT ESTABLISHES ITS OWN REGIMES. This process is itself running under
    /// a dispatch, so it carries that dispatch's `BURC_` and `BURD_` values and
    /// whatever `BURV_` overrides the session set. Inherited, they would point the
    /// seat's log family and temp root back at the tree the suite is running in —
    /// which is the one thing the seat composes its own for. `BURE_` passes
    /// untouched, being the substrate's operator-ambient channel by design.
    ///
    /// THE WORKING DIRECTORY IS DELIBERATELY NOT SET. Normalizing it to the repo
    /// root is the trampoline's own responsibility, so a dispatch driven from
    /// wherever the runner happens to stand is what proves the seat's trampoline
    /// does its job.
    pub fn bktrb_dispatch(&self, tabtarget: &Path, args: &[&str]) -> Output {
        self.bktrb_dispatch_stating(tabtarget, args, &[])
    }

    /// Dispatch a tabtarget the seat composed, STATING the environment the
    /// station hands it, and hand back what the child said.
    ///
    /// THE SAME DISPATCH AS ABOVE, with what a hurdle states laid over the strip
    /// — a path with a program of the hurdle's own ahead of the station's, most
    /// often — so a planted station and a plain one reach the seat the same way.
    #[allow(dead_code)]
    pub fn bktrb_dispatch_stating(
        &self,
        tabtarget: &Path,
        args: &[&str],
        stated: &[(&str, &std::ffi::OsStr)],
    ) -> Output {
        let mut child = Command::new(tabtarget);
        child.args(args);

        // THE STRIP IS BY PREFIX AND HAS TO REACH EVERY CHANNEL THE SUBSTRATE
        // SPEAKS ACROSS AN EXEC, not merely the regime ones. A composed seat is
        // a repository of its own and must answer for itself; a variable the
        // outer dispatch set that survives into it makes the hurdle's verdict a
        // function of which tabtarget happened to drive the suite.
        //
        // `BUZ_` is the one this list first missed, and it is the worst one to
        // miss: it is the ZIPPER'S FOLIO CHANNEL — how a tabtarget's imprint
        // reaches its coordinator — so what leaks through it is precisely a
        // CALLER'S ARGUMENT. Driving this suite as `tt/bkw-m.Mush.sh
        // suite-buk` put `BUZ_FOLIO=suite-buk` in this process's environment,
        // the composed seat's whistle read it as its own argument, and three
        // whistle hurdles went red against a refusal meant for somebody else.
        // The same suite driven through a door taking no imprint was green, so
        // the failure moved with the DRIVER rather than with the work — which is
        // the shape that makes a leak like this read as a real regression.
        zbktri_strip(&mut child, ZBKTRB_SEAT_STRIPPED);

        for (name, value) in stated {
            child.env(name, value);
        }

        child.output().unwrap_or_else(|err| {
            panic!(
                "could not dispatch {}: {}",
                tabtarget.display(),
                err, //
            )
        })
    }
}

// eof
