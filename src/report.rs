use crate::walk;
use serde_json::{json, Value};
use std::{collections::BTreeSet, ffi::OsString, path::PathBuf};

const SEVERITY: [&str; 4] = ["critical", "high", "medium", "low"];
const MAX_REPORT_BYTES: u64 = 16 * 1024 * 1024;
const MAX_REPORT_FILES: usize = 64;

fn field<'a>(row: &'a Value, key: &str) -> Result<&'a str, String> {
    row[key]
        .as_str()
        .filter(|s| !s.is_empty() && s.trim() == *s && !s.chars().any(char::is_control))
        .ok_or_else(|| format!("Missing or invalid field: {key}"))
}

fn merge(reports: &[Value]) -> Result<Value, String> {
    let revision = field(
        reports
            .first()
            .ok_or("Provide at least one reviewer file")?,
        "revision",
    )?;
    let mut names = BTreeSet::new();
    let mut ids = BTreeSet::new();
    let mut reviews = Vec::new();
    let mut findings = Vec::new();
    let mut blockers = 0;
    for report in reports {
        if field(report, "revision")? != revision {
            return Err("Mixed revisions".into());
        }
        let name = field(report, "reviewer")?;
        if !names.insert(name) {
            return Err(format!("Repeated reviewer: {name}"));
        }
        let mode = field(report, "mode")?;
        if !matches!(mode, "self-review" | "independent") {
            return Err("Invalid review mode".into());
        }
        reviews.push(json!({"reviewer":name,"mode":mode,"scope":field(report,"scope")?}));
        for item in report["findings"]
            .as_array()
            .ok_or("Expected findings array")?
        {
            let id = field(item, "id")?;
            if !ids.insert(id) {
                return Err(format!("Repeated finding ID: {id}"));
            }
            let severity = field(item, "severity")?;
            if !SEVERITY.contains(&severity) {
                return Err(format!("{id}: invalid severity"));
            }
            let status = field(item, "status")?;
            if !matches!(status, "open" | "unverified" | "verified") {
                return Err(format!("{id}: invalid status"));
            }
            if status != "verified" && matches!(severity, "critical" | "high") {
                blockers += 1;
            }
            findings.push(
                json!({"id":id,"reviewer":name,"severity":severity,"status":status,
 "summary":field(item,"summary")?,"location":field(item,"location")?,
 "evidence":field(item,"evidence")?,"action":field(item,"action")?}),
            );
        }
    }
    findings.sort_by_key(|item| {
        (
            SEVERITY.iter().position(|v| item["severity"] == *v),
            item["id"].to_string(),
        )
    });
    Ok(json!({"revision":revision,"reviews":reviews,"findings":findings,"blockers":blockers}))
}

pub fn merge_paths(paths: &[PathBuf]) -> Result<Value, String> {
    if paths.len() > MAX_REPORT_FILES {
        return Err(format!("Exceeds {MAX_REPORT_FILES} report file limit"));
    }
    let mut reports = Vec::new();
    for file in paths {
        let label = file.display().to_string();
        let text = walk::read_bounded_string(file, MAX_REPORT_BYTES, &label)
            .map_err(|e| format!("{label}: {e}"))?;
        let parsed = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|e| format!("{label}: {e}"))?;
        reports.push(parsed);
    }
    merge(&reports)
}

pub fn merge_files(paths: &[String]) -> Result<Value, String> {
    let bufs: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
    merge_paths(&bufs)
}

fn parse_location(loc: &str) -> (&str, Option<u64>, Option<u64>) {
    let Some((head, last)) = loc.rsplit_once(':') else {
        return (loc, None, None);
    };
    let Ok(last_num) = last.parse::<u64>() else {
        return (loc, None, None);
    };
    if let Some((file, mid)) = head.rsplit_once(':') {
        if let Ok(line_num) = mid.parse::<u64>() {
            let line = (line_num >= 1).then_some(line_num);
            let col = (line.is_some() && last_num >= 1).then_some(last_num);
            return (file, line, col);
        }
    }
    (head, (last_num >= 1).then_some(last_num), None)
}

fn encode_sarif_uri(path: &str) -> String {
    use std::fmt::Write;
    let normalized = path.replace('\\', "/");
    let mut encoded = String::with_capacity(normalized.len());
    for b in normalized.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
            encoded.push(b as char);
        } else {
            write!(encoded, "%{b:02X}").unwrap();
        }
    }
    encoded
}

fn to_sarif(report: &Value) -> Value {
    let results: Vec<Value> = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["status"] != "verified")
        .map(|item| {
            let level = match item["severity"].as_str().unwrap_or("low") {
                "critical" | "high" => "error",
                "medium" => "warning",
                _ => "note",
            };
            let loc = item["location"].as_str().unwrap_or("");
            let (raw_uri, line, col) = parse_location(loc);
            let uri = encode_sarif_uri(raw_uri);
            let mut physical = json!({ "artifactLocation": { "uri": uri } });
            if let Some(start_line) = line {
                let mut region = json!({ "startLine": start_line });
                if let Some(start_col) = col {
                    region["startColumn"] = json!(start_col);
                }
                physical["region"] = region;
            }
            json!({
                "ruleId": item["id"],
                "level": level,
                "message": {
                    "text": format!(
                        "[{}] {} (status: {}, reviewer: {}, evidence: {}, action: {})",
                        item["severity"].as_str().unwrap_or(""),
                        item["summary"].as_str().unwrap_or(""),
                        item["status"].as_str().unwrap_or(""),
                        item["reviewer"].as_str().unwrap_or(""),
                        item["evidence"].as_str().unwrap_or(""),
                        item["action"].as_str().unwrap_or("")
                    )
                },
                "locations": [{ "physicalLocation": physical }]
            })
        })
        .collect();
    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "GDA",
                    "version": env!("CARGO_PKG_VERSION"),
                    "informationUri": "https://sebakine.github.io/2d-gamedev-architect-skill/"
                }
            },
            "results": results
        }]
    })
}

