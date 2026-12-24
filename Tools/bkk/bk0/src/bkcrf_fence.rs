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

//! The fence: the environment a child of the leash is handed, sifted family by
//! family so a name the build would read is either passed by rule or withheld,
//! and a hazard the chain cannot answer for is refused naming it and the rule.

use crate::bkcl_leash::{
    zbkcl_resolved, //
    BKCL_CARGO_HOME_VAR,
    BKCL_RUSTUP_HOME_VAR,
    BKCL_TACKROOM_VAR,
};
use crate::bkcrc_channel::{
    bkcrc_cargo_home,
    bkcrc_rustup_held,
    bkcrc_rustup_home, //
};
use std::path::{
    Path,
    PathBuf, //
};
use std::process::Command;

/// The rule a refusal of the sift names, its words standing here once.
pub const BKCRF_ALLOWLIST_RULE: &str = "allowlisted-name rule";

/// The heads of the three families the sift governs: cargo's, the compiler's and
/// the compiler's documenter's. `CARGO` is also a name cargo sets for every
/// child it launches, so it stands among the passed names as well; the other two
/// cargo sets for a build script alone, and they are withheld.
const ZBKCRF_CARGO_FAMILY: &str = "CARGO";

const ZBKCRF_COMPILER_FAMILY: &str = "RUSTC";

const ZBKCRF_RUSTDOC_FAMILY: &str = "RUSTDOC";

/// The two rustflags variables cargo reads, each also the ending every other
/// member of that family wears — cargo's build, target and encoded spellings.
const ZBKCRF_FLAGS_VAR: &str = "RUSTFLAGS";

const ZBKCRF_DOC_FLAGS_VAR: &str = "RUSTDOCFLAGS";

/// The prefixes the sift governs. A name wearing none passes to cargo untouched:
/// the census behind the sift is of the families that decide what is built, and
/// a name outside them is one it holds no reading of.
///
/// RUSTUP'S FAMILY IS GOVERNED TOO, AND PASSES WHOLE, so it stands among the
/// passed families below and not here. Its proxies set the homes, the pin and
/// the pin's source for their children, the hurdles state its auto-install
/// switch, and what else it reads moves no artifact under this composition: the
/// channel is stated, the home is stated, and the compiler is proven by its own
/// answer before anything is spawned.
const ZBKCRF_SIFTED_FAMILIES: &[&str] = &[
    ZBKCRF_CARGO_FAMILY,
    ZBKCRF_COMPILER_FAMILY,
    ZBKCRF_RUSTDOC_FAMILY,
    ZBKCRF_FLAGS_VAR, //
];

/// THE PASSED NAMES, each a home, the target directory, or a name the census
/// read the kennel's own chain setting for its children: cargo for every child,
/// for the compiler and for a build script.
///
/// A NAME CARGO SETS FOR A BUILD SCRIPT ALONE AND WHICH MOVES THE ARTIFACT IS NOT
/// AMONG THEM. Cargo sets the encoded rustflags variable and the compiler's and
/// documenter's names for every build script, and a station setting any of them
/// changes what is built; no build script in the chain reaches this composition,
/// so none of the three is ever the chain's own here. The encoded variable is
/// refused with the rustflags family it ends in, and the other two are withheld.
const ZBKCRF_PASSED_NAMES: &[&str] = &[
    BKCL_CARGO_HOME_VAR,
    BKCL_RUSTUP_HOME_VAR,
    crate::bkch_heel::BKCH_TARGET_DIR_VAR,
    ZBKCRF_CARGO_FAMILY,
    "CARGO_CRATE_NAME",
    "CARGO_BIN_NAME",
    "CARGO_PRIMARY_PACKAGE",
    "CARGO_TARGET_TMPDIR",
    "CARGO_MAKEFLAGS", //
];

/// The passed families: rustup's whole, and the families of names cargo sets
/// for its children by the prefix each wears.
const ZBKCRF_PASSED_FAMILIES: &[&str] = &[
    "RUSTUP_",
    "CARGO_PKG_",
    "CARGO_MANIFEST_",
    "CARGO_CFG_",
    "CARGO_FEATURE_",
    "CARGO_BIN_EXE_", //
];

/// The profile overrides: every key of every profile, spelled as cargo reads it.
const ZBKCRF_PROFILE_FAMILY: &str = "CARGO_PROFILE_";

/// The compiler's bootstrap variable, which unlocks unstable features on a
/// stable compiler and which registry build scripts watch.
const ZBKCRF_BOOTSTRAP_VAR: &str = "RUSTC_BOOTSTRAP";

/// Which hazard family a name belongs to, as a refusal names it, or `None`.
fn zbkcrf_hazard(name: &str) -> Option<&'static str> {
    if name.starts_with(ZBKCRF_PROFILE_FAMILY) {
        Some("a cargo profile override")
    } else if [ZBKCRF_FLAGS_VAR, ZBKCRF_DOC_FLAGS_VAR]
        .iter()
        .any(|ending| name.ends_with(ending))
    {
        Some("a rustflags variable")
    } else if name == ZBKCRF_BOOTSTRAP_VAR {
        Some("the compiler's bootstrap variable")
    } else {
        None
    }
}

