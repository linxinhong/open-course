//! Tests for the `.cr` container module.

use std::io::Cursor;

use super::*;

/// Build a minimal valid `.cr` archive in memory.
fn build_minimal_cr() -> Vec<u8> {
    let manifest = serde_json::json!({
        "formatVersion": "0.1.0",
        "dslVersion": "0.1.0",
        "title": "Test Course",
        "revision": 1,
        "changes": []
    });
    let stage = serde_json::json!({
        "id": "stage-1",
        "name": "Test",
        "createdAt": 1,
        "updatedAt": 1
    });

    let mut cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    writer.start_file(MANIFEST_ENTRY, options).unwrap();
    writer
        .write_all(&serde_json::to_vec(&manifest).unwrap())
        .unwrap();
    writer.start_file(STAGE_ENTRY, options).unwrap();
    writer
        .write_all(&serde_json::to_vec(&stage).unwrap())
        .unwrap();
    writer.finish().unwrap();
    cursor.into_inner()
}

#[test]
fn minimal_cr_loads_and_saves() {
    let bytes = build_minimal_cr();
    let container = Container::load(&bytes).expect("load minimal cr");
    assert_eq!(container.manifest().title, "Test Course");
    assert!(container.is_writable());

    let saved = container.save().expect("save minimal cr");
    let reloaded = Container::load(&saved).expect("reload saved cr");
    assert_eq!(reloaded.manifest().title, "Test Course");
}

#[test]
fn stage_unknown_fields_survive_round_trip() {
    // Build a container with deep unknown fields in stage.json
    let mut cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file(MANIFEST_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&serde_json::json!({
                "formatVersion": "0.1.0",
                "dslVersion": "0.1.0",
                "title": "T",
                "revision": 1
            }))
            .unwrap()
            .as_slice(),
        )
        .unwrap();
    writer.start_file(STAGE_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&serde_json::json!({
                "id": "stage-1",
                "name": "T",
                "createdAt": 1,
                "updatedAt": 1,
                "futureExtension": {
                    "nested": {
                        "deeper": [1, 2, 3],
                        "flag": true
                    },
                    "other": "kept"
                }
            }))
            .unwrap()
            .as_slice(),
        )
        .unwrap();
    writer.finish().unwrap();
    let bytes = cursor.into_inner();

    let container = Container::load(&bytes).expect("load");
    // Unknown field is in raw DOM
    assert_eq!(
        container.stage_raw()["futureExtension"]["nested"]["deeper"],
        serde_json::json!([1, 2, 3])
    );

    // Modify a known field and save
    let mut c = container;
    let mut new_stage = c.stage_raw().clone();
    new_stage["name"] = serde_json::json!("Updated Name");
    c.set_stage_json(&new_stage).unwrap();
    let saved = c.save().unwrap();

    let reloaded = Container::load(&saved).expect("reload");
    assert_eq!(reloaded.stage_raw()["name"], "Updated Name");
    assert_eq!(
        reloaded.stage_raw()["futureExtension"]["nested"]["deeper"],
        serde_json::json!([1, 2, 3])
    );
    assert_eq!(reloaded.stage_raw()["futureExtension"]["other"], "kept");
}

#[test]
fn manifest_unknown_fields_survive_round_trip() {
    let mut cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file(MANIFEST_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&serde_json::json!({
                "formatVersion": "0.1.0",
                "dslVersion": "0.1.0",
                "title": "T",
                "revision": 1,
                "creator": {
                    "name": "Someone",
                    "tool": "future-tool"
                }
            }))
            .unwrap()
            .as_slice(),
        )
        .unwrap();
    writer.start_file(STAGE_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&serde_json::json!({
                "id": "stage-1",
                "name": "T",
                "createdAt": 1,
                "updatedAt": 1
            }))
            .unwrap()
            .as_slice(),
        )
        .unwrap();
    writer.finish().unwrap();
    let bytes = cursor.into_inner();

    let container = Container::load(&bytes).expect("load");
    assert_eq!(container.manifest_raw()["creator"]["name"], "Someone");

    let saved = container.save().unwrap();
    let reloaded = Container::load(&saved).expect("reload");
    assert_eq!(reloaded.manifest_raw()["creator"]["tool"], "future-tool");
}

