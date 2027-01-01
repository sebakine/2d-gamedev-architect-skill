//! Zero-dependency read-only WAV audio auditor (`gda audio`).
//! Validates RIFF/WAVE headers, budgets, digital clipping, silence, and sample rates offline.

use crate::{analyze, architecture::AnalyzeConfig, walk};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
};

const MIB: u64 = 1 << 20;
const MAX_WAV_BYTES: u64 = 64 * MIB;
const CLIP_RUN_THRESHOLD: usize = 4;

struct WavMetrics {
    bytes: u64,
    channels: u16,
    sample_rate: u32,
    bits_per_sample: u16,
    duration_sec: f64,
    peak: f64,
    clipped_runs: usize,
}

enum WavError {
    Invalid(String),
    Limit(&'static str),
}

fn read_u16_le(slice: &[u8]) -> u16 {
    u16::from_le_bytes([slice[0], slice[1]])
}

fn read_u32_le(slice: &[u8]) -> u32 {
    u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]])
}

fn inspect_wav(path: &Path) -> Result<WavMetrics, WavError> {
    let meta = fs::symlink_metadata(path).map_err(|e| WavError::Invalid(e.to_string()))?;
    if walk::is_redirected(path, &meta) || !meta.is_file() {
        return Err(WavError::Invalid(
            "Refusing redirected or non-file WAV".into(),
        ));
    }
    let bytes = meta.len();
    if bytes > MAX_WAV_BYTES {
        return Err(WavError::Limit("WAV input exceeds 64 MiB safety limit"));
    }
    if bytes < 44 {
        return Err(WavError::Invalid(
            "Truncated WAV header (< 44 bytes)".into(),
        ));
    }
    let mut buf = Vec::with_capacity(bytes.min(MIB) as usize);
    File::open(path)
        .and_then(|f| f.take(MAX_WAV_BYTES + 1).read_to_end(&mut buf))
        .map_err(|e| WavError::Invalid(e.to_string()))?;

    if buf.len() as u64 > MAX_WAV_BYTES {
        return Err(WavError::Limit("WAV input exceeds 64 MiB safety limit"));
    }
    if buf.len() as u64 != bytes {
        return Err(WavError::Invalid("WAV changed during read".into()));
    }
    if &buf[0..4] != b"RIFF" || &buf[8..12] != b"WAVE" {
        return Err(WavError::Invalid("Invalid RIFF/WAVE signature".into()));
    }

    let mut offset = 12usize;
    let mut fmt_info: Option<(u16, u16, u32, u16)> = None;
    let mut data_slice: Option<&[u8]> = None;

    while offset + 8 <= buf.len() {
        let id = &buf[offset..offset + 4];
        let chunk_size = read_u32_le(&buf[offset + 4..offset + 8]) as usize;
        offset += 8;
        if offset
            .checked_add(chunk_size)
            .is_none_or(|end| end > buf.len())
        {
            return Err(WavError::Invalid("Truncated WAV chunk payload".into()));
        }
        let payload = &buf[offset..offset + chunk_size];
        if id == b"fmt " {
            if chunk_size < 16 {
                return Err(WavError::Invalid("Malformed WAV fmt chunk".into()));
            }
            let audio_format = read_u16_le(&payload[0..2]);
            let channels = read_u16_le(&payload[2..4]);
            let sample_rate = read_u32_le(&payload[4..8]);
            let bits_per_sample = read_u16_le(&payload[14..16]);
            // Handle WAVE_FORMAT_EXTENSIBLE (0xFFFE) with full 16-byte KSDATAFORMAT_SUBTYPE check.
            let resolved_format = if audio_format == 0xFFFE {
                const KSDATA_TAIL: [u8; 12] = [
                    0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71,
                ];
                if chunk_size < 40 {
                    return Err(WavError::Invalid(
                        "Malformed WAV extensible fmt chunk".into(),
                    ));
                }
                let valid_bits = read_u16_le(&payload[18..20]);
                if valid_bits == 0 || valid_bits > bits_per_sample {
                    return Err(WavError::Invalid(
                        "Invalid WAV extensible valid bits".into(),
                    ));
                }
                if payload[26..28] != [0x00, 0x00] || payload[28..40] != KSDATA_TAIL {
                    return Err(WavError::Invalid(
                        "Unsupported WAV extensible SubFormat GUID".into(),
                    ));
                }
                read_u16_le(&payload[24..26])
            } else {
                audio_format
            };
            fmt_info = Some((resolved_format, channels, sample_rate, bits_per_sample));
        } else if id == b"data" {
            data_slice = Some(payload);
        }
        // Chunks are word-aligned (padded with 1 byte if chunk_size is odd).
        offset += chunk_size + (chunk_size & 1);
    }

    let (format_tag, channels, sample_rate, bits_per_sample) =
        fmt_info.ok_or_else(|| WavError::Invalid("Missing WAV fmt chunk".into()))?;
    let data = data_slice.ok_or_else(|| WavError::Invalid("Missing WAV data chunk".into()))?;
    if channels == 0 || sample_rate == 0 {
        return Err(WavError::Invalid(
            "Invalid WAV channel count or sample rate".into(),
        ));
    }

    let bytes_per_sample = match (format_tag, bits_per_sample) {
        (1, 8) => 1usize,
        (1, 16) => 2usize,
        (1, 24) => 3usize,
        (1, 32) => 4usize,
        (3, 32) => 4usize,
        (3, 64) => 8usize,
        _ => {
            return Err(WavError::Invalid(format!(
                "Unsupported WAV format={format_tag} bits={bits_per_sample}"
            )))
        }
    };
    let frame_bytes = bytes_per_sample * usize::from(channels);
    if data.is_empty() || data.len() % frame_bytes != 0 {
        return Err(WavError::Invalid(
            "Empty or misaligned WAV sample data".into(),
        ));
    }

    let frames = data.len() / frame_bytes;
    let duration_sec = frames as f64 / f64::from(sample_rate);
    let mut peak = 0.0f64;
    let mut run_len = vec![0usize; usize::from(channels)];
    let mut run_sign = vec![0i8; usize::from(channels)];
    let mut clipped_runs = 0usize;

    for frame in data.chunks_exact(frame_bytes) {
        for (ch, sample_bytes) in frame.chunks_exact(bytes_per_sample).enumerate() {
            let (amp, clip_sign) = match (format_tag, bits_per_sample) {
                (1, 8) => {
                    let v = sample_bytes[0];
                    let sign = if v == 255 {
                        1
                    } else if v == 0 {
                        -1
                    } else {
                        0
                    };
                    (((f64::from(v) - 128.0) / 128.0).abs(), sign)
                }
                (1, 16) => {
                    let s = i16::from_le_bytes([sample_bytes[0], sample_bytes[1]]);
                    let sign = if s == i16::MAX {
                        1
                    } else if s == i16::MIN {
                        -1
                    } else {
                        0
                    };
                    ((f64::from(s) / 32768.0).abs(), sign)
                }
                (1, 24) => {
                    let raw = (i32::from(sample_bytes[0]))
                        | (i32::from(sample_bytes[1]) << 8)
                        | (i32::from(sample_bytes[2] as i8) << 16);
                    let sign = if raw >= 8_388_607 {
                        1
                    } else if raw <= -8_388_607 {
                        -1
                    } else {
                        0
                    };
                    ((f64::from(raw) / 8_388_608.0).abs(), sign)
                }
                (1, 32) => {
                    let s = i32::from_le_bytes([
                        sample_bytes[0],
                        sample_bytes[1],
                        sample_bytes[2],
                        sample_bytes[3],
                    ]);
                    let sign = if s == i32::MAX {
                        1
                    } else if s <= i32::MIN + 1 {
                        -1
                    } else {
                        0
                    };
                    ((f64::from(s) / 2_147_483_648.0).abs(), sign)
                }
                (3, 32) => {
                    let s = f32::from_le_bytes([
                        sample_bytes[0],
                        sample_bytes[1],
                        sample_bytes[2],
                        sample_bytes[3],
                    ]);
                    if s.is_finite() {
                        let sign = if s >= 1.0 {
                            1
                        } else if s <= -1.0 {
                            -1
                        } else {
                            0
                        };
                        (f64::from(s.abs()), sign)
                    } else {
                        return Err(WavError::Invalid("Non-finite WAV sample".into()));
                    }
                }
                (3, 64) => {
                    let s = f64::from_le_bytes([
                        sample_bytes[0],
                        sample_bytes[1],
                        sample_bytes[2],
                        sample_bytes[3],
                        sample_bytes[4],
                        sample_bytes[5],
                        sample_bytes[6],
                        sample_bytes[7],
                    ]);
                    if s.is_finite() {
                        let sign = if s >= 1.0 {
                            1
                        } else if s <= -1.0 {
                            -1
                        } else {
                            0
                        };
                        (s.abs(), sign)
                    } else {
                        return Err(WavError::Invalid("Non-finite WAV sample".into()));
                    }
                }
                _ => (0.0, 0),
            };

            if amp > peak {
                peak = amp;
            }
            if clip_sign != 0 {
                if run_sign[ch] == clip_sign {
                    run_len[ch] += 1;
                } else {
                    run_sign[ch] = clip_sign;
                    run_len[ch] = 1;
                }
                if run_len[ch] == CLIP_RUN_THRESHOLD {
                    clipped_runs += 1;
                }
            } else {
                run_sign[ch] = 0;
                run_len[ch] = 0;
            }
        }
    }

    Ok(WavMetrics {
        bytes,
        channels,
        sample_rate,
        bits_per_sample,
        duration_sec,
        peak,
        clipped_runs,
    })
}

