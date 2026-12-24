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

//! One dispatch's values, and the declarations read under it: the weaned set a
//! repository runs and the broods it was copied from.
//!
//! DISCOVERY READS THE WEANED SET AND NOTHING ELSE. A kit ships its
//! declarations in its brood; a repository runs what it copied into its
//! moorings' weaned set; a file standing anywhere else in the tree is no
//! declaration to any door.
//!
//! A WEANED COPY IS HELD TO ITS BROOD. Every instance carrying the name of a
//! kit's declaration is proven byte-equal to it before any door reads it, and a
//! copy that differs refuses, naming the copy that repairs it.

use crate::bkcre_resolve::{
    zbkcre_named, //
    BKCRE_FAMILY,
};
use crate::bkcrm_measure::BKCRM_SET;
use brp::brprc_catena::{
    brprc_Regime,
    brprc_read, //
};
use std::path::{
    Path,
    PathBuf, //
};

/// Every family file an instance directory may hold, one of them and one only.
pub const BKCRD_FAMILIES: &[&str] = &[
    BKCRE_FAMILY,
    crate::bkcx_python::BKCX_FAMILY,
    crate::bkcq_kibble::BKCQ_FAMILY, //
];

/// The directory under a repository's moorings holding the declarations that
/// repository runs — the weaned set, and the only place discovery reads.
pub const BKCRD_WEANED: &str = "bkd_weaned";

/// The directory under a kit holding the declarations that kit ships — its
/// brood, which a repository copies from and never runs.
pub const BKCRD_BROOD: &str = "bkd_brood";

/// The tools directory every kit stands under, which the brood wildcard is
/// resolved beneath. A literal and never the substrate's variable, which a lure
/// states absolute into its host tree.
pub const BKCRD_TOOLS: &str = "Tools";

/// The dispatch's config directory — the moorings — which the weaned set stands
/// under, read from the dispatch's file.
pub const BKCRD_CONFIG_DIR_VAR: &str = "BURD_CONFIG_DIR";

/// Every instance of ONE NAMED FAMILY the weaned set holds, repo-relative where
/// the set stands inside the repository, and sorted.
///
/// ONE READING FOR EVERY FAMILY. The kibble family (`bkcq_kibble`) and the
/// python family (`bkcx_python`) are read from the same set by the same rules,
/// and a reading of their own would be a second thing to keep in step. What
/// parts a family from another here is the file its instance carries and
/// nothing else, which is exactly what this parameter is.
///
/// AN INSTANCE HOLDING OTHER THAN ONE FAMILY FILE REFUSES the whole reading,
/// whichever family was asked for: a name stands once across the set whatever
/// its family, and an instance carrying two family files is one name claimed
/// by two families.
///
/// A WEANED SET THAT DOES NOT STAND HOLDS NOTHING, which is not a fallback to
/// anything: a repository that weaned nothing gives a derby nothing to run, and
/// the derby refuses that as it always has.
pub fn bkcrd_weaned_family(
    repository: &Path,
    weaned: &Path,
    family: &str,
) -> Result<Vec<PathBuf>, String> {
    let mut found: Vec<PathBuf> = Vec::new();

    for (instance, held) in zbkcrd_instances(weaned)? {
        if held == family {
            found.push(zbkcrd_within(repository, &instance));
        }
    }

    found.sort();
    Ok(found)
}

/// The weaned set under a config directory — the moorings every dispatched
/// process holds.
pub fn bkcrd_weaned(config: &Path) -> PathBuf {
    config.join(BKCRD_WEANED)
}

/// The pointer a dispatch hands across its exec: the one name the kennel reads
/// from its environment for the dispatch's values, naming the file that holds
/// them all.
pub const BKCRD_DISPATCH_FILE_VAR: &str = "BURD_BURD_FILE";

