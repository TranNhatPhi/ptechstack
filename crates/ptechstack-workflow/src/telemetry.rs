use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// OpenTelemetry-compatible structured execution span stored in `.ptechstack/telemetry/traces.jsonl`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceSpan {
    pub trace_id: String,
    pub span_id: String,
    pub name: String,
    pub actor: String,
    pub status: String,
    pub duration_ms: u64,
    pub timestamp: DateTime<Utc>,
    #[serde(default)]
    pub attributes: Value,
}

/// Security & governance audit log entry stored in `.ptechstack/telemetry/audit.jsonl`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub timestamp: DateTime<Utc>,
    pub actor: String,
    pub role: String,
    pub action: String,
    pub target: String,
    pub outcome: String,
    #[serde(default)]
    pub details: String,
}

pub struct TelemetryLogger {
    root: PathBuf,
}

impl TelemetryLogger {
    pub fn new(project_root: &Path) -> Self {
        Self {
            root: project_root.to_path_buf(),
        }
    }

    pub fn telemetry_dir(&self) -> PathBuf {
        self.root.join(".ptechstack").join("telemetry")
    }

    pub fn traces_path(&self) -> PathBuf {
        self.telemetry_dir().join("traces.jsonl")
    }

    pub fn audit_path(&self) -> PathBuf {
        self.telemetry_dir().join("audit.jsonl")
    }

    pub fn record_span(
        &self,
        name: impl Into<String>,
        actor: impl Into<String>,
        status: impl Into<String>,
        duration_ms: u64,
        attributes: Value,
    ) -> std::io::Result<TraceSpan> {
        let now = Utc::now();
        let nanos = now.timestamp_nanos_opt().unwrap_or(0) as u64;
        let span = TraceSpan {
            trace_id: format!("{nanos:016x}{:016x}", duration_ms.wrapping_mul(2654435761)),
            span_id: format!("{:016x}", nanos ^ 0x517c_c1b7_2722_0a95),
            name: name.into(),
            actor: actor.into(),
            status: status.into(),
            duration_ms,
            timestamp: now,
            attributes,
        };
        append_jsonl(&self.traces_path(), &span)?;
        Ok(span)
    }

    pub fn record_audit(
        &self,
        actor: impl Into<String>,
        role: impl Into<String>,
        action: impl Into<String>,
        target: impl Into<String>,
        outcome: impl Into<String>,
        details: impl Into<String>,
    ) -> std::io::Result<AuditEntry> {
        let entry = AuditEntry {
            timestamp: Utc::now(),
            actor: actor.into(),
            role: role.into(),
            action: action.into(),
            target: target.into(),
            outcome: outcome.into(),
            details: details.into(),
        };
        append_jsonl(&self.audit_path(), &entry)?;
        Ok(entry)
    }

    pub fn read_recent_audits(&self, limit: usize) -> Vec<AuditEntry> {
        let Ok(raw) = fs::read_to_string(self.audit_path()) else {
            return Vec::new();
        };
        let mut items: Vec<AuditEntry> = raw
            .lines()
            .filter_map(|line| serde_json::from_str::<AuditEntry>(line).ok())
            .collect();
        if items.len() > limit {
            items = items.split_off(items.len() - limit);
        }
        items.reverse();
        items
    }

    pub fn read_recent_traces(&self, limit: usize) -> Vec<TraceSpan> {
        let Ok(raw) = fs::read_to_string(self.traces_path()) else {
            return Vec::new();
        };
        let mut items: Vec<TraceSpan> = raw
            .lines()
            .filter_map(|line| serde_json::from_str::<TraceSpan>(line).ok())
            .collect();
        if items.len() > limit {
            items = items.split_off(items.len() - limit);
        }
        items.reverse();
        items
    }

    /// Exports recorded traces in standard OpenTelemetry OTLP/JSON (`resourceSpans`) format,
    /// ready to POST directly to an OTel Collector (`/v1/traces`), Jaeger, or Grafana Tempo.
    pub fn export_otlp_json(&self, service_name: &str, limit: usize) -> Value {
        let spans: Vec<Value> = self
            .read_recent_traces(limit)
            .into_iter()
            .map(|s| {
                let end_ns = s.timestamp.timestamp_nanos_opt().unwrap_or(0).max(0) as u64;
                let dur_ns = s.duration_ms.saturating_mul(1_000_000);
                let start_ns = end_ns.saturating_sub(dur_ns);
                let mut attrs = vec![json!({
                    "key": "ptechstack.actor",
                    "value": { "stringValue": s.actor }
                })];
                if let Some(obj) = s.attributes.as_object() {
                    for (k, v) in obj {
                        let val_obj = if let Some(sv) = v.as_str() {
                            json!({ "stringValue": sv })
                        } else if let Some(iv) = v.as_i64() {
                            json!({ "intValue": iv.to_string() })
                        } else if let Some(bv) = v.as_bool() {
                            json!({ "boolValue": bv })
                        } else {
                            json!({ "stringValue": v.to_string() })
                        };
                        attrs.push(json!({ "key": k, "value": val_obj }));
                    }
                }
                let status_code = if s.status.eq_ignore_ascii_case("ok") { 1 } else { 2 };
                json!({
                    "traceId": s.trace_id,
                    "spanId": s.span_id,
                    "name": s.name,
                    "kind": 1,
                    "startTimeUnixNano": start_ns.to_string(),
                    "endTimeUnixNano": end_ns.to_string(),
                    "attributes": attrs,
                    "status": { "code": status_code, "message": s.status }
                })
            })
            .collect();

        json!({
            "resourceSpans": [{
                "resource": {
                    "attributes": [
                        { "key": "service.name", "value": { "stringValue": service_name } },
                        { "key": "telemetry.sdk.name", "value": { "stringValue": "ptechstack" } }
                    ]
                },
                "scopeSpans": [{
                    "scope": { "name": "ptechstack-workflow", "version": env!("CARGO_PKG_VERSION") },
                    "spans": spans
                }]
            }]
        })
    }
}

fn append_jsonl<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let line = serde_json::to_string(value)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "{line}")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::tempdir;

    #[test]
    fn records_and_reads_otel_spans_and_audit_entries() {
        let tmp = tempdir().unwrap();
        let logger = TelemetryLogger::new(tmp.path());

        logger
            .record_span("ptechstack.eval", "cli", "ok", 42, json!({"score": 95}))
            .unwrap();
        logger
            .record_audit("human", "reviewer", "approve_plan", "TASK-1", "allowed", "LGTM")
            .unwrap();

        let traces = logger.read_recent_traces(10);
        let audits = logger.read_recent_audits(10);
        assert_eq!(traces.len(), 1);
        assert_eq!(traces[0].name, "ptechstack.eval");
        assert_eq!(audits.len(), 1);
        assert_eq!(audits[0].target, "TASK-1");

        let otlp = logger.export_otlp_json("ptechstack", 10);
        let otlp_spans = otlp["resourceSpans"][0]["scopeSpans"][0]["spans"]
            .as_array()
            .unwrap();
        assert_eq!(otlp_spans.len(), 1);
        assert_eq!(otlp_spans[0]["name"], "ptechstack.eval");
    }
}
