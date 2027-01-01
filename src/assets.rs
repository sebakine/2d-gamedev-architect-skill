//! Read-only PNG audit. Keep pixel decoding out of the fast architecture scan.
use crate::{analyze, architecture, walk};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    ffi::OsString,
    fs::{self, File},
    io::{self, BufReader, Seek},
    path::{Path, PathBuf},
};

const MIB: u64 = 1 << 20;
const MAX_BYTES: u64 = 256 * MIB;

#[derive(Default)]
struct Profile {
    require_transparency: bool,
    power_of_two: bool,
    multiple_of: u32,
    detect_fake_transparency: Option<bool>,
    detect_alpha_halo: Option<bool>,
    max_colors: Option<u32>,
}

impl Profile {
    fn fake_transparency(&self, heuristics: bool) -> bool {
        self.detect_fake_transparency.unwrap_or(heuristics)
    }

    fn alpha_halo(&self, heuristics: bool) -> bool {
        self.detect_alpha_halo.unwrap_or(heuristics)
    }
}

struct Policy {
    decode: u64,
    texture: Option<u64>,
    total: Option<u64>,
    ignore: BTreeSet<String>,
    profiles: BTreeMap<String, Profile>,
}

fn number(v: &Value, key: &str, max: u64) -> Result<Option<u64>, String> {
    v.get(key)
        .map(|n| {
            n.as_u64()
                .filter(|n| (1..=max).contains(n))
                .ok_or_else(|| format!("{key} must be an integer from 1 to {max}"))
        })
        .transpose()
}

fn validate_keys(v: &Value, allowed: &[&str]) -> Result<(), String> {
    for key in v
        .as_object()
        .ok_or("Expected an asset configuration object")?
        .keys()
    {
        if !allowed.contains(&key.as_str()) {
            return Err(format!("Unknown asset option: {key}"));
        }
    }
    Ok(())
}

impl Policy {
    fn load(root: &Path) -> Result<Self, String> {
        let data = architecture::project_config(root).map_err(|e| e.to_string())?;
        if !data.is_object() {
            return Err("Expected .gdarc.json object".into());
        }
        let empty = json!({});
        let assets = data.get("assets").unwrap_or(&empty);
        validate_keys(assets, &["max_decode_bytes", "max_total_mib", "profiles"])?;
        let mut ignore = BTreeSet::new();
        if let Some(arr) = data.get("ignore_dirs") {
            for item in arr.as_array().ok_or("ignore_dirs must be an array")? {
                ignore.insert(
                    item.as_str()
                        .filter(|s| !s.is_empty())
                        .ok_or("Invalid ignore_dirs entry")?
                        .to_owned(),
                );
            }
        }
        let mut profiles = BTreeMap::new();
        for (dir, rule) in assets
            .get("profiles")
            .unwrap_or(&empty)
            .as_object()
            .ok_or("profiles must be an object")?
        {
            if dir != "."
                && (dir.contains(['\\', ':'])
                    || dir.split('/').any(|p| matches!(p, "" | "." | "..")))
            {
                return Err(format!("Invalid profile directory: {dir}"));
            }
            validate_keys(
                rule,
                &[
                    "require_transparency",
                    "power_of_two",
                    "multiple_of",
                    "detect_fake_transparency",
                    "detect_alpha_halo",
                    "max_colors",
                ],
            )?;
            let flag = |key: &str| {
                rule.get(key).map_or(Ok(false), |v| {
                    v.as_bool().ok_or_else(|| format!("{key} must be boolean"))
                })
            };
            let opt_flag = |key: &str| {
                rule.get(key)
                    .map(|v| v.as_bool().ok_or_else(|| format!("{key} must be boolean")))
                    .transpose()
            };
            profiles.insert(
                dir.clone(),
                Profile {
                    require_transparency: flag("require_transparency")?,
                    power_of_two: flag("power_of_two")?,
                    multiple_of: number(rule, "multiple_of", 65536)?.unwrap_or(1) as u32,
                    detect_fake_transparency: opt_flag("detect_fake_transparency")?,
                    detect_alpha_halo: opt_flag("detect_alpha_halo")?,
                    max_colors: number(rule, "max_colors", 65536)?.map(|n| n as u32),
                },
            );
        }
        Ok(Self {
            decode: number(assets, "max_decode_bytes", MAX_BYTES)?.unwrap_or(64 * MIB),
            texture: number(&data, "max_texture_mib", u64::MAX / MIB)?.map(|n| n * MIB),
            total: number(assets, "max_total_mib", u64::MAX / MIB)?.map(|n| n * MIB),
            ignore,
            profiles,
        })
    }
    fn profile(&self, file: &str) -> Option<&Profile> {
        let mut path = file;
        while let Some((dir, _)) = path.rsplit_once('/') {
            if let Some(p) = self.profiles.get(dir) {
                return Some(p);
            }
            path = dir;
        }
        self.profiles.get(".")
    }
}

