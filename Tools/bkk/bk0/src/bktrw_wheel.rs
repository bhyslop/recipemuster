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

//! A wheel composed for a hurdle: a real zip archive of stored entries, written
//! here byte by byte so an index a lure serves holds one uv can open.

/// Compose a wheel: a real zip archive of stored entries carrying one module and
/// its metadata, tagged as the hurdle says.
///
/// A REAL ARCHIVE BECAUSE UV OPENS IT AT THE LOCK. A placeholder served as a
/// wheel refuses as an invalid package format before any environment is read
/// (benched), so a hurdle proving a coverage refusal must serve a wheel uv can
/// read metadata out of; the sdist beside it may be a placeholder, the bar
/// keeping uv from opening it. The record carries no digests, which uv tolerates
/// at the lock; no hurdle installs what this composes.
#[allow(dead_code)]
pub fn bktrw_wheel(name: &str, version: &str, tag: &str) -> (String, Vec<u8>) {
    let dist = format!(
        "{}-{}.dist-info",
        name,
        version, //
    );

    let mut entries: Vec<(String, Vec<u8>)> = vec![
        (
            format!(
                "{}/__init__.py",
                name, //
            ),
            format!(
                "BKTU_SERVED = \"{} {}\"\n",
                name,
                version, //
            )
            .into_bytes(),
        ),
        (
            format!(
                "{}/METADATA",
                dist, //
            ),
            format!(
                "Metadata-Version: 2.1\nName: {}\nVersion: {}\n",
                name,
                version, //
            )
            .into_bytes(),
        ),
        (
            format!(
                "{}/WHEEL",
                dist, //
            ),
            format!(
                "Wheel-Version: 1.0\nGenerator: bktu\nRoot-Is-Purelib: true\nTag: {}\n",
                tag, //
            )
            .into_bytes(),
        ),
    ];

    let mut record = String::new();
    for (path, _) in &entries {
        record.push_str(&format!(
            "{},,\n",
            path, //
        ));
    }
    record.push_str(&format!(
        "{}/RECORD,,\n",
        dist, //
    ));
    entries.push((
        format!(
            "{}/RECORD",
            dist, //
        ),
        record.into_bytes(),
    ));

    (
        format!(
            "{}-{}-{}.whl",
            name,
            version,
            tag, //
        ),
        zbktrw_zip(&entries),
    )
}

/// A zip archive of stored entries: local headers, the central directory, and
/// its end record, as the format's specification lays them.
fn zbktrw_zip(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();

    for (path, data) in entries {
        let offset = out.len() as u32;
        let crc = zbktrw_crc32(data);
        let name = path.as_bytes();
        let size = data.len() as u32;

        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0x21u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name);
        out.extend_from_slice(data);

        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0x21u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name);
    }

    let start = out.len() as u32;
    let size = central.len() as u32;
    out.extend_from_slice(&central);

    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&start.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());

    out
}

/// The zip format's own checksum over one entry.
fn zbktrw_crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;

    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }

    !crc
}

// eof