fn escape_md_table(s: &str) -> String {
    s.replace('|', "\\|")
        .replace('`', "\\`")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_md_inline(s: &str) -> String {
    s.replace('`', "\\`")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn print_report(report: &Value) {
    println!(
        "# GDA review\n\n- **Revision:** `{}`\n- **Unresolved critical/high:** `{}`\n\n## Coverage\n\n| Reviewer | Mode | Scope |\n|---|---|---|",
        escape_md_inline(report["revision"].as_str().unwrap()),
        report["blockers"]
    );
    for row in report["reviews"].as_array().unwrap() {
        println!(
            "| {} | {} | {} |",
            escape_md_table(row["reviewer"].as_str().unwrap()),
            escape_md_table(row["mode"].as_str().unwrap()),
            escape_md_table(row["scope"].as_str().unwrap())
        );
    }
    println!("\n## Findings\n");
    for item in report["findings"].as_array().unwrap() {
        println!(
            "### {} (`{}` · `{}`)\n",
            escape_md_inline(item["id"].as_str().unwrap()),
            escape_md_inline(item["severity"].as_str().unwrap()),
            escape_md_inline(item["status"].as_str().unwrap())
        );
        for label in ["reviewer", "summary", "location", "evidence", "action"] {
            println!(
                "- **{label}:** {}",
                escape_md_inline(item[label].as_str().unwrap())
            );
        }
        println!();
    }
    println!("Coverage and retest evidence require human review. This report does not authorize publication.");
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    let mut machine = false;
    let mut sarif = false;
    let mut files = Vec::new();
    for arg in args {
        match arg.to_str() {
            Some("-h" | "--help") => {
                println!("Usage: gda report FILE.json [MORE.json ...] [--json|--sarif]");
                return Ok(true);
            }
            Some("--json") => machine = true,
            Some("--sarif") => sarif = true,
            Some(s) if s.starts_with('-') => {
                return Err("Usage: gda report FILE.json [MORE.json ...] [--json|--sarif]".into())
            }
            _ => files.push(arg.to_string_lossy().into_owned()),
        }
    }
    if machine && sarif {
        return Err("Choose one output format (--json or --sarif)".into());
    }
    let report = merge_files(&files)?;
    if sarif {
        println!("{}", to_sarif(&report));
    } else if machine {
        println!("{report}")
    } else {
        print_report(&report)
    }
    Ok(report["blockers"] == 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn finding(id: &str, severity: &str, status: &str) -> Value {
        json!({"id":id,"severity":severity,"status":status,"summary":"s","location":"a:1","evidence":"e","action":"f"})
    }
    #[test]
    fn gate_and_order() {
        let qa = json!({"revision":"r1","reviewer":"qa","mode":"independent","scope":"tests","findings":[finding("LOW-1","low","open")]});
        let gp = json!({"revision":"r1","reviewer":"gameplay","mode":"self-review","scope":"code","findings":[finding("CRIT-1","critical","open")]});
        let merged = merge(&[qa, gp]).unwrap();
        assert_eq!(merged["blockers"], 1);
        assert_eq!(merged["findings"][0]["id"], "CRIT-1");
        let sarif = to_sarif(&merged);
        assert_eq!(sarif["version"], "2.1.0");
        assert_eq!(sarif["runs"][0]["results"][0]["level"], "error");
    }
    #[test]
    fn rejects_conflicts() {
        let one = json!({"revision":"r1","reviewer":"qa","mode":"independent","scope":"s","findings":[finding("F1","high","open")]});
        let two =
            json!({"revision":"r2","reviewer":"gp","mode":"independent","scope":"s","findings":[]});
        assert!(merge(&[one.clone(), two]).is_err());
        assert!(merge(&[one.clone(), one]).is_err());
    }
    #[test]
    fn encodes_sarif_uris_with_spaces_and_unicode() {
        let item = json!({"id":"QA-1","severity":"high","status":"open","summary":"s","location":"My Game\\café.gd:12","evidence":"e","action":"f"});
        let report = json!({"revision":"r1","reviewer":"qa","mode":"independent","scope":"s","findings":[item]});
        let merged = merge(&[report]).unwrap();
        let sarif = to_sarif(&merged);
        let loc = &sarif["runs"][0]["results"][0]["locations"][0]["physicalLocation"];
        assert_eq!(loc["artifactLocation"]["uri"], "My%20Game/caf%C3%A9.gd");
        assert_eq!(loc["region"]["startLine"], 12);
    }
}
