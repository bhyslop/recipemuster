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

//! The kibble seats a lure poses: a haynet, a kibble root one hurdle owns, and
//! the station seat that carries none.
//!
//! A fake kibble is composed on a haynet alone, over an archive this module
//! serves; the estate's own kibbles are laid into a lure through the station
//! seat, as declarations the station's residences answer to. Which seat a hurdle
//! holds is its type, and no conversion leads from one to the other.

use super::bktri_drive::BKTRI_FEEDROOM_VAR;
use super::bktu_lure::{
    bktu_Lure,
    zbktu_put, //
    ZBKTU_BROOD,
    ZBKTU_MOORINGS,
    ZBKTU_WEANED,
};
use std::path::{
    Path,
    PathBuf, //
};
use std::process::{
    Command,
    Output, //
};

/// The estate's own nextest kibble, named here so a lure laying it down
/// reaches the one directory that declaration stands in. It is the kennel's
/// own constant read from the other side, and the two are asserted equal by a
/// hurdle rather than merely intended to agree.
const ZBKTRQ_NEXTEST_KIBBLE: &str = "bki_nextest";

/// The estate's own uv kibble, read from the other side exactly as the nextest
/// one above is.
const ZBKTRQ_UV_KIBBLE: &str = "bki_uv";

/// Where a lure's haynet stands beneath its temp directory.
const ZBKTRQ_HAYNET: &str = "haynet";

/// A POSED SEAT: a kibble root one hurdle owns, beneath its own dispatch temp
/// directory, and the only seat a fake kibble is composed on.
///
/// THE ROOT IS CARRIED AND NEVER SHARED. Every converge over this seat is handed
/// it — in process as the argument, on a bare kennel spawn as the kennel's own
/// variable stated on the child — so two hurdles holding one kibble name own two
/// residences, and no hurdle's converge can land where another's asserts.
///
/// THE ROOT IS NEVER PRE-CREATED. The converge's lock makes it, so a refusal
/// hurdle finding the root standing after its drive has proven the root was
/// read — which is the one thing a seat a door ignored cannot fake.
///
/// NO CONVERSION LEADS FROM IT TO A STATION SEAT, nor from one to it: a hurdle
/// holds the seat its store is, and the type is that decision.
pub struct bktrq_Haynet {
    root: PathBuf,
}

impl bktrq_Haynet {
    /// The root this seat carries.
    #[allow(dead_code)]
    pub fn bktrq_root(&self) -> &Path {
        &self.root
    }

    /// Lay a kibble down in the lure over the archive the lure serves, named as
    /// the caller names it and declaring the seal the caller hands it.
    ///
    /// ON THIS SEAT ALONE, because a fake kibble converged anywhere but a root
    /// its hurdle owns would land in the station's shared store. The name is the
    /// caller's and keys nothing: the residence is keyed on this seat.
    #[allow(dead_code)]
    pub fn bktrq_kibble_seat(&self, lure: &bktu_Lure, kibble: &str, seal: &str) {
        lure.zbktrq_kibble_lay(kibble, seal);
    }

    /// Where a kibble of the lure's served program, converged over this seat,
    /// lands its binary — composed the way the door composes it, so a hurdle
    /// asserts against the same path.
    #[allow(dead_code)]
    pub fn bktrq_kibble_residence(&self, kibble: &str) -> PathBuf {
        self.root
            .join(kibble)
            .join(bktu_Lure::BKTRQ_KIBBLE_VERSION)
            .join(bktu_Lure::BKTRQ_KIBBLE_PROGRAM)
    }

    /// Run the kennel as a child over a lure with this seat's root stated, and
    /// hand back what it said.
    #[allow(dead_code)]
    pub fn bktrq_drive_door(&self, lure: &bktu_Lure, kennel: &Path, door: &[&str]) -> Output {
        lure.zbktri_spawn(
            kennel,
            door,
            &[(BKTRI_FEEDROOM_VAR, self.root.as_os_str())],
            &[],
        )
    }
}

/// A STATION SEAT: it carries no root, and a hurdle holding one reaches the
/// station's real residences through the kennel's own reader and no other way.
///
/// THE ESTATE'S OWN KIBBLES ARE LAID THROUGH IT, because what a lure copies of
/// them is the declaration the station's residences answer to: a hurdle reaching
/// the residence heel already wrote is reading the station, and saying so in the
/// type is what keeps a reader of the hurdle from mistaking it for one that owns
/// its store. A drive over the lure itself is a drive over this seat, the posed
/// root being stripped from every such spawn.
///
/// IT NEVER WRITES THE STATION'S STORE, and nothing on it composes a kibble the
/// lure invents: that is a haynet's alone.
pub struct bktrq_Stationed {
    _unposed: (),
}