struct Image {
    width: u32,
    height: u32,
    channel: bool,
    trns: bool,
    transparent: u64,
    partial: u64,
    palette_exceeded: Option<u32>,
    rgba: Option<Vec<u8>>,
}

enum Failure {
    Invalid(String),
    Limit(&'static str),
    Animated,
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::Invalid(error.to_string())
    }
}

impl From<png::DecodingError> for Failure {
    fn from(error: png::DecodingError) -> Self {
        match error {
            png::DecodingError::LimitsExceeded => {
                Self::Limit("PNG decoder allocation limit exceeded")
            }
            other => Self::Invalid(format!("PNG decode: {other}")),
        }
    }
}

fn pixel_rgba8(pixel: &[u8], color: png::ColorType, unit: usize) -> [u8; 4] {
    match color {
        png::ColorType::Rgba => [pixel[0], pixel[unit], pixel[2 * unit], pixel[3 * unit]],
        png::ColorType::Rgb => [pixel[0], pixel[unit], pixel[2 * unit], 255],
        png::ColorType::GrayscaleAlpha => [pixel[0], pixel[0], pixel[0], pixel[unit]],
        png::ColorType::Grayscale => [pixel[0], pixel[0], pixel[0], 255],
        png::ColorType::Indexed => [pixel[0], pixel[0], pixel[0], 255],
    }
}