/// One dispatch's values, as the dispatch wrote them into its file.
///
/// READ ONCE, AT A PROCESS'S EDGE, AND CARRIED AS A VALUE. The door face reads
/// the file the pointer names and every reading below it takes this, so a hurdle
/// composing a lure hands its own dispatch in rather than inheriting the run
/// executing it, and no reading beneath a door face asks the environment again.
///
/// WHAT A FIELD MEANS IS ITS READER'S, never this type's. Each consumer names the
/// field it reads and refuses its own absence in its own words; what this type
/// answers is what the file said, a blank value standing as no value, since the
/// dispatch writes a field it composed nothing for as an empty assignment.
///
/// THE MOORINGS ARE PROVEN AT THE READ. A dispatch names its config directory
/// always, so a file lacking one was composed by no dispatch and refuses here;
/// the weaned set beneath it is then carried as a fact rather than re-asked by
/// every reading that walks it.
#[derive(Debug, Clone)]
pub struct bkcrd_Dispatch {
    regime: brprc_Regime,
    whence: String,
    weaned: PathBuf,
}

impl bkcrd_Dispatch {
    /// The dispatch stated by regime text already in hand, `whence` naming where
    /// it came from for the refusals — the road a hurdle composing one takes.
    pub fn bkcrd_admit(source: &str, whence: &str) -> Result<bkcrd_Dispatch, String> {
        zbkcrd_dispatch(brp::brprc_catena::brprc_admit(source, whence)?, whence)
    }

    /// The dispatch stated by the file at `path`, read through the estate's one
    /// regime reader.
    pub fn bkcrd_read(path: &Path) -> Result<bkcrd_Dispatch, String> {
        zbkcrd_dispatch(brprc_read(path)?, &path.display().to_string())
    }

    /// One field's value, or `None` where the file does not assign it or
    /// assigns it blank.
    pub fn bkcrd_said(&self, field: &str) -> Option<&str> {
        self.regime
            .brprc_scalar(field)
            .map(str::trim)
            .filter(|value| !value.is_empty())
    }

    /// Where these values were read from, for a refusal naming a field the file
    /// lacks.
    pub fn bkcrd_whence(&self) -> &str {
        &self.whence
    }

    /// The weaned set this dispatch names, beneath its config directory.
    pub fn bkcrd_weaned(&self) -> &Path {
        &self.weaned
    }

    /// The tabtarget directory this dispatch names, for a refusal naming a door.
    pub fn bkcrd_tabtargets(&self) -> Option<&Path> {
        self.bkcrd_said(crate::bkco_output::BKCO_TABTARGET_DIR_VAR)
            .map(Path::new)
    }

    /// This dispatch reading a kit's brood as its weaned set, every other value
    /// its own.
    ///
    /// FOR WHAT THE KIT'S OWN SUITES REACH AND NO WEANED COPY CARRIES. Every
    /// reading over a declaration takes its set from here — the residence a
    /// kibble composes, the seat an environment stands at, the uv an
    /// environment's own readings spawn — so a reading handed this reads the
    /// brood's declaration exactly as a weaned copy of it would be read. Nothing
    /// is ever run from it: the brood holds what the suites reach, never a
    /// course.
    pub fn bkcrd_from_brood(&self, brood: &Path) -> bkcrd_Dispatch {
        bkcrd_Dispatch {
            regime: self.regime.clone(),
            whence: self.whence.clone(),
            weaned: brood.to_path_buf(),
        }
    }
}

/// The brood directory carrying a declaration of this name — the kit's own
/// `bkd_brood`, the instance's parent — or `None` where no kit's brood carries
/// it.
///
/// TWO BROODS REFUSE, on the drift law's own ground: a name two kits both
/// declare names no one declaration to read.
pub fn bkcrd_brood_of(repository: &Path, name: &str) -> Result<Option<PathBuf>, String> {
    let broods = zbkcrd_broods(repository, name)?;

    if broods.len() > 1 {
        return Err(format!(
            "the name '{}' is declared by {} kits' broods, so which declaration to read cannot be \
             told: {}",
            name,
            broods.len(),
            broods
                .iter()
                .map(|brood| zbkcrd_within(repository, brood).display().to_string())
                .collect::<Vec<String>>()
                .join(", "), //
        ));
    }

    Ok(broods
        .first()
        .and_then(|instance| instance.parent())
        .map(Path::to_path_buf))
}