impl bktrq_Stationed {
    /// Lay the estate's own nextest kibble down in a lure.
    #[allow(dead_code)]
    pub fn bktrq_nextest_seat(&self, lure: &bktu_Lure) {
        lure.zbktrq_nextest_seat();
    }

    /// Lay the estate's own nextest kibble down in a lure WITH ITS VERSION
    /// MOVED, so its residence is one nothing has ever placed.
    #[allow(dead_code)]
    pub fn bktrq_nextest_seat_unplaced(&self, lure: &bktu_Lure, version: &str) {
        lure.zbktrq_nextest_seat_unplaced(version);
    }

    /// Lay the estate's own uv kibble down in a lure.
    #[allow(dead_code)]
    pub fn bktrq_uv_seat(&self, lure: &bktu_Lure) {
        lure.zbktrq_uv_seat();
    }

    /// Lay the estate's own uv kibble down in a lure WITH ITS VERSION MOVED, so
    /// its residence is one nothing has ever placed.
    #[allow(dead_code)]
    pub fn bktrq_uv_seat_unplaced(&self, lure: &bktu_Lure, version: &str) {
        lure.zbktrq_uv_seat_unplaced(version);
    }
}

/// One field's value out of a regime file's text.
///
/// A HURDLE'S OWN NARROW READING, deliberately not the reader crate's. What this
/// serves is a REWRITE — the value is wanted so the same assignment can be
/// spelled again with a different one — and the reader crate answers with the
/// joined value rather than with the line, which is not what a substitution
/// needs.
fn zbktrq_declared(text: &str, field: &str) -> String {
    text.lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix(&format!(
                    "{}=",
                    field, //
                ))
                .map(|rest| rest.trim().trim_matches('"').to_string())
        })
        .unwrap_or_else(|| {
            panic!(
                "the declaration carries no {}",
                field, //
            )
        })
}

impl bktu_Lure {
    /// The program the composed kibble seat declares, and its version.
    ///
    /// Named here rather than spelled at each hurdle so that a hurdle asserting
    /// against a kibble and the surface composing it cannot come to disagree
    /// about what it is called.
    #[allow(dead_code)]
    pub const BKTRQ_KIBBLE_PROGRAM: &'static str = "lure-fetched";

    #[allow(dead_code)]
    pub const BKTRQ_KIBBLE_VERSION: &'static str = "0.1.0";

    /// Lay a kibble down over an archive this lure SERVES ITSELF, named as the
    /// caller names it, and commit it.
    ///
    /// THE ARCHIVE IS LOCAL, AND THAT IS WHAT MAKES THE FETCH ARM HURDLE-ABLE.
    /// A kibble declares the base its archive stands under and the door joins
    /// the program and the version onto it; a `file://` base is a base like any
    /// other to curl, so the whole converge — fetch, seal, unpack, build, land —
    /// runs end to end with no registry reached and no network touched. A hurdle
    /// pointed at a real registry would be measuring crates.io's uptime.
    ///
    /// THE ARCHIVE IS COMPOSED RATHER THAN COMMITTED, and it stands OUTSIDE the
    /// lure's repository beside its other seats: everything inside the lure is
    /// tracked ground the door law reads, and a tarball written into it would
    /// dirty the very repository the hurdle then drives a door over.
    ///
    /// `seal` IS THE CALLER'S, which is the whole point of this face. A hurdle
    /// proving the converge declares the archive's true digest, and one proving
    /// the refusal declares a wrong one — the archive being byte-identical in
    /// both cases, so what the two drives differ in is the declaration alone.
    /// The true digest is answered by `bktrq_kibble_seal` below.
    ///
    /// REACHED THROUGH A HAYNET AND NO OTHER WAY (`bktrq_Haynet::bktrq_kibble_seat`),
    /// so a kibble this lure invents converges beneath a root its hurdle owns and
    /// never in the station's store.
    fn zbktrq_kibble_lay(&self, named: &str, seal: &str) {
        let served = self.zbktrq_served();

        self.bktu_write(
            &format!(
                "{}/{}/{}/bkrk.env",
                ZBKTU_MOORINGS,
                ZBKTU_WEANED,
                named, //
            ),
            &format!(
                "BKRK_KIBBLE=\"{}\"\n\
                 BKRK_KIND=\"bknre_source\"\n\
                 BKRK_PROGRAM=\"{}\"\n\
                 BKRK_VERSION=\"{}\"\n\
                 BKRK_SEAL=\"{}\"\n\
                 BKRK_BYNAME=\"{}\"\n\
                 BKRK_REGISTRY=\"file://{}\"\n\
                 BKRK_CHANNEL=\"1.90.0\"\n\
                 BKRK_TARGET=\"{}\"\n\
                 BKRK_FEATURES=\"\"\n",
                named,
                Self::BKTRQ_KIBBLE_PROGRAM,
                Self::BKTRQ_KIBBLE_VERSION,
                seal,
                Self::BKTRQ_KIBBLE_PROGRAM,
                served.display(),
                Self::BKTRQ_KIBBLE_PROGRAM, //
            ),
        );

        self.bktu_commit("lay a kibble down");
    }