fn collect_wavs(
    root: &Path,
    cfg: &AnalyzeConfig,
    skipped_links: &mut usize,
) -> io::Result<BTreeMap<String, PathBuf>> {
    let mut stack = vec![(root.to_owned(), 0usize)];
    let mut paths = BTreeMap::new();
    let mut visited = 0usize;
    while let Some((dir, depth)) = stack.pop() {
        if depth > analyze::MAX_DEPTH {
            return Err(io::Error::other("Audio scan depth exceeded"));
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let meta = fs::symlink_metadata(&path)?;
            if walk::is_redirected(&path, &meta) {
                *skipped_links += 1;
                continue;
            }
            let kind = meta.file_type();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') {
                continue;
            }
            if kind.is_dir()
                && (analyze::excluded_dir(&name) || cfg.ignore_dirs.contains(name.as_ref()))
            {
                continue;
            }
            visited += 1;
            if visited > analyze::MAX_FILES {
                return Err(io::Error::other("Audio scan entry limit exceeded"));
            }
            if kind.is_dir() {
                stack.push((path, depth + 1));
            } else if kind.is_file()
                && path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("wav"))
            {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_str()
                    .ok_or(io::Error::other("Non-UTF8 WAV path"))?
                    .replace(std::path::MAIN_SEPARATOR, "/");
                paths.insert(rel, path);
            }
        }
    }
    Ok(paths)
}

