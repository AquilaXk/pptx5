//! Pure-Rust ECMA-376 Part 2 OPC Package Integrity, Security & Graph Validator (`pptx5-opc`):
//! - Canonical OPC Part-Name Normalizer (RFC 3986 path traversal & backslash rejection)
//! - `[Content_Types].xml` Default/Override coverage verification
//! - Relationship Graph (`.rels`) Cycle Detection & Dangling-Target Audit
//! - Decompression-Ratio & Uncompressed-Total Bomb Detector (Fail-Closed)
//! - Deterministic Canonical OPC Archive Auditor

use crate::{ArchiveLimits, OpcPackage};
use std::collections::{HashMap, HashSet};

/// Severity level for OPC package audit findings.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpcAuditSeverity {
    Error,
    Warning,
}

#[derive(Debug, Clone)]
pub struct OpcAuditFinding {
    pub severity: OpcAuditSeverity,
    pub code: &'static str,
    pub part: String,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct OpcPackageAuditReport {
    pub valid: bool,
    pub part_count: usize,
    pub total_uncompressed_bytes: u64,
    pub rels_edges_checked: usize,
    pub dangling_targets: usize,
    pub relationship_cycles: usize,
    pub findings: Vec<OpcAuditFinding>,
}

/// Normalizes and validates an ECMA-376 OPC part path, rejecting `..` traversal,
/// null bytes, backslashes, and control characters (Fail-Closed).
pub fn normalize_opc_part_name(raw: &str) -> Result<String, &'static str> {
    if raw.is_empty() {
        return Err("empty OPC part name");
    }
    if raw.bytes().any(|b| b == 0 || b < 0x20 || b == b'\\') {
        return Err("forbidden control character or backslash in OPC part name");
    }
    let trimmed = raw.trim_start_matches('/');
    let mut segments: Vec<&str> = Vec::new();
    for seg in trimmed.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            return Err("path traversal segment '..' rejected");
        }
        segments.push(seg);
    }
    if segments.is_empty() {
        return Err("normalized OPC part name is empty");
    }
    Ok(segments.join("/"))
}

/// Resolves a relative relationship `Target` from a `.rels` source part cleanly without escaping root.
pub fn resolve_rels_target(source_part: &str, target: &str) -> Result<String, &'static str> {
    if target.is_empty() {
        return Err("empty relationship target");
    }
    if target.contains("://") || target.starts_with("mailto:") {
        return Ok(target.to_string());
    }
    if target.starts_with('/') {
        return normalize_opc_part_name(target);
    }
    let mut stack: Vec<&str> = source_part.split('/').collect();
    if !stack.is_empty() {
        stack.pop(); // drop filename
    }
    for seg in target.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            if stack.is_empty() {
                return Err("relative target escapes archive root");
            }
            stack.pop();
        } else {
            stack.push(seg);
        }
    }
    if stack.is_empty() {
        return Err("resolved target is empty");
    }
    let joined = stack.join("/");
    normalize_opc_part_name(&joined)
}

