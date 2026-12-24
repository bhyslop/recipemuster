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

//! Bash Kennel — the library face.
//!
//! The kennel is a library and a binary, and every door-level chokepoint is this
//! library driven from that binary. The split is load-bearing rather than
//! structural tidiness: the two hold DIFFERENT POSTURES, and only a split can
//! express that. The door refuses an uncommitted repository so every record maps
//! to a position; the library refuses nothing, because a consumer holds its own
//! posture — one such consumer reads cargo metadata in-process on exactly the
//! dirty tree its own census is driven against, before every commit.
//!
//! The regime reader stands in the floor crate, `brp`, delivered as a kit of
//! its own beside the kennel, and is
//! linked rather than reimplemented: every collar this crate reads is read through it, and the
//! catena law is honored in exactly one place in rust.
//!
//! Two consumers stand already. A manifest corroboration read is
//! one, and it reaches cargo here — the stopgap membrane that stood ahead of
//! this crate named this library as its removal condition and is struck. The
//! collar validate door's closure read is the other, and it arrives with the
//! roster.
//!
//! THE LIBRARY HAS THREE FACES AND ONE DISCIPLINE: `bkcl_drive` hands the child
//! this process's streams, `bkcl_recall` takes them whole, `bkcl_attend` takes
//! them line by line, and all compose the invocation in the one interior place,
//! so none can reach cargo with the discipline half-applied. A consumer that
//! wants cargo's answer as data takes the recall; one whose operator watches a
//! compiler work takes the attended face under the voice, which renders the
//! build as the door's own; the drive is left to a caller that reads cargo's
//! stream as its own data from outside this process.

#![deny(warnings)]
#![allow(non_camel_case_types)]
#![allow(private_interfaces)]

// SIX OF THESE MODULES ARE BLANK, one per letter the rollout has pre-allocated
// for a mechanism still to be built. They stand here rather than arriving with
// the changes that fill them because those changes are built in parallel worktrees: a
// module line each of them added beside its neighbours' is a merge conflict at
// every merge, and a line each of them EDITS is not. Every blank carries a doc
// line saying what will fill it and nothing else, and its word is a guess its
// own pace may change.
pub mod bkcc_record;
pub mod bkcd_preflight;
pub mod bkce_election;
pub mod bkcf_guard;
pub mod bkcg_gangline;
pub mod bkch_heel;
pub mod bkci_pipeline;
pub mod bkcj_json;
pub mod bkcl_leash;
pub mod bkcm_mush;
pub mod bkcn_delouse;
pub mod bkco_output;
pub mod bkcq_kibble;
pub mod bkcra_palisade;
pub mod bkcrc_channel;
pub mod bkcrd_dispatch;
pub mod bkcre_resolve;
pub mod bkcrf_fence;
pub mod bkcrg_cargo;
pub mod bkcrj_journal;
pub mod bkcrk_kibbled;
pub mod bkcrl_lockfile;
pub mod bkcrm_measure;
pub mod bkcrn_environed;
pub mod bkcro_tongue;
pub mod bkcrp_pyproject;
pub mod bkcrs_seat;
pub mod bkcrt_attend;
pub mod bkcru_uv;
pub mod bkcry_pytest;
pub mod bkcs_stamp;
pub mod bkct_tattoo;
pub mod bkcv_voice;
pub mod bkcx_python;
pub mod bkcy_sweep;
pub mod bkcz_muzzle;

// THE GENERATED BREVIARY, rendered whole and never hand-edited - the file's own
// head says so, and names no tool, because this crate ships and the render door
// does not: the set forms of the governed words this crate prints, held in
// usufruct from the substrate, which has no Rust target of its own. It seats at
// the `bk` grain rather than under `bkc` because it is no module of the
// kennel's own discipline - a hand has no business in it - on the vok kit's
// precedent for its generated file.
#[cfg_attr(rustfmt, rustfmt::skip)]
pub mod bkg_breviary;

// A TWIN APIECE FOR THE BLANKS ABOVE, and for the same reason: the hurdle file
// a pace will fill is opened here so no two paces author a line beside each
// other.
#[cfg(test)]
mod bktb_substrate;
#[cfg(test)]
mod bktc_record;
#[cfg(test)]
mod bktd_preflight;
#[cfg(test)]
mod bkte_election;
#[cfg(test)]
mod bktf_guard;
#[cfg(test)]
mod bktg_gangline;
#[cfg(test)]
mod bkth_heel;
#[cfg(test)]
mod bkti_pipeline;
#[cfg(test)]
mod bktj_json;
#[cfg(test)]
mod bktl_leash;
#[cfg(test)]
mod bktm_mush;
#[cfg(test)]
mod bktn_delouse;
#[cfg(test)]
mod bktq_kibble;
#[cfg(test)]
mod bktra_palisade;
#[cfg(test)]
mod bktrc_channel;
#[cfg(test)]
mod bktrd_dispatch;
#[cfg(test)]
mod bktre_resolve;
#[cfg(test)]
mod bktrf_fence;
#[cfg(test)]
mod bktrj_journal;
#[cfg(test)]
mod bktrk_kibbled;
#[cfg(test)]
mod bktrl_lockfile;
#[cfg(test)]
mod bktrm_measure;
#[cfg(test)]
mod bktrn_environed;
#[cfg(test)]
mod bktro_tongue;
#[cfg(test)]
mod bktrp_pyproject;
#[cfg(test)]
mod bktrs_seat;
#[cfg(test)]
mod bktrt_attend;
#[cfg(test)]
mod bktrv_provision;
#[cfg(test)]
mod bktry_pytest;
#[cfg(test)]
mod bkts_stamp;
#[cfg(test)]
mod bktt_tattoo;
#[cfg(test)]
mod bktv_voice;
#[cfg(test)]
mod bktw_whistle;
#[cfg(test)]
mod bktx_python;
#[cfg(test)]
mod bkty_sweep;
#[cfg(test)]
mod bktz_muzzle;

// THE COMPOSING SURFACE, AND THE ONLY MODULES HERE THAT A CONSUMER MAY REACH. It
// is the only home for reaching the temp root, composing a repository or
// spawning the kennel, the lure at its core and a module for each family of what
// a lure is asked for, and the substrate's own suite composes seats through it,
// so the surface has to cross a crate boundary that `cfg(test)` alone cannot: a
// dependent's build never sets it.
//
// THE FEATURE IS WHAT KEEPS IT OUT OF THE BINARY, so every module of it wears the
// gate. No binary build of this crate names it, and a consumer that does takes
// this crate as a dev-dependency, which cargo compiles into a test target and
// never into a binary — so the exergue election's carve-out of src/bkt*
// (Tools/bkk/bk0/bkce_roots.txt) states what it has always stated: nothing under
// it can change the built artifact.
#[cfg(any(test, feature = "lure"))]
pub mod bktrb_substrate;
#[cfg(any(test, feature = "lure"))]
pub mod bktrh_toolchain;
#[cfg(any(test, feature = "lure"))]
pub mod bktri_drive;
#[cfg(any(test, feature = "lure"))]
pub mod bktrq_haynet;
#[cfg(any(test, feature = "lure"))]
pub mod bktrw_wheel;
#[cfg(any(test, feature = "lure"))]
pub mod bktrx_exemplar;
#[cfg(any(test, feature = "lure"))]
pub mod bktu_lure;

// eof