/// A dispatch from a regime already read, its moorings proven.
///
/// ABSENT MOORINGS ARE A REFUSAL, never a fallback: there is no other weaned set
/// to read.
fn zbkcrd_dispatch(regime: brprc_Regime, whence: &str) -> Result<bkcrd_Dispatch, String> {
    let config = regime
        .brprc_scalar(BKCRD_CONFIG_DIR_VAR)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            format!(
                "{} carries no {}, so no weaned set can be read — the kennel reads the \
                 declarations a repository runs from its moorings, which the dispatch names",
                whence,
                BKCRD_CONFIG_DIR_VAR, //
            )
        })?;

    let weaned = bkcrd_weaned(Path::new(config));

    Ok(bkcrd_Dispatch {
        regime,
        whence: whence.to_string(),
        weaned,
    })
}

/// The dispatch this process was launched under, read from the file its pointer
/// names.
///
/// THE ONE ENVIRONMENT READ, TAKEN AT A PROCESS'S EDGE AND NEVER BENEATH IT.
/// Every reading of a dispatch value takes the answer as a value — the same
/// split the kibble root keeps (`bkcq_feedroom_at`). A caller below a door face
/// that reached for this would be the second road.
///
/// AN ABSENT POINTER, OR ONE NAMING NO READABLE FILE, IS A REFUSAL and never a
/// fallback: the dispatch hands the pointer to every coordinator, so a process
/// lacking it was not launched through a tabtarget, and there is no other place
/// the dispatch's values stand.
pub fn bkcrd_dispatched() -> Result<bkcrd_Dispatch, String> {
    let pointer = std::env::var_os(BKCRD_DISPATCH_FILE_VAR)
        .filter(|pointer| !pointer.is_empty())
        .ok_or_else(|| {
            format!(
                "{} is not set, so no dispatch's values can be read — the kennel reads its roots, \
                 its log names, its tackroom and its moorings from the file a dispatch names; run \
                 it through a tabtarget",
                BKCRD_DISPATCH_FILE_VAR, //
            )
        })?;

    bkcrd_Dispatch::bkcrd_read(Path::new(&pointer)).map_err(|err| {
        format!(
            "{} names a dispatch file the kennel cannot read: {}",
            BKCRD_DISPATCH_FILE_VAR,
            err, //
        )
    })
}

/// Prove the whole weaned set conforms, before any door reads a declaration.
///
/// FAIL-FAST AND WHOLE-SET. Every instance is proven to hold one family file
/// and to equal its brood, and the first that does not refuses; a drift is
/// never batched into a report, because a difference between a copy and its
/// kit's declaration is a change to be taken consciously rather than one of
/// several findings to be read past. Answers how many instances stand.
pub fn bkcrd_weaned_audit(repository: &Path, weaned: &Path) -> Result<usize, String> {
    let instances = zbkcrd_instances(weaned)?;

    for (instance, family) in &instances {
        bkcrd_drift(repository, instance, family)?;
    }

    Ok(instances.len())
}

/// Prove one weaned instance equals the brood that carries its name, if any.
///
/// THE BROOD IS FOUND BY ONE WILDCARD, `Tools/*/bkd_brood/<name>/`, resolved
/// under the repository the door entered and never from a variable: the lure
/// states the tools directory absolute into the host tree, so a reading taken
/// from it would compare a composed repository's copy against the host's own
/// kits.
///
/// NO BROOD MEANS THE INSTANCE IS THIS REPOSITORY'S OWN, and nothing is
/// compared. TWO BROODS REFUSE, because a name two kits both declare names no
/// declaration a copy could be proven against. ONE BROOD AND DIFFERENT REFUSES,
/// naming both files and the copy that repairs it — and "different" includes a
/// brood holding the name under another family, which is the same fact.
pub fn bkcrd_drift(repository: &Path, instance: &Path, family: &str) -> Result<(), String> {
    let name = zbkcre_named(instance);
    let broods = zbkcrd_broods(repository, &name)?;

    if broods.len() > 1 {
        let mut said = format!(
            "the name '{}' is declared by {} kits' broods, so a weaned copy of it can be proven \
             against none — one name stands once across every kit:",
            name,
            broods.len(), //
        );
        for brood in &broods {
            said.push_str("\n  ");
            said.push_str(&zbkcrd_within(repository, brood).display().to_string());
        }
        return Err(said);
    }

    let Some(brood) = broods.first() else {
        return Ok(());
    };

    zbkcrd_copied(
        repository,
        &instance.join(family),
        &brood.join(family),
        true,
    )?;

    // THE ELECTED SET IS HELD TO ITS BROOD AS THE FAMILY FILE IS, and absent on
    // both sides is the one agreement a set adds: a collar taking none holds none
    // in either place. A set on one side alone is a drift like any other, the
    // copy that repairs it being the brood's.
    let copy = instance.join(BKCRM_SET);
    let declared = brood.join(BKCRM_SET);
    if copy.is_file() || declared.is_file() {
        zbkcrd_copied(repository, &copy, &declared, false)?;
    }

    Ok(())
}