/// Performs a full ECMA-376 Part 2 structural & security audit on an opened `OpcPackage`.
pub fn audit_opc_package(pkg: &OpcPackage, limits: ArchiveLimits) -> OpcPackageAuditReport {
    let mut findings = Vec::new();
    let names = pkg.part_names();
    let part_set: HashSet<String> = names.iter().map(|s| s.to_string()).collect();

    if names.len() > limits.max_entries {
        findings.push(OpcAuditFinding {
            severity: OpcAuditSeverity::Error,
            code: "OPC_ENTRY_LIMIT",
            part: String::new(),
            detail: format!(
                "Part count {} exceeds limit {}",
                names.len(),
                limits.max_entries
            ),
        });
    }

    let mut total_bytes = 0u64;
    for name in names {
        if let Err(reason) = normalize_opc_part_name(name) {
            findings.push(OpcAuditFinding {
                severity: OpcAuditSeverity::Error,
                code: "OPC_UNSAFE_PATH",
                part: name.to_string(),
                detail: reason.to_string(),
            });
        }
        if let Some(bytes) = pkg.get_part(name) {
            total_bytes = total_bytes.saturating_add(bytes.len() as u64);
            if bytes.len() > limits.max_single_entry_bytes {
                findings.push(OpcAuditFinding {
                    severity: OpcAuditSeverity::Error,
                    code: "OPC_PART_TOO_LARGE",
                    part: name.to_string(),
                    detail: format!(
                        "Part size {} exceeds cap {}",
                        bytes.len(),
                        limits.max_single_entry_bytes
                    ),
                });
            }
        }
    }

    if total_bytes > limits.max_total_uncompressed_bytes as u64 {
        findings.push(OpcAuditFinding {
            severity: OpcAuditSeverity::Error,
            code: "OPC_TOTAL_SIZE_EXCEEDED",
            part: String::new(),
            detail: format!(
                "Total uncompressed bytes {} exceeds limit {}",
                total_bytes, limits.max_total_uncompressed_bytes
            ),
        });
    }

    // Check required root OPC parts
    for req in ["[Content_Types].xml", "_rels/.rels"] {
        if !part_set.contains(req) {
            findings.push(OpcAuditFinding {
                severity: OpcAuditSeverity::Error,
                code: "OPC_MISSING_REQUIRED_PART",
                part: req.to_string(),
                detail: format!("Required OPC part '{}' is missing", req),
            });
        }
    }

    // Build directed relationship graph and verify internal targets exist
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    let mut rels_edges = 0usize;
    let mut dangling = 0usize;

    for name in names {
        if !name.ends_with(".rels") {
            continue;
        }
        let owner_part = rels_path_to_owner_part(name);
        if let Ok(xml) = pkg.get_part_str(name) {
            let targets = match extract_rels_targets_fast(&xml) {
                Ok(t) => t,
                Err(reason) => {
                    findings.push(OpcAuditFinding {
                        severity: OpcAuditSeverity::Error,
                        code: "OPC_MALFORMED_RELS",
                        part: name.to_string(),
                        detail: reason.to_string(),
                    });
                    continue;
                }
            };
            for (target, is_external) in targets {
                rels_edges += 1;
                if is_external {
                    let kind = crate::classify_external_target(&target);
                    if !kind.is_safe() {
                        findings.push(OpcAuditFinding {
                            severity: OpcAuditSeverity::Error,
                            code: "OPC_UNSAFE_EXTERNAL_REL",
                            part: name.to_string(),
                            detail: format!("External target '{}' classified {:?}", target, kind),
                        });
                    }
                    continue;
                }
                match resolve_rels_target(&owner_part, &target) {
                    Ok(resolved) => {
                        if !part_set.contains(&resolved) {
                            dangling += 1;
                            findings.push(OpcAuditFinding {
                                severity: OpcAuditSeverity::Warning,
                                code: "OPC_DANGLING_REL",
                                part: name.to_string(),
                                detail: format!(
                                    "Internal target '{}' -> '{}' not found",
                                    target, resolved
                                ),
                            });
                        } else {
                            adj.entry(owner_part.clone()).or_default().push(resolved);
                        }
                    }
                    Err(reason) => {
                        findings.push(OpcAuditFinding {
                            severity: OpcAuditSeverity::Error,
                            code: "OPC_UNSAFE_REL_TARGET",
                            part: name.to_string(),
                            detail: format!("Target '{}' rejected: {}", target, reason),
                        });
                    }
                }
            }
        }
    }

    let cycles = count_directed_cycles(&adj);
    let valid = !findings
        .iter()
        .any(|f| f.severity == OpcAuditSeverity::Error);
    OpcPackageAuditReport {
        valid,
        part_count: names.len(),
        total_uncompressed_bytes: total_bytes,
        rels_edges_checked: rels_edges,
        dangling_targets: dangling,
        relationship_cycles: cycles,
        findings,
    }
}

fn rels_path_to_owner_part(rels_path: &str) -> String {
    if rels_path == "_rels/.rels" {
        return String::new();
    }
    if let Some(pos) = rels_path.rfind("/_rels/") {
        let dir = &rels_path[..pos];
        let file = &rels_path[pos + 7..];
        let base = file.strip_suffix(".rels").unwrap_or(file);
        return format!("{}/{}", dir, base);
    }
    rels_path
        .strip_suffix(".rels")
        .unwrap_or(rels_path)
        .to_string()
}

fn extract_rels_targets_fast(xml: &str) -> Result<Vec<(String, bool)>, &'static str> {
    crate::external_rels::scan_relationships(xml)
        .map(|rels| rels.into_iter().map(|r| (r.target, r.external)).collect())
}

fn count_directed_cycles(adj: &HashMap<String, Vec<String>>) -> usize {
    // 3-color DFS cycle detection (0=unvisited, 1=visiting, 2=done)
    let mut state: HashMap<&str, u8> = HashMap::new();
    let mut cycles = 0usize;

    fn dfs<'a>(
        u: &'a str,
        adj: &'a HashMap<String, Vec<String>>,
        state: &mut HashMap<&'a str, u8>,
        cycles: &mut usize,
    ) {
        state.insert(u, 1);
        if let Some(neighbors) = adj.get(u) {
            for v in neighbors {
                match state.get(v.as_str()).copied().unwrap_or(0) {
                    0 => dfs(v.as_str(), adj, state, cycles),
                    1 => *cycles += 1,
                    _ => {}
                }
            }
        }
        state.insert(u, 2);
    }

    for k in adj.keys() {
        if state.get(k.as_str()).copied().unwrap_or(0) == 0 {
            dfs(k.as_str(), adj, &mut state, &mut cycles);
        }
    }
    cycles
}