#[test]
fn untouched_entries_keep_bytes() {
    let mut cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file(MANIFEST_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&serde_json::json!({
                "formatVersion": "0.1.0",
                "dslVersion": "0.1.0",
                "title": "T",
                "revision": 1
            }))
            .unwrap()
            .as_slice(),
        )
        .unwrap();
    writer.start_file(STAGE_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&serde_json::json!({
                "id": "s",
                "name": "T",
                "createdAt": 1,
                "updatedAt": 1
            }))
            .unwrap()
            .as_slice(),
        )
        .unwrap();
    // Extra entries
    let asset_bytes = b"\x00\x01\x02\x03PNG data";
    let prompt_bytes = b"# Prompt\n\nGenerate something.";
    let viewer_bytes = b"<!doctype html><html></html>";
    writer.start_file("assets/logo.png", options).unwrap();
    writer.write_all(asset_bytes).unwrap();
    writer.start_file("prompts/scene-1.md", options).unwrap();
    writer.write_all(prompt_bytes).unwrap();
    writer.start_file("viewer.html", options).unwrap();
    writer.write_all(viewer_bytes).unwrap();
    writer.finish().unwrap();
    let bytes = cursor.into_inner();

    let container = Container::load(&bytes).expect("load");
    assert_eq!(container.entry_names().count(), 3);
    let saved = container.save().unwrap();
    let reloaded = Container::load(&saved).expect("reload");

    // Find each entry and compare bytes
    for name in reloaded.entry_names() {
        match name {
            "assets/logo.png" => {
                assert_eq!(reloaded.entry_bytes(name), Some(asset_bytes.as_slice()));
            }
            "prompts/scene-1.md" => {
                assert_eq!(reloaded.entry_bytes(name), Some(prompt_bytes.as_slice()));
            }
            "viewer.html" => {
                assert_eq!(reloaded.entry_bytes(name), Some(viewer_bytes.as_slice()));
            }
            _ => panic!("unexpected entry {name}"),
        }
    }
}

#[test]
fn newer_format_version_rejects_save() {
    let mut cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file(MANIFEST_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&serde_json::json!({
                "formatVersion": "9.9.9",
                "dslVersion": "0.1.0",
                "title": "Future",
                "revision": 1
            }))
            .unwrap()
            .as_slice(),
        )
        .unwrap();
    writer.start_file(STAGE_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&serde_json::json!({
                "id": "s",
                "name": "T",
                "createdAt": 1,
                "updatedAt": 1
            }))
            .unwrap()
            .as_slice(),
        )
        .unwrap();
    writer.finish().unwrap();
    let bytes = cursor.into_inner();

    let container = Container::load(&bytes).expect("load (read-only diagnosis)");
    assert!(!container.is_writable());
    assert!(matches!(
        container.save(),
        Err(FormatError::NewerFormatVersion { .. })
    ));
}

#[test]
fn missing_manifest_is_error() {
    let mut cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file(STAGE_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&serde_json::json!({
                "id": "s",
                "name": "T",
                "createdAt": 1,
                "updatedAt": 1
            }))
            .unwrap()
            .as_slice(),
        )
        .unwrap();
    writer.finish().unwrap();
    let bytes = cursor.into_inner();

    assert!(matches!(
        Container::load(&bytes),
        Err(FormatError::MissingManifest)
    ));
}

#[test]
fn missing_stage_is_error() {
    let mut cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file(MANIFEST_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&serde_json::json!({
                "formatVersion": "0.1.0",
                "dslVersion": "0.1.0",
                "title": "T",
                "revision": 1
            }))
            .unwrap()
            .as_slice(),
        )
        .unwrap();
    writer.finish().unwrap();
    let bytes = cursor.into_inner();

    assert!(matches!(
        Container::load(&bytes),
        Err(FormatError::MissingStage)
    ));
}