fn decode(
    path: &Path,
    limit: u64,
    profile: Option<&Profile>,
    heuristics: bool,
) -> Result<Image, Failure> {
    let mut file = File::open(path)?;
    if file.metadata()?.len() > MAX_BYTES {
        return Err(Failure::Limit("PNG input exceeds 256 MiB"));
    }
    let (width, height) = architecture::png_header(&mut file)?
        .ok_or_else(|| Failure::Invalid("Invalid PNG header".into()))?;
    let base = architecture::rgba8_bytes(width, height);
    if base > limit || width > 65536 || height > 65536 {
        return Err(Failure::Limit("PNG exceeds decode or dimension limit"));
    }
    file.rewind()?;
    let mut opts = png::DecodeOptions::default();
    opts.set_ignore_text_chunk(true);
    opts.set_ignore_iccp_chunk(true);
    opts.set_ignore_checksums(false);
    opts.set_skip_ancillary_crc_failures(false);
    let mut decoder = png::Decoder::new_with_options(BufReader::new(file), opts);
    decoder.set_limits(png::Limits {
        bytes: usize::try_from(limit.min(MAX_BYTES)).unwrap_or(64 * 1024 * 1024),
    });
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info()?;
    let info = reader.info();
    if (info.width, info.height) != (width, height) {
        return Err(Failure::Invalid("PNG header changed".into()));
    }
    if info.animation_control.is_some() {
        return Err(Failure::Animated);
    }
    if reader
        .output_buffer_size()
        .is_none_or(|size| size as u64 > limit)
    {
        return Err(Failure::Limit("Expanded pixels exceed decode limit"));
    }
    let alpha = |color| matches!(color, png::ColorType::Rgba | png::ColorType::GrayscaleAlpha);
    let need_raster =
        profile.is_some_and(|p| p.fake_transparency(heuristics) || p.alpha_halo(heuristics));
    let max_colors = profile.and_then(|p| p.max_colors);
    let mut image = Image {
        width,
        height,
        channel: alpha(info.color_type),
        trns: info.trns.is_some(),
        transparent: 0,
        partial: 0,
        palette_exceeded: None,
        rgba: None,
    };
    let (color, depth) = reader.output_color_type();
    let unit = if depth == png::BitDepth::Sixteen {
        2
    } else {
        1
    };
    let stride = color.samples() * unit;
    let mut colors: Option<HashSet<[u8; 3]>> =
        max_colors.map(|cap| HashSet::with_capacity(cap.min(1024) as usize + 1));

    if need_raster {
        let out_size = reader
            .output_buffer_size()
            .ok_or(Failure::Limit("Expanded pixels exceed decode limit"))?;
        let mut raw = vec![0u8; out_size];
        let frame = reader.next_frame(&mut raw)?;
        reader.finish()?;
        let expected_bytes = (base / 4) as usize * stride;
        if frame.buffer_size() != expected_bytes {
            return Err(Failure::Invalid("Incomplete PNG pixel data".into()));
        }
        let already_rgba8 = color == png::ColorType::Rgba && depth == png::BitDepth::Eight;
        let mut rgba = if already_rgba8 {
            Vec::new()
        } else {
            Vec::with_capacity(base as usize)
        };
        for pixel in raw[..expected_bytes].chunks_exact(stride) {
            if alpha(color) {
                let a = &pixel[stride - unit..];
                if a.iter().all(|&v| v == 0) {
                    image.transparent += 1;
                } else if a.iter().any(|&v| v != 255) {
                    image.partial += 1;
                }
            }
            let p = pixel_rgba8(pixel, color, unit);
            if let (Some(cap), Some(set)) = (max_colors, colors.as_mut()) {
                let visible = if alpha(color) {
                    !pixel[stride - unit..].iter().all(|&v| v == 0)
                } else {
                    true
                };
                if visible && set.len() <= cap as usize {
                    set.insert([p[0], p[1], p[2]]);
                }
            }
            if !already_rgba8 {
                rgba.extend_from_slice(&p);
            }
        }
        if already_rgba8 {
            raw.truncate(expected_bytes);
            image.rgba = Some(raw);
        } else {
            image.rgba = Some(rgba);
        }
    } else {
        let mut pixels = 0u64;
        // Adam7 yields pass rows. Count each sample once, independent of raster order.
        while let Some(row) = reader.next_row()? {
            pixels += (row.data().len() / stride) as u64;
            if alpha(color) || max_colors.is_some() {
                for pixel in row.data().chunks_exact(stride) {
                    let is_transparent = if alpha(color) {
                        let a = &pixel[stride - unit..];
                        if a.iter().all(|&v| v == 0) {
                            image.transparent += 1;
                            true
                        } else {
                            if a.iter().any(|&v| v != 255) {
                                image.partial += 1;
                            }
                            false
                        }
                    } else {
                        false
                    };
                    if let (Some(cap), Some(set)) = (max_colors, colors.as_mut()) {
                        if !is_transparent && set.len() <= cap as usize {
                            let p = pixel_rgba8(pixel, color, unit);
                            set.insert([p[0], p[1], p[2]]);
                        }
                    }
                }
            }
        }
        reader.finish()?;
        if pixels != base / 4 {
            return Err(Failure::Invalid("Incomplete PNG pixel data".into()));
        }
    }

    if let (Some(cap), Some(set)) = (max_colors, colors) {
        if set.len() > cap as usize {
            image.palette_exceeded = Some(cap);
        }
    }
    Ok(image)
}