/// Prove one weaned file byte-equal to the brood file it was copied from, and
/// refuse naming both files and the copy that repairs it where it is not.
///
/// `owed` says whether the weaned file must stand: a family file always must, so
/// a copy that will not read is a fault to name; a set file may stand on the
/// brood side alone, which is a drift and not a read failure.
fn zbkcrd_copied(
    repository: &Path,
    copy: &Path,
    declared: &Path,
    owed: bool,
) -> Result<(), String> {
    let equal = match (std::fs::read(copy), std::fs::read(declared)) {
        (Ok(held), Ok(kit)) => held == kit,
        (Err(err), _) if owed => {
            return Err(format!(
                "could not read {}: {}",
                copy.display(),
                err, //
            ));
        }
        _ => false,
    };

    if equal {
        return Ok(());
    }

    let copy_shown = zbkcrd_within(repository, copy);
    let declared_shown = zbkcrd_within(repository, declared);

    Err(format!(
        "the weaned copy {} differs from its brood {} — activation is copying, never authoring, so \
         a copy may not drift from the kit that declares it. Take the kit's declaration: cp {} {} \
         — or, where the kit's declaration is what is wrong, repair it in the kit",
        copy_shown.display(),
        declared_shown.display(),
        declared_shown.display(),
        copy_shown.display(), //
    ))
}

/// Every instance the weaned set holds, with the one family file each carries.
fn zbkcrd_instances(weaned: &Path) -> Result<Vec<(PathBuf, &'static str)>, String> {
    let listing = match std::fs::read_dir(weaned) {
        Ok(listing) => listing,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => {
            return Err(format!(
                "could not read {}: {}",
                weaned.display(),
                err, //
            ));
        }
    };

    let mut instances: Vec<(PathBuf, &'static str)> = Vec::new();

    for entry in listing {
        let entry = entry.map_err(|err| {
            format!(
                "could not read {}: {}",
                weaned.display(),
                err, //
            )
        })?;
        let instance = entry.path();

        if !instance.is_dir() {
            return Err(format!(
                "{} stands in the weaned set and is no instance directory — the set holds one \
                 directory per declaration and nothing else",
                instance.display(), //
            ));
        }

        let held: Vec<&'static str> = BKCRD_FAMILIES
            .iter()
            .copied()
            .filter(|family| instance.join(family).is_file())
            .collect();

        if held.len() != 1 {
            return Err(format!(
                "the weaned instance {} holds {} family file(s) where it must hold one — one of {}",
                instance.display(),
                held.len(),
                BKCRD_FAMILIES.join(", "), //
            ));
        }

        instances.push((instance, held[0]));
    }

    instances.sort();
    Ok(instances)
}

/// Every brood instance carrying one name, found under the repository's own
/// tools directory.
pub(crate) fn zbkcrd_broods(repository: &Path, name: &str) -> Result<Vec<PathBuf>, String> {
    let tools = repository.join(BKCRD_TOOLS);

    let listing = match std::fs::read_dir(&tools) {
        Ok(listing) => listing,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => {
            return Err(format!(
                "could not read {}: {}",
                tools.display(),
                err, //
            ));
        }
    };

    let mut broods: Vec<PathBuf> = Vec::new();

    for entry in listing {
        let entry = entry.map_err(|err| {
            format!(
                "could not read {}: {}",
                tools.display(),
                err, //
            )
        })?;
        let candidate = entry.path().join(BKCRD_BROOD).join(name);
        if candidate.is_dir() {
            broods.push(candidate);
        }
    }

    broods.sort();
    Ok(broods)
}

/// A path shown relative to the repository where it stands inside it, and as it
/// is where it does not.
pub(crate) fn zbkcrd_within(repository: &Path, path: &Path) -> PathBuf {
    path.strip_prefix(repository)
        .map(Path::to_path_buf)
        .unwrap_or_else(|_| path.to_path_buf())
}

// eof