#[test]
fn duplicate_manifest_is_error() {
    // ZIP with two entries named manifest.json, constructed with Python's
    // zipfile (the Rust `zip` writer refuses duplicates at write time).
    let bytes = base64_decode(
        "UEsDBBQAAAAAADgLFl1VugRKRwAAAEcAAAANAAAAbWFuaWZlc3QuanNvbnsiZm9ybWF0VmVyc2lvbiI6IjAuMS4wIiwiZHNsVmVyc2lvbiI6IjAuMS4wIiwidGl0bGUiOiJUIiwicmV2aXNpb24iOjF9UEsDBBQAAAAAADgLFl1IXaeTSAAAAEgAAAANAAAAbWFuaWZlc3QuanNvbnsiZm9ybWF0VmVyc2lvbiI6IjAuMS4wIiwiZHNsVmVyc2lvbiI6IjAuMS4wIiwidGl0bGUiOiJUMiIsInJldmlzaW9uIjoxfVBLAwQUAAAAAAA4CxZdQ7+mowIAAAACAAAACgAAAHN0YWdlLmpzb257fVBLAQIUAxQAAAAAADgLFl1VugRKRwAAAEcAAAANAAAAAAAAAAAAAACAAQAAAABtYW5pZmVzdC5qc29uUEsBAhQDFAAAAAAAOAsWXUhdp5NIAAAASAAAAA0AAAAAAAAAAAAAAIABcgAAAG1hbmlmZXN0Lmpzb25QSwECFAMUAAAAAAA4CxZdQ7+mowIAAAACAAAACgAAAAAAAAAAAAAAgAHlAAAAc3RhZ2UuanNvblBLBQYAAAAAAwADAK4AAAAPAQAAAAA=",
    );

    let result = Container::load(&bytes);
    assert!(
        matches!(result, Err(FormatError::DuplicateManifest)),
        "expected DuplicateManifest, got: {result:?}"
    );
}

#[test]
fn duplicate_stage_is_error() {
    // ZIP with two stage.json entries. `zip`'s lookup API collapses duplicate
    // names, so this regression uses a prebuilt archive to exercise the
    // central-directory duplicate detector through Container's public seam.
    let bytes = base64_decode(
        "UEsDBBQAAAAAADJFFl2CfrEuTgAAAE4AAAANAAAAbWFuaWZlc3QuanNvbnsiZm9ybWF0VmVyc2lvbiI6ICIwLjEuMCIsICJkc2xWZXJzaW9uIjogIjAuMS4wIiwgInRpdGxlIjogIlQiLCAicmV2aXNpb24iOiAxfVBLAwQUAAAAAAAyRRZdQ7+mowIAAAACAAAACgAAAHN0YWdlLmpzb257fVBLAwQUAAAAAAAyRRZdQ7+mowIAAAACAAAACgAAAHN0YWdlLmpzb257fVBLAQIUAxQAAAAAADJFFl2CfrEuTgAAAE4AAAANAAAAAAAAAAAAAACAAQAAAABtYW5pZmVzdC5qc29uUEsBAhQDFAAAAAAAMkUWXUO/pqMCAAAAAgAAAAoAAAAAAAAAAAAAAIABeQAAAHN0YWdlLmpzb25QSwECFAMUAAAAAAAyRRZdQ7+mowIAAAACAAAACgAAAAAAAAAAAAAAgAGjAAAAc3RhZ2UuanNvblBLBQYAAAAAAwADAKsAAADNAAAAAAA=",
    );
    assert!(matches!(
        Container::load(&bytes),
        Err(FormatError::DuplicateStage)
    ));
}

fn base64_decode(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut buffer = 0u32;
    let mut bits = 0u32;
    for c in s.bytes() {
        let value = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => {
                break;
            }
            _ => continue,
        } as u32;
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    out
}