fn rgb_at(rgba: &[u8], w: usize, x: usize, y: usize) -> [u8; 4] {
    let i = (y * w + x) * 4;
    [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
}

fn max_rgb_diff(a: [u8; 3], b: [u8; 3]) -> u8 {
    a[0].abs_diff(b[0])
        .max(a[1].abs_diff(b[1]))
        .max(a[2].abs_diff(b[2]))
}

fn is_neutral_light(rgb: [u8; 3]) -> bool {
    let lo = rgb[0].min(rgb[1]).min(rgb[2]);
    let hi = rgb[0].max(rgb[1]).max(rgb[2]);
    lo >= 120 && hi - lo <= 18
}

fn luma(rgb: [u8; 3]) -> i32 {
    (i32::from(rgb[0]) * 299 + i32::from(rgb[1]) * 587 + i32::from(rgb[2]) * 114) / 1000
}

fn is_chroma_key(rgb: [u8; 3]) -> bool {
    let magenta = rgb[0] >= 220 && rgb[2] >= 220 && rgb[1] <= 40;
    let green = rgb[1] >= 220 && rgb[0] <= 40 && rgb[2] <= 40;
    magenta || green
}

fn is_solid_backdrop_color(rgb: [u8; 3]) -> bool {
    let pure_white = rgb[0] >= 245 && rgb[1] >= 245 && rgb[2] >= 245;
    pure_white || is_chroma_key(rgb)
}

/// Heuristic GDA-ASSET-005: detect painted neutral checkerboard or uncut white/chroma backdrop
/// on a fully opaque sprite image (opt-in via `detect_fake_transparency`).
fn detect_fake_transparency(rgba: &[u8], width: u32, height: u32) -> Option<&'static str> {
    let (w, h) = (width as usize, height as usize);
    if w < 16 || h < 16 {
        return None;
    }
    // Pattern 5A: painted neutral grey/white checkerboard along outer border cells.
    for &cell in &[4usize, 8, 12, 16, 24, 32] {
        if w < cell * 2 || h < cell * 2 {
            continue;
        }
        let cols = w / cell;
        let rows = h / cell;
        let mut border_cells = Vec::new();
        for cy in 0..rows {
            for cx in 0..cols {
                if cy == 0 || cy + 1 == rows || cx == 0 || cx + 1 == cols {
                    border_cells.push((cx, cy));
                }
            }
        }
        if border_cells.len() < 6 {
            continue;
        }
        // Check each border cell for internal uniformity and collect parity samples.
        let mut even_samples: Vec<[u8; 3]> = Vec::new();
        let mut odd_samples: Vec<[u8; 3]> = Vec::new();
        for &(cx, cy) in &border_cells {
            let x0 = cx * cell;
            let y0 = cy * cell;
            let center = rgb_at(rgba, w, x0 + cell / 2, y0 + cell / 2);
            let c_rgb = [center[0], center[1], center[2]];
            if !is_neutral_light(c_rgb) {
                continue;
            }
            let mut same = 0usize;
            let mut total = 0usize;
            let step = (cell / 4).max(1);
            let mut y = y0;
            while y < y0 + cell {
                let mut x = x0;
                while x < x0 + cell {
                    let px = rgb_at(rgba, w, x, y);
                    if max_rgb_diff([px[0], px[1], px[2]], c_rgb) <= 12 {
                        same += 1;
                    }
                    total += 1;
                    x += step;
                }
                y += step;
            }
            if total > 0 && same * 100 >= total * 85 {
                if (cx + cy) % 2 == 0 {
                    even_samples.push(c_rgb);
                } else {
                    odd_samples.push(c_rgb);
                }
            }
        }
        if even_samples.len() < 3 || odd_samples.len() < 3 {
            continue;
        }
        let median_rgb = |samples: &[[u8; 3]]| -> [u8; 3] {
            let mut ch = [
                Vec::with_capacity(samples.len()),
                Vec::with_capacity(samples.len()),
                Vec::with_capacity(samples.len()),
            ];
            for s in samples {
                ch[0].push(s[0]);
                ch[1].push(s[1]);
                ch[2].push(s[2]);
            }
            for c in &mut ch {
                c.sort_unstable();
            }
            let mid = samples.len() / 2;
            [ch[0][mid], ch[1][mid], ch[2][mid]]
        };
        let even_ref = median_rgb(&even_samples);
        let odd_ref = median_rgb(&odd_samples);
        if (luma(even_ref) - luma(odd_ref)).abs() < 18 {
            continue;
        }
        let even_ok = even_samples
            .iter()
            .filter(|&&c| max_rgb_diff(c, even_ref) <= 12)
            .count();
        let odd_ok = odd_samples
            .iter()
            .filter(|&&c| max_rgb_diff(c, odd_ref) <= 12)
            .count();
        if even_ok >= 3 && odd_ok >= 3 && (even_ok + odd_ok) * 100 >= border_cells.len() * 75 {
            return Some("Opaque image appears to contain a painted checkerboard background");
        }
    }

    // Pattern 5B: uncut solid white or chroma-key backdrop surrounding a distinct interior subject.
    let corners = [
        rgb_at(rgba, w, 0, 0),
        rgb_at(rgba, w, w - 1, 0),
        rgb_at(rgba, w, 0, h - 1),
        rgb_at(rgba, w, w - 1, h - 1),
    ];
    let bg = [corners[0][0], corners[0][1], corners[0][2]];
    if !is_solid_backdrop_color(bg) {
        return None;
    }
    if !corners
        .iter()
        .all(|c| max_rgb_diff([c[0], c[1], c[2]], bg) <= 8)
    {
        return None;
    }
    let mut perim_match = 0usize;
    let mut perim_total = 0usize;
    for x in 0..w {
        for y in [0, h - 1] {
            let px = rgb_at(rgba, w, x, y);
            if max_rgb_diff([px[0], px[1], px[2]], bg) <= 10 {
                perim_match += 1;
            }
            perim_total += 1;
        }
    }
    for y in 1..h - 1 {
        for x in [0, w - 1] {
            let px = rgb_at(rgba, w, x, y);
            if max_rgb_diff([px[0], px[1], px[2]], bg) <= 10 {
                perim_match += 1;
            }
            perim_total += 1;
        }
    }
    if perim_match * 100 < perim_total * 92 {
        return None;
    }
    let mut interior_diff = 0usize;
    let mut interior_total = 0usize;
    let step_x = (w / 64).max(1);
    let step_y = (h / 64).max(1);
    let mut y = 1;
    while y + 1 < h {
        let mut x = 1;
        while x + 1 < w {
            let px = rgb_at(rgba, w, x, y);
            if max_rgb_diff([px[0], px[1], px[2]], bg) >= 40 {
                interior_diff += 1;
            }
            interior_total += 1;
            x += step_x;
        }
        y += step_y;
    }
    if interior_total > 0 && interior_diff * 100 >= interior_total * 10 {
        return Some("Opaque image appears to have an uncut solid white or chroma-key backdrop");
    }
    None
}