    /// Lay THE ESTATE'S OWN nextest kibble down inside this lure, copied rather
    /// than restated.
    ///
    /// COPIED, BECAUSE THE PIN HAS ONE HOME. A lure that spelled the version and
    /// the seal itself would be a second declaration of both, free to drift from
    /// the one the estate builds against the moment either is bumped — and the
    /// hurdle would then be proving that the kennel can reach a kibble the
    /// hurdle invented. What is copied is the file, so a drive over this lure
    /// resolves the same declaration a drive over the estate does, and the
    /// residence it composes is the one heel already wrote.
    ///
    /// THE DRIVE MUST THEREFORE REACH THE STATION'S OWN STORE, which is where
    /// that residence stands — a drive over a station seat, the posed root
    /// stripped. A hurdle reaching some other root instead would find it cold
    /// and would be measuring a converge rather than a launch.
    #[allow(dead_code)]
    fn zbktrq_nextest_seat(&self) {
        let declared = self.zbktrq_nextest_declaration();

        self.bktu_write(
            &format!(
                "{}/{}/{}/bkrk.env",
                ZBKTU_MOORINGS,
                ZBKTU_WEANED,
                ZBKTRQ_NEXTEST_KIBBLE, //
            ),
            &declared,
        );
        self.bktu_commit("lay the estate's own nextest kibble down");
    }

    /// Lay the estate's own nextest kibble down WITH ITS VERSION MOVED, so its
    /// residence is one nothing has ever placed.
    ///
    /// THE UNPLACED STATE IS POSED BY MOVING THE DECLARATION, never by composing
    /// a cold tackroom. A drive told about a tackroom other than the fence's own
    /// meets the fence first — `CARGO_HOME` and `RUSTUP_HOME` still resolve into
    /// the real store, which is a posture violation and refuses before any
    /// kibble is read — so a hurdle that swapped the store would be proving the
    /// fence rather than the residence. Moving the version keeps the store, the
    /// fence and the toolchain exactly as they stand and changes only the path
    /// the pin composes, which IS the thing under test.
    ///
    /// The seal is left as the real one and is never reached: the residence test
    /// stands ahead of the fetch, so a drive over this seat refuses before
    /// anything is downloaded.
    #[allow(dead_code)]
    fn zbktrq_nextest_seat_unplaced(&self, version: &str) {
        let declared = self.zbktrq_nextest_declaration();
        let standing = zbktrq_declared(&declared, "BKRK_VERSION");

        assert_ne!(
            standing, version,
            "the unplaced seat must declare a version the estate does NOT, or the residence it \
             composes is the one heel already wrote", //
        );

        self.bktu_write(
            &format!(
                "{}/{}/{}/bkrk.env",
                ZBKTU_MOORINGS,
                ZBKTU_WEANED,
                ZBKTRQ_NEXTEST_KIBBLE, //
            ),
            &declared.replace(
                &format!(
                    "BKRK_VERSION=\"{}\"",
                    standing, //
                ),
                &format!(
                    "BKRK_VERSION=\"{}\"",
                    version, //
                ),
            ),
        );
        self.bktu_commit("lay a nextest kibble down at a version nothing placed");
    }

    /// The estate's own nextest declaration, read from the tree this suite was
    /// built from.
    fn zbktrq_nextest_declaration(&self) -> String {
        self.zbktrq_declaration(ZBKTRQ_NEXTEST_KIBBLE)
    }