#[test]
fn bad_json_is_error() {
    let mut cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file(MANIFEST_ENTRY, options).unwrap();
    writer.write_all(b"{not valid json").unwrap();
    writer.start_file(STAGE_ENTRY, options).unwrap();
    writer.write_all(b"{}").unwrap();
    writer.finish().unwrap();
    let bytes = cursor.into_inner();

    assert!(matches!(
        Container::load(&bytes),
        Err(FormatError::InvalidJson { .. })
    ));
}

#[test]
fn bad_zip_is_error() {
    let bytes = b"this is not a zip file";
    assert!(matches!(
        Container::load(bytes),
        Err(FormatError::InvalidZip(_))
    ));
}

#[test]
fn unsafe_entry_name_is_error() {
    let mut cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file(MANIFEST_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&serde_json::json!({
                "formatVersion": "0.1.0",
                "dslVersion": "0.1.0",
                "title": "T",
                "revision": 1
            }))
            .unwrap()
            .as_slice(),
        )
        .unwrap();
    writer.start_file(STAGE_ENTRY, options).unwrap();
    writer.write_all(b"{}").unwrap();
    writer.start_file("../evil.txt", options).unwrap();
    writer.write_all(b"evil").unwrap();
    writer.finish().unwrap();
    let bytes = cursor.into_inner();

    assert!(matches!(
        Container::load(&bytes),
        Err(FormatError::UnsafeEntryName(_))
    ));
}

#[test]
fn entry_size_limit_enforced() {
    let mut cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file(MANIFEST_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&serde_json::json!({
                "formatVersion": "0.1.0",
                "dslVersion": "0.1.0",
                "title": "T",
                "revision": 1
            }))
            .unwrap()
            .as_slice(),
        )
        .unwrap();
    writer.start_file(STAGE_ENTRY, options).unwrap();
    writer.write_all(b"{}").unwrap();
    writer.start_file("assets/big.bin", options).unwrap();
    writer.write_all(&vec![0u8; 1024]).unwrap();
    writer.finish().unwrap();
    let bytes = cursor.into_inner();

    let limits = Limits {
        max_entries: 100,
        max_entry_size: 512,
        max_total_size: 1 << 20,
    };
    assert!(matches!(
        Container::load_with_limits(&bytes, limits),
        Err(FormatError::EntryTooLarge { .. })
    ));
}

#[test]
fn entry_count_limit_enforced() {
    let bytes = build_minimal_cr();
    let limits = Limits {
        max_entries: 1, // only one entry allowed; archive has 2
        max_entry_size: 1 << 20,
        max_total_size: 1 << 20,
    };
    assert!(matches!(
        Container::load_with_limits(&bytes, limits),
        Err(FormatError::TooManyEntries { .. })
    ));
}

#[test]
fn total_uncompressed_size_limit_is_enforced_for_compressed_input() {
    let mut cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file(MANIFEST_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&serde_json::json!({
                "formatVersion": "0.1.0",
                "dslVersion": "0.1.0",
                "title": "T",
                "revision": 1
            }))
            .unwrap()
            .as_slice(),
        )
        .unwrap();
    writer.start_file(STAGE_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&serde_json::json!({
                "id": "s",
                "name": "T",
                "createdAt": 1,
                "updatedAt": 1
            }))
            .unwrap()
            .as_slice(),
        )
        .unwrap();
    writer
        .start_file("assets/highly-compressible.bin", options)
        .unwrap();
    writer.write_all(&vec![0_u8; 4_096]).unwrap();
    writer.finish().unwrap();
    let bytes = cursor.into_inner();

    // The zeros compress very well, but limits apply to their expanded size.
    assert!(bytes.len() < 1_000, "fixture should exercise compression");
    let limits = Limits {
        max_entries: 10,
        max_entry_size: 8 * 1024,
        max_total_size: 512,
    };
    assert!(matches!(
        Container::load_with_limits(&bytes, limits),
        Err(FormatError::TotalSizeExceeded { .. })
    ));
}