/// Heuristic GDA-ASSET-006: detect white matte fringe or chroma-key spill along semi-transparent
/// 1-px silhouette edges (opt-in via `detect_alpha_halo`).
fn detect_alpha_halo(rgba: &[u8], width: u32, height: u32) -> Option<String> {
    let (w, h) = (width as usize, height as usize);
    if w < 4 || h < 4 {
        return None;
    }
    let mut boundary_total = 0u64;
    let mut fringe_hits = 0u64;
    for y in 0..h {
        for x in 0..w {
            let px = rgb_at(rgba, w, x, y);
            if px[3] < 16 || px[3] > 220 {
                continue;
            }
            let mut has_transparent_nb = false;
            let mut opaque_r = 0u32;
            let mut opaque_g = 0u32;
            let mut opaque_b = 0u32;
            let mut opaque_count = 0u32;
            let neighbors = [
                (x.wrapping_sub(1), y, x > 0),
                (x + 1, y, x + 1 < w),
                (x, y.wrapping_sub(1), y > 0),
                (x, y + 1, y + 1 < h),
            ];
            for (nx, ny, ok) in neighbors {
                if !ok {
                    continue;
                }
                let nb = rgb_at(rgba, w, nx, ny);
                if nb[3] <= 15 {
                    has_transparent_nb = true;
                } else if nb[3] >= 245 {
                    opaque_r += u32::from(nb[0]);
                    opaque_g += u32::from(nb[1]);
                    opaque_b += u32::from(nb[2]);
                    opaque_count += 1;
                }
            }
            if !has_transparent_nb || opaque_count == 0 {
                continue;
            }
            boundary_total += 1;
            let interior = [
                (opaque_r / opaque_count) as u8,
                (opaque_g / opaque_count) as u8,
                (opaque_b / opaque_count) as u8,
            ];
            let edge = [px[0], px[1], px[2]];
            let edge_lo = edge[0].min(edge[1]).min(edge[2]);
            let edge_hi = edge[0].max(edge[1]).max(edge[2]);
            let int_hi = interior[0].max(interior[1]).max(interior[2]);
            let white_fringe = edge_lo >= 215
                && (edge_hi - edge_lo) <= 30
                && int_hi <= 150
                && (luma(edge) - luma(interior)) >= 85;
            let magenta_spill = edge[0] >= 180
                && edge[2] >= 180
                && i32::from(edge[1]) + 80 <= i32::from(edge[0].min(edge[2]))
                && max_rgb_diff(edge, interior) >= 90;
            let green_spill = edge[1] >= 180
                && i32::from(edge[0]) + 80 <= i32::from(edge[1])
                && i32::from(edge[2]) + 80 <= i32::from(edge[1])
                && max_rgb_diff(edge, interior) >= 90;
            if white_fringe || magenta_spill || green_spill {
                fringe_hits += 1;
            }
        }
    }
    if boundary_total >= 12 && fringe_hits * 100 >= boundary_total * 25 {
        let pct = fringe_hits * 100 / boundary_total;
        return Some(format!(
            "Alpha silhouette edge shows matte fringe or chroma spill on {fringe_hits}/{boundary_total} boundary pixels ({pct}%)"
        ));
    }
    None
}

