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

//! Forming a parcel at a forge that holds no kit of any other roster, through
//! the built binary itself.
//!
//! Each hurdle lays a scratch forge in git — a feigned kit and the parcel
//! kit's two bootstraps, committed — and spawns `bpx` as cargo built it. The
//! whole road forms the parcel into a temporary directory and lays it into a
//! scratch repository through the install binary the parcel staged, so the
//! binary that formed the parcel and the one that installs it are proved one.

use std::fs;
use std::path::{
    Path,
    PathBuf, //
};
use std::process::{
    Command,
    Output, //
};

/// The forming verb, spelled here alone.
const BPET_VERB: &str = "truss";

/// The feigned kit the forge holds, the prefix its Claude assets would wear,
/// and a second kit the forge never holds.
const BPET_KIT: &str = "quobk";
const BPET_KIT_PREFIX: &str = "quob";
const BPET_ABSENT_KIT: &str = "plimk";

/// The feigned kit's files, by their path beneath the kit, and their bodies.
const BPET_KIT_FILES: &[(&str, &str)] = &[
    ("qb_alpha.sh", "#!/bin/bash\necho alpha\n"),
    ("qb0/qb_beta.md", "beta, a document of the kit\n"),
];

/// The two bootstraps the forge's parcel kit holds, feigned.
const BPET_INSTALL_BOOTSTRAP: &str = "bpk/bpi0/bpi_install.sh";
const BPET_UNINSTALL_BOOTSTRAP: &str = "bpk/bpu0/bpu_uninstall.sh";

/// A scratch directory of one hurdle's own, emptied first.
fn bpet_scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Write `body` at `path`, its parents made.
fn bpet_write(path: &Path, body: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

/// Run git in `dir`, refusing a failure.
fn bpet_git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git invocation failed");
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr), //
    );
}

/// Commit whatever stands at `dir` as a fresh repository's first commit.
fn bpet_commit_all(dir: &Path) {
    bpet_git(dir, &["init", "-q"]);
    bpet_git(dir, &["config", "user.email", "test@example.com"]);
    bpet_git(dir, &["config", "user.name", "Test"]);
    bpet_git(dir, &["add", "-A"]);
    bpet_git(dir, &["commit", "-q", "-m", "initial"]);
}

/// A scratch forge under `root`: its own declaration, naming no kit it
/// receives, the feigned kit and both bootstraps, all committed. Answers the
/// forge's declaration.
fn bpet_forge(root: &Path) -> PathBuf {
    let forge = root.join("forge");
    let tools = forge.join("Tools");
    for (rel, body) in BPET_KIT_FILES {
        bpet_write(&tools.join(BPET_KIT).join(rel), body);
    }
    bpet_write(
        &tools.join(BPET_INSTALL_BOOTSTRAP),
        "#!/bin/bash\n# feigned install bootstrap\n",
    );
    bpet_write(
        &tools.join(BPET_UNINSTALL_BOOTSTRAP),
        "#!/bin/bash\n# feigned uninstall bootstrap\n",
    );
    let declaration = forge.join("fmm/burc.env");
    bpet_write(
        &declaration,
        "BURC_TOOLS_DIR=Tools\nBURC_PROJECT_ROOT=..\nBURC_ENDONYM=buon_quorforge\nBURC_MANAGED_KITS=\n",
    );
    bpet_commit_all(&forge);
    declaration
}

/// A target's declaration under `root`, standing outside the forge, rooting
/// the target at `target` beside it and declaring `kits`.
fn bpet_target_declaration(root: &Path, kits: &str) -> PathBuf {
    let declaration = root.join("burc.env");
    bpet_write(
        &declaration,
        &format!(
            "BURC_PROJECT_ROOT=target\nBURC_TOOLS_DIR=Tools\nBURC_ENDONYM=buon_quortarget\nBURC_MANAGED_KITS={}\n",
            kits, //
        ),
    );
    declaration
}

/// Spawn the forming verb over the forge and the target, into `into`, the
/// roster naming both feigned kits so a refusal is never the roster's.
fn bpet_form(forge: &Path, target: &Path, into: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bpx"))
        .arg(BPET_VERB)
        .arg("--forge")
        .arg(forge)
        .arg("--burc")
        .arg(target)
        .arg("--into")
        .arg(into)
        .arg("--kit")
        .arg(format!(
            "{}={}",
            BPET_KIT,
            BPET_KIT_PREFIX, //
        ))
        .arg("--kit")
        .arg(format!(
            "{}={}",
            BPET_ABSENT_KIT,
            "plim", //
        ))
        .arg("--slash")
        .arg("c-")
        .arg("--hooks")
        .arg("h-")
        .output()
        .expect("the built binary spawns")
}

/// A refused forming: the binary exits on its refusal, naming `named` on
/// stderr, and leaves no identity file in `into`.
fn bpet_refused(output: &Output, into: &Path, named: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(1),
        "the forming refuses: {}",
        stderr, //
    );
    assert!(
        stderr.contains(named),
        "the refusal names '{}': {}",
        named,
        stderr, //
    );
    assert!(
        !into.join(bpe::bpee_emplace::BPEE_TAMGA_FILE).exists(),
        "a refused forming leaves no identity file", //
    );
}