pub fn scan_audio(root: &Path, strict: bool) -> Result<Value, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    if !root.is_dir() {
        return Err("Expected a game directory".into());
    }
    let cfg = AnalyzeConfig::load(&root).map_err(|e| e.to_string())?;
    let max_audio_bytes = cfg.max_audio_mib.saturating_mul(MIB);
    let mut skipped_links = 0usize;
    let paths = collect_wavs(&root, &cfg, &mut skipped_links).map_err(|e| e.to_string())?;
    let mut findings = Vec::new();
    let mut files = Vec::new();
    let mut total_bytes = 0u64;
    let mut add = |id: u8, severity: &str, file: &str, message: &str| {
        findings.push(json!({
            "rule": format!("GDA-AUDIO-{id:03}"),
            "severity": severity,
            "file": file,
            "message": message,
        }));
    };

    for (rel, path) in &paths {
        let m = match inspect_wav(path) {
            Ok(metrics) => metrics,
            Err(WavError::Invalid(msg)) => {
                add(1, "error", rel, &msg);
                continue;
            }
            Err(WavError::Limit(msg)) => {
                add(7, "error", rel, msg);
                continue;
            }
        };
        total_bytes = total_bytes.saturating_add(m.bytes);
        let silent = m.peak < 1e-4;
        let peak_dbfs = if silent {
            -120.0
        } else {
            (20.0 * m.peak.log10() * 100.0).round() / 100.0
        };
        if m.bytes >= max_audio_bytes {
            add(
                2,
                "error",
                rel,
                &format!(
                    "{} bytes exceed configured max_audio_mib ({} MiB)",
                    m.bytes, cfg.max_audio_mib
                ),
            );
        }
        if m.clipped_runs > 0 {
            add(
                3,
                "warning",
                rel,
                &format!(
                    "Digital clipping detected ({} sustained full-scale run(s), peak {:.2} dBFS)",
                    m.clipped_runs, peak_dbfs
                ),
            );
        }
        if silent {
            add(
                4,
                "warning",
                rel,
                "WAV contains only silence (peak < -80 dBFS)",
            );
        }
        if !matches!(m.sample_rate, 44_100 | 48_000) {
            add(
                5,
                "info",
                rel,
                &format!(
                    "Non-standard sample rate {} Hz (prefer 44100 or 48000 Hz)",
                    m.sample_rate
                ),
            );
        }
        if m.bytes >= 2 * MIB && m.duration_sec >= 10.0 {
            add(
                6,
                "info",
                rel,
                &format!(
                    "Long uncompressed WAV ({:.1}s, {:.2} MiB); consider Ogg/Opus for final builds",
                    m.duration_sec,
                    m.bytes as f64 / MIB as f64
                ),
            );
        }
        files.push(json!({
            "file": rel,
            "bytes": m.bytes,
            "channels": m.channels,
            "sample_rate": m.sample_rate,
            "bits_per_sample": m.bits_per_sample,
            "duration_sec": (m.duration_sec * 1000.0).round() / 1000.0,
            "peak_dbfs": peak_dbfs,
            "clipped_runs": m.clipped_runs,
            "silent": silent,
        }));
    }

    let errors = findings.iter().filter(|f| f["severity"] == "error").count();
    let warnings = findings
        .iter()
        .filter(|f| f["severity"] == "warning")
        .count();
    let ok = errors == 0 && (!strict || warnings == 0);
    Ok(json!({
        "ok": ok,
        "strict": strict,
        "skipped_links": skipped_links,
        "wav_files": paths.len(),
        "decoded": files.len(),
        "total_bytes": total_bytes,
        "files": files,
        "findings": findings,
        "errors": errors,
        "warnings": warnings,
    }))
}