// Keep output deterministic and do not follow directory redirects.
fn files(
    root: &Path,
    policy: &Policy,
    skipped_links: &mut usize,
) -> io::Result<BTreeMap<String, PathBuf>> {
    let mut stack = vec![(root.to_owned(), 0)];
    let mut paths = BTreeMap::new();
    let mut visited = 0;
    while let Some((dir, depth)) = stack.pop() {
        if depth > analyze::MAX_DEPTH {
            return Err(io::Error::other("Asset scan depth exceeded"));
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
                && (analyze::excluded_dir(&name) || policy.ignore.contains(name.as_ref()))
            {
                continue;
            }
            visited += 1;
            if visited > analyze::MAX_FILES {
                return Err(io::Error::other("Asset scan entry limit exceeded"));
            }
            if kind.is_dir() {
                stack.push((path, depth + 1))
            } else if kind.is_file()
                && path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("png"))
            {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_str()
                    .ok_or(io::Error::other("Non-UTF8 PNG path"))?
                    .replace(std::path::MAIN_SEPARATOR, "/");
                paths.insert(rel, path);
            }
        }
    }
    Ok(paths)
}

pub fn scan_assets_with_heuristics(
    root: &Path,
    strict: bool,
    heuristics: bool,
) -> Result<Value, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    if !root.is_dir() {
        return Err("Expected a game directory".into());
    }
    let mut policy = Policy::load(&root)?;
    if heuristics && !policy.profiles.contains_key(".") {
        policy.profiles.insert(
            ".".to_owned(),
            Profile {
                require_transparency: false,
                power_of_two: false,
                multiple_of: 1,
                detect_fake_transparency: None,
                detect_alpha_halo: None,
                max_colors: None,
            },
        );
    }
    let mut skipped_links = 0;
    let paths = files(&root, &policy, &mut skipped_links).map_err(|e| e.to_string())?;
    let mut findings = Vec::new();
    let mut images = Vec::new();
    let mut total = 0u64;
    let mut add = |id: u8, severity: &str, file: &str, message: &str| {
        findings.push(json!({"rule":format!("GDA-ASSET-{id:03}"),"severity":severity,"file":file,"message":message}));
    };
    for (file, path) in &paths {
        let profile = policy.profile(file);
        let img = match decode(path, policy.decode, profile, heuristics) {
            Ok(image) => image,
            Err(error) => {
                match error {
                    Failure::Invalid(message) => add(1, "error", file, &message),
                    Failure::Limit(message) => add(11, "error", file, message),
                    Failure::Animated => add(
                        12,
                        "error",
                        file,
                        "Animated PNG is outside static PNG coverage",
                    ),
                }
                continue;
            }
        };
        let (w, h) = (img.width, img.height);
        let bytes = architecture::rgba8_bytes(w, h);
        total = total.checked_add(bytes).ok_or("Texture size overflow")?;
        let visible_alpha = img.transparent + img.partial > 0;
        if let Some(limit) = policy.texture.filter(|&n| bytes > n) {
            add(
                2,
                "error",
                file,
                &format!("{bytes} RGBA8 bytes exceed {limit}"),
            );
        }
        if let Some(p) = profile {
            if p.require_transparency && !visible_alpha {
                add(
                    3,
                    "error",
                    file,
                    "Profile requires at least one non-opaque pixel",
                )
            }
            if p.fake_transparency(heuristics) && !visible_alpha {
                if let Some(rgba) = img.rgba.as_deref() {
                    if let Some(reason) = detect_fake_transparency(rgba, w, h) {
                        add(5, "warning", file, reason);
                    }
                }
            }
            if p.alpha_halo(heuristics) && visible_alpha {
                if let Some(rgba) = img.rgba.as_deref() {
                    if let Some(reason) = detect_alpha_halo(rgba, w, h) {
                        add(6, "warning", file, &reason);
                    }
                }
            }
            if (p.power_of_two && (!w.is_power_of_two() || !h.is_power_of_two()))
                || w % p.multiple_of != 0
                || h % p.multiple_of != 0
            {
                add(
                    7,
                    "warning",
                    file,
                    &format!(
                        "{w}x{h} violates profile (multiple_of={}, power_of_two={})",
                        p.multiple_of, p.power_of_two
                    ),
                )
            }
            if let Some(cap) = img.palette_exceeded {
                add(
                    8,
                    "warning",
                    file,
                    &format!("Visible RGB palette exceeds profile max_colors={cap}"),
                )
            }
        }
        if img.channel && !visible_alpha {
            add(4, "info", file, "Alpha channel is entirely opaque")
        }
        if img.transparent == bytes / 4 {
            add(9, "info", file, "All pixels are transparent")
        }
        images.push(json!({"file":file,"width":w,"height":h,"rgba8_bytes":bytes,
            "alpha_channel":img.channel,"trns":img.trns,"has_transparency":visible_alpha,
            "transparent_pixels":img.transparent,"partial_pixels":img.partial}));
    }
    if let Some(limit) = policy.total.filter(|&n| total > n) {
        add(
            10,
            "error",
            ".gdarc.json",
            &format!("{total} decoded RGBA8 bytes exceed project budget of {limit}"),
        );
    }
    let errors = findings.iter().filter(|f| f["severity"] == "error").count();
    let warnings = findings
        .iter()
        .filter(|f| f["severity"] == "warning")
        .count();
    let ok = errors == 0 && (!strict || warnings == 0);
    Ok(
        json!({"ok":ok,"strict":strict,"skipped_links":skipped_links,"png_files":paths.len(),"decoded":images.len(),
        "png_rgba8_bytes":total,"images":images,"findings":findings,"errors":errors,"warnings":warnings}),
    )
}