/// Hurdle: a forge holding a kit no other roster names forms a parcel through
/// the built binary, and the install binary that parcel staged lays it into a
/// scratch repository, every installed kit file equal to the forge's
/// committed bytes and the installed identity file naming the unpublished
/// number.
#[test]
fn bpet_forming_forms_a_parcel_its_own_binary_installs() {
    let root = bpet_scratch("bpet_forming_whole_road");
    let forge = bpet_forge(&root);
    let target_declaration = bpet_target_declaration(&root, BPET_KIT);
    let target = root.join("target");
    bpet_write(&target.join("Tools/README.md"), "a target's own tree\n");
    bpet_commit_all(&target);
    let into = root.join("parcel");

    let formed = bpet_form(&forge, &target_declaration, &into);
    assert!(
        formed.status.success(),
        "the forming succeeds: {}",
        String::from_utf8_lossy(&formed.stderr), //
    );
    let summary: serde_json::Value =
        serde_json::from_slice(&formed.stdout).expect("the forming prints its summary as JSON");
    assert_eq!(summary["number"], bpe::BPEE_UNPUBLISHED_NUMBER);
    assert_eq!(summary["target"], "buon_quortarget");
    assert_eq!(summary["forge"], "buon_quorforge");
    let platform = summary["platform"]
        .as_str()
        .expect("a platform")
        .to_string();

    for (bootstrap, staged) in [
        (BPET_INSTALL_BOOTSTRAP, "bpi_install.sh"),
        (BPET_UNINSTALL_BOOTSTRAP, "bpu_uninstall.sh"),
    ] {
        assert_eq!(
            fs::read(into.join(staged)).unwrap(),
            fs::read(root.join("forge/Tools").join(bootstrap)).unwrap(),
            "the bootstrap {} rides the parcel's root",
            staged, //
        );
    }
    let engine = into.join(format!(
        "bpx-{}",
        platform, //
    ));
    assert_eq!(
        fs::read(&engine).unwrap(),
        fs::read(env!("CARGO_BIN_EXE_bpx")).unwrap(),
        "the parcel stages the binary that formed it", //
    );

    let laid = Command::new(&engine)
        .arg("emplace")
        .arg("--parcel")
        .arg(&into)
        .arg("--burc")
        .arg(&target_declaration)
        .output()
        .expect("the staged binary spawns");
    let laid_stderr = String::from_utf8_lossy(&laid.stderr);
    assert!(
        laid.status.success(),
        "the staged binary lays the parcel: {}",
        laid_stderr, //
    );
    assert!(
        laid_stderr.contains("unpublished"),
        "the install prints the parcel as unpublished: {}",
        laid_stderr, //
    );

    for (rel, _) in BPET_KIT_FILES {
        let committed = Command::new("git")
            .arg("-C")
            .arg(root.join("forge"))
            .arg("show")
            .arg(format!(
                "HEAD:Tools/{}/{}",
                BPET_KIT,
                rel, //
            ))
            .output()
            .expect("git show runs");
        assert!(committed.status.success());
        assert_eq!(
            fs::read(target.join("Tools").join(BPET_KIT).join(rel)).unwrap(),
            committed.stdout,
            "the installed {} equals the forge's committed bytes",
            rel, //
        );
    }
    let installed = fs::read_to_string(target.join(bpe::bpee_emplace::BPEE_TAMGA_RELPATH)).unwrap();
    assert!(
        installed.contains(&format!(
            "\"{}\"",
            bpe::BPEE_UNPUBLISHED_NUMBER, //
        )),
        "the installed identity file names the unpublished number: {}",
        installed, //
    );

    let _ = fs::remove_dir_all(&root);
}

/// Hurdle: a kit the target declares and the forge holds no tracked folder for
/// refuses, naming it, though the caller's roster names it.
#[test]
fn bpet_forming_refuses_a_declared_kit_the_forge_lacks() {
    let root = bpet_scratch("bpet_forming_lacking_kit");
    let forge = bpet_forge(&root);
    let target_declaration = bpet_target_declaration(
        &root,
        &format!(
            "{},{}",
            BPET_KIT,
            BPET_ABSENT_KIT, //
        ),
    );
    let into = root.join("parcel");

    bpet_refused(
        &bpet_form(&forge, &target_declaration, &into),
        &into,
        &format!(
            "'{}'",
            BPET_ABSENT_KIT, //
        ),
    );

    let _ = fs::remove_dir_all(&root);
}

/// Hurdle: a forge whose tracked file differs from the commit it stands at
/// refuses, naming the file.
#[test]
fn bpet_forming_refuses_a_tracked_change() {
    let root = bpet_scratch("bpet_forming_tracked_change");
    let forge = bpet_forge(&root);
    let target_declaration = bpet_target_declaration(&root, BPET_KIT);
    let into = root.join("parcel");
    let (rel, _) = BPET_KIT_FILES[0];
    bpet_write(
        &root.join("forge/Tools").join(BPET_KIT).join(rel),
        "#!/bin/bash\necho changed\n",
    );

    bpet_refused(
        &bpet_form(&forge, &target_declaration, &into),
        &into,
        &format!(
            "Tools/{}/{}",
            BPET_KIT,
            rel, //
        ),
    );

    let _ = fs::remove_dir_all(&root);
}

/// Hurdle: a forge holding an untracked file refuses, naming the file.
#[test]
fn bpet_forming_refuses_an_untracked_file() {
    let root = bpet_scratch("bpet_forming_untracked_file");
    let forge = bpet_forge(&root);
    let target_declaration = bpet_target_declaration(&root, BPET_KIT);
    let into = root.join("parcel");
    bpet_write(
        &root.join("forge/Tools").join(BPET_KIT).join("qb_stray.md"),
        "a stray, never added\n",
    );

    bpet_refused(
        &bpet_form(&forge, &target_declaration, &into),
        &into,
        &format!(
            "Tools/{}/qb_stray.md",
            BPET_KIT, //
        ),
    );

    let _ = fs::remove_dir_all(&root);
}