    /// Lay the estate's own uv kibble down, so a lure spawning uv composes the
    /// residence the STATION actually holds.
    ///
    /// COPIED RATHER THAN RESTATED, on the nextest seat's own ground and for the
    /// sharper reason: a hurdle that SPAWNS uv must reach the residence heel
    /// already wrote, which a fabricated version cannot name. Writing the real
    /// version into a hurdle instead would give the pin a second home, left
    /// behind saying something that used to be true at the next bump; copying
    /// the estate's own bytes keeps one home a bump reaches without anyone
    /// remembering this surface exists.
    ///
    /// THE VALIDATION HURDLES STILL FABRICATE, and the difference is what each
    /// proves: they prove what the READER does with a declaration and touch no
    /// station, so a real version would be a second home bought for nothing.
    #[allow(dead_code)]
    fn zbktrq_uv_seat(&self) {
        self.bktu_write(
            &format!(
                "{}/{}/{}/bkrk.env",
                ZBKTU_MOORINGS,
                ZBKTU_WEANED,
                ZBKTRQ_UV_KIBBLE, //
            ),
            &self.zbktrq_declaration(ZBKTRQ_UV_KIBBLE),
        );
    }

    /// Lay the estate's own uv kibble down WITH ITS VERSION MOVED, so its
    /// residence is one nothing has ever placed.
    ///
    /// THE UNPLACED STATE IS POSED BY MOVING THE DECLARATION, on the nextest
    /// seat's precedent and for its exact reason: a drive told about a tackroom
    /// other than the fence's own meets the fence first, so a hurdle that
    /// swapped the store would be proving the fence rather than the residence.
    /// Moving the version keeps the store and the fence exactly as they stand
    /// and changes only the path the pin composes, which IS the thing under
    /// test.
    ///
    /// The seal is left as the real one and is never reached: the residence test
    /// stands ahead of the fetch, so a drive over this seat refuses before
    /// anything is downloaded.
    #[allow(dead_code)]
    fn zbktrq_uv_seat_unplaced(&self, version: &str) {
        let declared = self.zbktrq_declaration(ZBKTRQ_UV_KIBBLE);
        let standing = zbktrq_declared(&declared, "BKRK_VERSION");

        assert_ne!(
            standing, version,
            "the unplaced seat must declare a version the estate does NOT, or the residence it \
             composes is the one heel already placed", //
        );

        self.bktu_write(
            &format!(
                "{}/{}/{}/bkrk.env",
                ZBKTU_MOORINGS,
                ZBKTU_WEANED,
                ZBKTRQ_UV_KIBBLE, //
            ),
            &declared.replace(
                &format!(
                    "BKRK_VERSION=\"{}\"",
                    standing, //
                ),
                &format!(
                    "BKRK_VERSION=\"{}\"",
                    version, //
                ),
            ),
        );
    }

    /// One of the estate's own kibble declarations, read from the tree this
    /// suite was built from.
    ///
    /// ONE READER FOR EVERY KIBBLE A LURE MIRRORS. A second copy per kibble
    /// would be a second place for the "reach the estate's bytes, never restate
    /// them" rule to be forgotten, and the copy that forgot it would be the one
    /// nobody was editing.
    fn zbktrq_declaration(&self, kibble: &str) -> String {
        let standing = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(ZBKTU_BROOD)
            .join(kibble)
            .join("bkrk.env");

        std::fs::read_to_string(&standing).unwrap_or_else(|err| {
            panic!(
                "could not read the estate's own {} kibble at {}: {} — a lure proving a launch \
                 reaches THAT declaration rather than one of its own",
                kibble,
                standing.display(),
                err, //
            )
        })
    }

    /// The true sha256 of the archive this lure serves, taken the way the door
    /// takes it.
    ///
    /// ASKED OF OPENSSL RATHER THAN REMEMBERED, because a digest written into a
    /// hurdle would have to be re-taken by hand every time the served crate's
    /// bytes changed — and a hurdle proving a CONVERGE would then fail for the
    /// reason the hurdle proving a REFUSAL exists to catch, which is the one
    /// confusion these two must never be able to make.
    #[allow(dead_code)]
    pub fn bktrq_kibble_seal(&self) -> String {
        // THE ARCHIVE IS COMPOSED BEFORE IT IS HASHED, because a hurdle asks for
        // the digest in order to declare it and so reaches this face FIRST. The
        // composition is idempotent, so the seat laid down afterwards hashes the
        // same bytes.
        let _ = self.zbktrq_served();
        let archive = self.zbktrq_archive();

        let opened = std::fs::File::open(&archive).unwrap_or_else(|err| {
            panic!(
                "could not read {}: {}",
                archive.display(),
                err, //
            )
        });

        let out = Command::new("openssl")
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
            .unwrap_or_else(|| panic!("openssl said nothing this hurdle can read a digest out of"))
            .to_string()
    }