fn uri(path: &str) -> String {
    use std::fmt::Write;
    let mut encoded = String::new();
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
            encoded.push(b as char)
        } else {
            write!(encoded, "%{b:02X}").unwrap()
        }
    }
    encoded
}

fn sarif(report: &Value) -> Value {
    let results:Vec<_>=report["findings"].as_array().unwrap().iter().map(|f|{
        let level=if f["severity"]=="info" { "note" }else{f["severity"].as_str().unwrap()};
        json!({"ruleId":f["rule"],"level":level,"message":{"text":f["message"]},
            "locations":[{"physicalLocation":{"artifactLocation":{"uri":uri(f["file"].as_str().unwrap())}}}]})
    }).collect();
    json!({"$schema":"https://json.schemastore.org/sarif-2.1.0.json","version":"2.1.0",
        "runs":[{"tool":{"driver":{"name":"GDA","version":env!("CARGO_PKG_VERSION")}},
        "results":results,"properties":{"pngFiles":report["png_files"],"decoded":report["decoded"],"skippedLinks":report["skipped_links"],"ok":report["ok"]}}]})
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    let usage = "Usage: gda assets [ROOT] [--heuristics] [--json|--sarif] [--strict]";
    let mut root = None;
    let mut output = None;
    let mut strict = false;
    let mut heuristics = false;
    for arg in args {
        match arg.to_str() {
            Some("--help" | "-h") => {
                println!("{usage}");
                return Ok(true);
            }
            Some(mode @ ("--json" | "--sarif")) if output.is_none() => output = Some(mode),
            Some("--strict") if !strict => strict = true,
            Some("--heuristics") if !heuristics => heuristics = true,
            _ if root.is_none() && !arg.to_string_lossy().starts_with('-') => {
                root = Some(Path::new(arg))
            }
            _ => return Err(usage.into()),
        }
    }
    let target_root = root.unwrap_or(Path::new("."));
    let report = scan_assets_with_heuristics(target_root, strict, heuristics)?;
    match output {
        Some("--json") => println!("{report}"),
        Some("--sarif") => println!("{}", sarif(&report)),
        _ => {
            let rgba8 = report["png_rgba8_bytes"].as_u64().unwrap_or(0);
            println!(
                "gda assets: decoded={}/{} RGBA8={:.2} MiB ({rgba8} bytes) errors={} warnings={}",
                report["decoded"],
                report["png_files"],
                rgba8 as f64 / MIB as f64,
                report["errors"],
                report["warnings"]
            );
            if !heuristics
                && report["png_files"].as_u64().unwrap_or(0) > 0
                && Policy::load(target_root).is_ok_and(|p| p.profiles.is_empty())
            {
                println!("Hint: pass --heuristics or add .gdarc.json profiles to check fake transparency and alpha halos.");
            }
            if report["skipped_links"] != 0 {
                println!(
                    "Skipped links or reparse points: {}",
                    report["skipped_links"]
                );
            }
            for f in report["findings"].as_array().unwrap() {
                println!(
                    "  [{}] {} {}: {}",
                    f["severity"].as_str().unwrap(),
                    f["rule"].as_str().unwrap(),
                    f["file"].as_str().unwrap(),
                    f["message"].as_str().unwrap()
                );
            }
        }
    }
    Ok(report["ok"] == true)
}