fn encode_uri(path: &str) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(path.len());
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
            out.push(b as char);
        } else {
            write!(out, "%{b:02X}").unwrap();
        }
    }
    out
}

fn to_sarif(report: &Value) -> Value {
    let results: Vec<_> = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            let level = if f["severity"] == "info" {
                "note"
            } else {
                f["severity"].as_str().unwrap()
            };
            json!({
                "ruleId": f["rule"],
                "level": level,
                "message": { "text": f["message"] },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": encode_uri(f["file"].as_str().unwrap()) }
                    }
                }]
            })
        })
        .collect();
    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": { "driver": { "name": "GDA", "version": env!("CARGO_PKG_VERSION") } },
            "results": results,
            "properties": {
                "wavFiles": report["wav_files"],
                "decoded": report["decoded"],
                "skippedLinks": report["skipped_links"],
                "ok": report["ok"]
            }
        }]
    })
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    let usage = "Usage: gda audio [ROOT] [--json|--sarif] [--strict]";
    let mut root = None;
    let mut output = None;
    let mut strict = false;
    for arg in args {
        match arg.to_str() {
            Some("--help" | "-h") => {
                println!("{usage}");
                return Ok(true);
            }
            Some("--json") if output.is_none() => output = Some("json"),
            Some("--sarif") if output.is_none() => output = Some("sarif"),
            Some("--strict") => strict = true,
            _ if root.is_none() && !arg.to_string_lossy().starts_with('-') => {
                root = Some(Path::new(arg))
            }
            _ => return Err(usage.into()),
        }
    }
    let report = scan_audio(root.unwrap_or(Path::new(".")), strict)?;
    match output {
        Some("json") => println!("{report}"),
        Some("sarif") => println!("{}", to_sarif(&report)),
        _ => {
            println!(
                "gda audio: wav={} decoded={} total={:.2} MiB errors={} warnings={} skipped_links={}",
                report["wav_files"],
                report["decoded"],
                report["total_bytes"].as_u64().unwrap() as f64 / MIB as f64,
                report["errors"],
                report["warnings"],
                report["skipped_links"],
            );
            for item in report["findings"].as_array().unwrap() {
                println!(
                    "  [{}] {} ({}) {}",
                    item["severity"].as_str().unwrap_or(""),
                    item["file"].as_str().unwrap_or(""),
                    item["rule"].as_str().unwrap_or(""),
                    item["message"].as_str().unwrap_or(""),
                );
            }
        }
    }
    Ok(report["ok"].as_bool().unwrap())
}