    /// Compose the served archive, and answer the directory that stands as the
    /// registry base.
    ///
    /// THE LAYOUT IS THE REGISTRY'S OWN, restated here so the door's composition
    /// finds what it composes: `<base>/<program>/<program>-<version>.crate`. A
    /// lure that laid the file down anywhere else would be proving that the door
    /// can fetch a path the lure happened to agree with rather than the one a
    /// registry publishes.
    ///
    /// THE CRATE IS THE SMALLEST THING THAT BUILDS A BINARY, because what the
    /// hurdle measures is the converge and not the compiler: a fetched crate
    /// with a dependency would price every drive at a resolve.
    fn zbktrq_served(&self) -> PathBuf {
        let base = self.root.parent().unwrap_or(&self.root).join(format!(
            "bktu-reg-{}",
            self.name, //
        ));

        let unpacked = format!(
            "{}-{}",
            Self::BKTRQ_KIBBLE_PROGRAM,
            Self::BKTRQ_KIBBLE_VERSION, //
        );
        let staging = base.join("staging").join(&unpacked);

        // COMPOSED ONCE PER LURE, AND THE ONCE-NESS IS LOAD-BEARING. A hurdle
        // reads the archive's digest and then lays a kibble down declaring it,
        // so this face is reached twice; a second composition would re-tar the
        // same files at new modification times and answer a DIFFERENT digest,
        // and the declaration would then be wrong for the archive standing
        // beside it. The hurdle would fail as a seal refusal — which is exactly
        // the verdict the refusal hurdle exists to produce, and the one
        // confusion these two must never be able to make.
        if base
            .join(Self::BKTRQ_KIBBLE_PROGRAM)
            .join(format!(
                "{}.crate",
                unpacked, //
            ))
            .is_file()
        {
            return base;
        }

        std::fs::create_dir_all(staging.join("src")).unwrap_or_else(|err| {
            panic!(
                "could not make {}: {}",
                staging.display(),
                err, //
            )
        });

        zbktu_put(
            &staging.join("Cargo.toml"),
            &format!(
                "[package]\nname = \"{}\"\nversion = \"{}\"\nedition = \"2021\"\n\n\
                 [[bin]]\nname = \"{}\"\npath = \"src/main.rs\"\n\n[dependencies]\n",
                Self::BKTRQ_KIBBLE_PROGRAM,
                Self::BKTRQ_KIBBLE_VERSION,
                Self::BKTRQ_KIBBLE_PROGRAM, //
            ),
        );
        zbktu_put(
            &staging.join("Cargo.lock"),
            &format!(
                "version = 4\n\n[[package]]\nname = \"{}\"\nversion = \"{}\"\n",
                Self::BKTRQ_KIBBLE_PROGRAM,
                Self::BKTRQ_KIBBLE_VERSION, //
            ),
        );
        zbktu_put(
            &staging.join("src/main.rs"),
            "fn main() {\n    println!(\"the lure's own fetched program\");\n}\n",
        );

        let served = base.join(Self::BKTRQ_KIBBLE_PROGRAM);
        std::fs::create_dir_all(&served).unwrap_or_else(|err| {
            panic!(
                "could not make {}: {}",
                served.display(),
                err, //
            )
        });

        let out = Command::new("tar")
            .arg("-czf")
            .arg(served.join(format!(
                "{}.crate",
                unpacked, //
            )))
            .arg("-C")
            .arg(base.join("staging"))
            .arg(&unpacked)
            .output()
            .unwrap_or_else(|err| {
                panic!(
                    "could not run tar: {}",
                    err, //
                )
            });

        if !out.status.success() {
            panic!(
                "tar refused to compose the served archive: {}",
                String::from_utf8_lossy(&out.stderr).trim(), //
            );
        }

        base
    }

    /// Where the served archive stands, for the digest reading above.
    fn zbktrq_archive(&self) -> PathBuf {
        self.root
            .parent()
            .unwrap_or(&self.root)
            .join(format!(
                "bktu-reg-{}",
                self.name, //
            ))
            .join(Self::BKTRQ_KIBBLE_PROGRAM)
            .join(format!(
                "{}-{}.crate",
                Self::BKTRQ_KIBBLE_PROGRAM,
                Self::BKTRQ_KIBBLE_VERSION, //
            ))
    }

    /// This lure's posed seat: a kibble root the hurdle owns, beneath the
    /// lure's own temp directory.
    #[allow(dead_code)]
    pub fn bktrq_haynet(&self) -> bktrq_Haynet {
        bktrq_Haynet {
            root: self.temp.join(ZBKTRQ_HAYNET),
        }
    }

    /// This lure's station seat, which carries no root.
    #[allow(dead_code)]
    pub fn bktrq_stationed(&self) -> bktrq_Stationed {
        bktrq_Stationed { _unposed: () }
    }
}

// eof