/// Sift an inherited environment for cargo, answering the names cargo is not to
/// inherit, or the refusal naming every name of a hazard family it carries.
///
/// THE PURE HALF, AND IT IS PURE SO IT CAN BE HURDLED, on
/// `bkcrc_channel_answers`' own ground: the environment is taken as a value, so
/// a hurdle poses one without writing the process environment its neighbours
/// read. The composition reads this process's environment once and hands it
/// here.
///
/// EVERY GOVERNED NAME FALLS IN ONE CLASS, and the classes are tried in order.
/// A passed name passes; a name of a hazard family is refused; every other name
/// of a governed family is withheld. Passing is tried first because a name the
/// chain sets for the children this composition runs in is never refused,
/// whatever family its spelling falls in.
///
/// THE REFUSAL NAMES THEM ALL, sorted, so one unset answers every one of them.
pub fn bkcrf_sifted(
    inherited: &[(std::ffi::OsString, std::ffi::OsString)],
) -> Result<Vec<std::ffi::OsString>, String> {
    let mut refused: Vec<String> = Vec::new();
    let mut withheld = Vec::new();

    for (name, _) in inherited {
        let spelled = name.to_string_lossy();

        if !ZBKCRF_SIFTED_FAMILIES
            .iter()
            .any(|family| spelled.starts_with(family))
        {
            continue;
        }

        if ZBKCRF_PASSED_NAMES.contains(&spelled.as_ref())
            || ZBKCRF_PASSED_FAMILIES
                .iter()
                .any(|family| spelled.starts_with(family))
        {
            continue;
        }

        match zbkcrf_hazard(&spelled) {
            Some(family) => refused.push(format!(
                "{} ({})",
                spelled,
                family, //
            )),
            None => withheld.push(name.clone()),
        }
    }

    if refused.is_empty() {
        return Ok(withheld);
    }

    refused.sort();
    Err(format!(
        "cargo would inherit {}, and no profile override, rustflags variable or compiler \
         bootstrap variable reaches cargo by inheritance, since each changes what is built while \
         every stamp stands unchanged: unset each (the {})",
        refused.join(", "),
        BKCRF_ALLOWLIST_RULE, //
    ))
}

/// Withhold from one cargo the names the sift answered.
///
/// ON THE COMMAND AND NEVER ON THIS PROCESS, on `zbkcrc_homed`'s own ground.
pub(crate) fn zbkcrf_withheld(command: &mut Command, withheld: &[std::ffi::OsString]) {
    for name in withheld {
        command.env_remove(name);
    }
}

/// Prove the tackroom the dispatch names is a store the homes stand confined
/// to, and answer the store.
///
/// The tackroom must be declared in the dispatch's file, and both homes beneath
/// it must resolve inside it. The check is on the RESOLVED paths, so a home that
/// is itself a symlink out of the store is caught: the lexical spelling would
/// read as confined while the bytes landed in the station user's own rustup.
pub fn bkcrf_fenced(dispatch: &crate::bkcrd_dispatch::bkcrd_Dispatch) -> Result<PathBuf, String> {
    let tackroom = dispatch.bkcrd_said(BKCL_TACKROOM_VAR).ok_or_else(|| {
        format!(
            "{} carries no {}. The kennel homes the pinned toolchain and the cargo registry in \
             the station's tackroom and will not fall back to a per-clone copy; the station \
             declares it as BURS_TACKROOM, and the fence that guards it is \
             Tools/bkk/bk0/bkcb_tackroom.sh, reached through the whistle",
            dispatch.bkcrd_whence(),
            BKCL_TACKROOM_VAR, //
        )
    })?;

    let root = zbkcl_resolved(Path::new(tackroom)).ok_or_else(|| {
        format!(
            "{} names {}, which does not resolve — the station declares a store that is not \
             there, and neither the fence nor the kennel creates one",
            BKCL_TACKROOM_VAR,
            tackroom, //
        )
    })?;

    for (var, declared) in [
        (BKCL_CARGO_HOME_VAR, bkcrc_cargo_home(Path::new(tackroom))),
        (BKCL_RUSTUP_HOME_VAR, bkcrc_rustup_home(Path::new(tackroom))),
    ] {
        let home = zbkcl_resolved(&declared).ok_or_else(|| {
            format!(
                "{} would name {}, which does not resolve",
                var,
                declared.display(), //
            )
        })?;

        if !home.starts_with(&root) {
            return Err(format!(
                "tackroom posture violated: {} resolved to {}, which stands outside the declared \
                 tackroom {}",
                var,
                home.display(),
                root.display(), //
            ));
        }
    }

    // THE TRUST ROOT IS PROVEN HERE, beside the redirect it verifies. Every
    // composition already stands on this fence, so checking rustup's floor here
    // is what makes every door meet it once, cached at `bkcrc_rustup_held`
    // rather than re-asked per invocation.
    bkcrc_rustup_held(&root)?;

    Ok(root)
}

// eof
