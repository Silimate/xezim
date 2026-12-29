//! UCIS 1.0 XML interchange export for the existing coverage JSON database.
//!
//! The simulator writes its native JSON first in memory.  This module turns
//! that database into the XML Interchange Format defined by Accellera UCIS
//! 1.0, chapter 9.  Keeping the conversion here means no XML work is added to
//! coverage sampling and the JSON format remains backward compatible.
//!
//! The exporter currently covers statements, branches, condition/expression
//! terms, FSM states/transitions and assertions.  Toggle rows without a
//! declaration source are skipped rather than assigned a fabricated source
//! id.  The native covergroup schema does not yet retain all declaration
//! metadata and bin definitions required by `CGINSTANCE`, so covergroups are
//! deliberately left for a follow-up rather than emitted as lossy XML.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::time::{SystemTime, UNIX_EPOCH};

/// Convert one native coverage JSON database to UCIS 1.0 XML.
pub fn coverage_json_to_xml(json: &str, test_name: &str) -> Result<String, serde_json::Error> {
    let root: Value = serde_json::from_str(json)?;
    Ok(render(&root, test_name))
}

/// silimate: `text` as XML character data or an attribute value; what XML 1.0 forbids becomes U+FFFD.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            // XML 1.0 permits tab/LF/CR and U+0020..U+D7FF, U+E000..U+FFFD,
            // and the supplementary planes.  JSON can contain other controls.
            c if (c >= '\u{20}' && c != '\u{fffe}' && c != '\u{ffff}')
                || matches!(c, '\t' | '\n' | '\r') =>
            {
                out.push(c)
            }
            _ => out.push('\u{fffd}'),
        }
    }
    out
}

struct Xml {
    out: String,
    depth: usize,
}

impl Xml {
    fn new() -> Self {
        Self {
            out: "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n".to_string(),
            depth: 0,
        }
    }

    fn attrs(&mut self, attrs: &[(&str, String)]) {
        for (name, value) in attrs {
            self.out.push(' ');
            self.out.push_str(name);
            self.out.push_str("=\"");
            self.out.push_str(&escape(value));
            self.out.push('"');
        }
    }

    fn open(&mut self, tag: &str, attrs: &[(&str, String)]) {
        self.out.push_str(&"  ".repeat(self.depth));
        self.out.push('<');
        self.out.push_str(tag);
        self.attrs(attrs);
        self.out.push_str(">\n");
        self.depth += 1;
    }

    fn empty(&mut self, tag: &str, attrs: &[(&str, String)]) {
        self.out.push_str(&"  ".repeat(self.depth));
        self.out.push('<');
        self.out.push_str(tag);
        self.attrs(attrs);
        self.out.push_str("/>\n");
    }

    fn close(&mut self, tag: &str) {
        self.depth -= 1;
        self.out.push_str(&"  ".repeat(self.depth));
        self.out.push_str("</");
        self.out.push_str(tag);
        self.out.push_str(">\n");
    }

    fn text(&mut self, tag: &str, text: &str) {
        self.out.push_str(&"  ".repeat(self.depth));
        self.out.push('<');
        self.out.push_str(tag);
        self.out.push('>');
        self.out.push_str(&escape(text));
        self.out.push_str("</");
        self.out.push_str(tag);
        self.out.push_str(">\n");
    }
}

fn s(value: impl ToString) -> String {
    value.to_string()
}

fn string<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn number(value: &Value, key: &str) -> u64 {
    value.get(key).and_then(Value::as_u64).unwrap_or(0)
}

/// silimate: the native rows have no `start`; they are one per source construct in source order, so
/// the row's index tells those of one line apart.
fn row_start(row: &Value, index: usize) -> u64 {
    row.get("start")
        .and_then(Value::as_u64)
        .unwrap_or(index as u64)
}

/// silimate: `key`'s string, or `other`'s in a native row that names it so.
fn either<'a>(value: &'a Value, key: &str, other: &str) -> &'a str {
    match string(value, key) {
        "" => string(value, other),
        text => text,
    }
}

/// silimate: a row that constant conditions rule out is an excluded bin.
fn bin_attrs(rows: &[&Value]) -> Vec<(&'static str, String)> {
    match rows
        .iter()
        .map(|row| string(row, "excluded"))
        .find(|r| !r.is_empty())
    {
        Some(reason) => vec![
            ("excluded", "true".to_string()),
            ("excludedReason", reason.to_string()),
        ],
        None => Vec::new(),
    }
}

/// silimate: the array at `key`, or an empty one.
fn array<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

/// silimate: every `file` named anywhere under `value`.
fn collect_files(value: &Value, files: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            if let Some(file) = map.get("file").and_then(Value::as_str) {
                files.insert(file.to_string());
            }
            for child in map.values() {
                collect_files(child, files);
            }
        }
        Value::Array(items) => {
            for child in items {
                collect_files(child, files);
            }
        }
        _ => {}
    }
}

/// silimate: the `id` element that places an item in a source file.
fn source_id(xml: &mut Xml, files: &BTreeMap<String, u32>, file: &str, line: u64, inline: u64) {
    xml.empty(
        "id",
        &[
            ("file", s(files.get(file).copied().unwrap_or(1))),
            ("line", s(line.max(1))),
            ("inlineCount", s(inline.max(1))),
        ],
    );
}

/// silimate: where a scope is declared, or its first item when the JSON has no declaration.
fn scope_anchor(scope: &Value) -> Option<(String, u64)> {
    if let (Some(file), Some(line)) = (
        scope.get("file").and_then(Value::as_str),
        scope.get("line").and_then(Value::as_u64),
    ) {
        return Some((file.to_string(), line.max(1)));
    }
    // Compatibility with older native JSON, which has no scope declaration.
    let mut best: Option<(String, u64)> = None;
    fn visit(value: &Value, best: &mut Option<(String, u64)>) {
        match value {
            Value::Object(map) => {
                if let (Some(file), Some(line)) = (
                    map.get("file").and_then(Value::as_str),
                    map.get("line").and_then(Value::as_u64),
                ) {
                    let candidate = (file.to_string(), line.max(1));
                    if best.as_ref().is_none_or(|old| candidate < *old) {
                        *best = Some(candidate);
                    }
                }
                for child in map.values() {
                    visit(child, best);
                }
            }
            Value::Array(items) => {
                for child in items {
                    visit(child, best);
                }
            }
            _ => {}
        }
    }
    visit(scope, &mut best);
    best
}

/// silimate: the current UTC time as (date and time, date, time) in ISO 8601.
fn utc_now() -> (String, String, String) {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = (seconds / 86_400) as i64;
    let day_seconds = seconds % 86_400;
    // Howard Hinnant's civil_from_days, with the Unix epoch as day zero.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += if month <= 2 { 1 } else { 0 };
    let date = format!("{year:04}-{month:02}-{day:02}");
    let time = format!(
        "{:02}:{:02}:{:02}",
        day_seconds / 3600,
        (day_seconds / 60) % 60,
        day_seconds % 60
    );
    (format!("{date}T{time}Z"), date, time)
}

/// silimate: the UCIS 1.0 document for the native coverage JSON `root`. The source files come first,
/// with ids that the items refer to. One history node describes the run, and its status is true when no
/// assertion failed. One `instanceCoverages` per scope follows, keyed by the scope's index, then one per
/// instance with assertions, keyed after them. An empty database gets a placeholder instance, since the
/// schema requires one.
fn render(root: &Value, test_name: &str) -> String {
    let mut xml = Xml::new();
    let (written, _, _) = utc_now();
    xml.open(
        "UCIS",
        &[
            ("xmlns", "UCIS".to_string()),
            ("ucisVersion", "1.0".to_string()),
            ("writtenBy", "xezim".to_string()),
            ("writtenTime", written.clone()),
        ],
    );

    let mut file_set = BTreeSet::new();
    collect_files(root, &mut file_set);
    if file_set.is_empty() {
        file_set.insert("<unknown>".to_string());
    }
    let files: BTreeMap<String, u32> = file_set
        .into_iter()
        .enumerate()
        .map(|(index, file)| (file, index as u32 + 1))
        .collect();
    for (file, id) in &files {
        xml.empty("sourceFiles", &[("id", s(id)), ("fileName", file.clone())]);
    }

    let command = std::env::args().collect::<Vec<_>>().join(" ");
    let cwd = std::env::current_dir()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "unknown".to_string());
    // The database records how the run ended (`test_status` is false after a
    // `$fatal` or `$stop`). A database written before that field existed has
    // no verdict, and the assertion counts are the only signal it carries, so
    // they stay the fallback rather than a second opinion that could disagree
    // with the run's own status.
    let test_status = root
        .get("test_status")
        .and_then(Value::as_bool)
        .unwrap_or_else(|| number(root, "assertion_fail_total") == 0);
    xml.empty(
        "historyNodes",
        &[
            ("historyNodeId", "1".to_string()),
            ("logicalName", test_name.to_string()),
            ("physicalName", test_name.to_string()),
            ("kind", "UCIS_HISTORYNODE_TEST".to_string()),
            ("testStatus", s(test_status)),
            ("runCwd", cwd),
            ("cmd", command.clone()),
            ("args", command),
            ("userName", user),
            ("toolCategory", "simulation".to_string()),
            ("ucisVersion", "1.0".to_string()),
            ("vendorId", "aionhw".to_string()),
            ("vendorTool", "xezim".to_string()),
            ("vendorToolVersion", env!("CARGO_PKG_VERSION").to_string()),
            ("date", written),
        ],
    );

    let code = root.get("code_coverage").unwrap_or(&Value::Null);
    let assertions = array(root, "assertions");
    let scopes = array(code, "scopes");
    if scopes.is_empty() && assertions.is_empty() {
        let file = files
            .keys()
            .next()
            .map(String::as_str)
            .unwrap_or("<unknown>");
        xml.open(
            "instanceCoverages",
            &[("name", test_name.to_string()), ("key", "0".to_string())],
        );
        source_id(&mut xml, &files, file, 1, 1);
        xml.close("instanceCoverages");
    }
    for (scope_index, scope) in scopes.iter().enumerate() {
        let name = string(scope, "scope");
        let (file, line) = scope_anchor(scope)
            .or_else(|| files.keys().next().map(|file| (file.clone(), 1)))
            .unwrap_or_else(|| ("<unknown>".to_string(), 1));
        xml.open(
            "instanceCoverages",
            &[
                ("name", name.to_string()),
                ("key", s(scope_index)),
                ("moduleName", string(scope, "design_unit").to_string()),
            ],
        );
        source_id(&mut xml, &files, &file, line, 1);
        // ToggleRow currently has no declaration source.  Do not invent a
        // UCIS TOGGLE_OBJECT id; retain those counts in the native JSON until
        // the report carries the declaration location.
        render_statements(&mut xml, &files, array(scope, "statements"));
        render_conditions(&mut xml, &files, array(scope, "conditions"), "cond", ":8:");
        render_conditions(&mut xml, &files, array(scope, "expressions"), "expr", ":7:");
        render_branches(&mut xml, &files, array(scope, "branches"));
        render_fsms(&mut xml, array(scope, "fsms"));
        xml.close("instanceCoverages");
    }
    render_assertion_instances(&mut xml, &files, assertions, scopes.len());
    xml.close("UCIS");
    xml.out
}

/// silimate: rows with the same file, line, start and kind are one `statement`, their counts added.
/// Its `:5:` (statement) bin is `#stmt#<file id>#<line>#<item>#`; items number a line's statements.
fn render_statements(xml: &mut Xml, files: &BTreeMap<String, u32>, rows: &[Value]) {
    let mut groups: BTreeMap<(String, u64, u64, String), (u64, Vec<(&str, String)>)> =
        BTreeMap::new();
    for (index, row) in rows.iter().enumerate() {
        let key = (
            string(row, "file").to_string(),
            number(row, "line"),
            row_start(row, index),
            string(row, "kind").to_string(),
        );
        let group = groups.entry(key).or_default();
        group.0 += number(row, "count");
        group.1 = bin_attrs(&[row]);
    }
    if groups.is_empty() {
        return;
    }
    xml.open("blockCoverage", &[]);
    let mut inline: BTreeMap<(String, u64), u64> = BTreeMap::new();
    for ((file, line, _start, _kind), (count, attrs)) in groups {
        let inline_count = inline.entry((file.clone(), line)).or_default();
        *inline_count += 1;
        xml.open("statement", &[]);
        source_id(xml, files, &file, line, *inline_count);
        xml.open("bin", &attrs);
        xml.empty(
            "contents",
            &[
                (
                    "nameComponent",
                    format!(
                        "#stmt#{}#{}#{}#",
                        files.get(&file).copied().unwrap_or(1),
                        line.max(1),
                        *inline_count
                    ),
                ),
                ("typeComponent", ":5:".to_string()),
                ("coverageCount", s(count)),
            ],
        );
        xml.close("bin");
        xml.close("statement");
    }
    xml.close("blockCoverage");
}

/// silimate: one UCIS `statement` per branch construct, with a `:6:` (branch) bin per arm. A bin is
/// named `#true|default#<file id>#<line>#<arm>#`, or `all_false_bin` if the arm isn't in the source.
fn render_branches(xml: &mut Xml, files: &BTreeMap<String, u32>, rows: &[Value]) {
    let mut groups: BTreeMap<(String, u64, u64, String), Vec<&Value>> = BTreeMap::new();
    for (index, row) in rows.iter().enumerate() {
        groups
            .entry((
                string(row, "file").to_string(),
                number(row, "line"),
                row_start(row, index),
                string(row, "kind").to_string(),
            ))
            .or_default()
            .push(row);
    }
    if groups.is_empty() {
        return;
    }
    xml.open("branchCoverage", &[]);
    let mut statement_inline: BTreeMap<(String, u64), u64> = BTreeMap::new();
    for ((file, line, _start, kind), group) in groups {
        let inline_count = statement_inline.entry((file.clone(), line)).or_default();
        *inline_count += 1;
        xml.open("statement", &[("statementType", kind)]);
        source_id(xml, files, &file, line, *inline_count);
        let mut arm = 0;
        for row in group {
            for counts in array(row, "arms") {
                arm += 1;
                xml.open("branch", &[]);
                let arm_line = number(counts, "line");
                source_id(
                    xml,
                    files,
                    &file,
                    if arm_line == 0 { line } else { arm_line },
                    arm,
                );
                let arm_kind = string(counts, "arm");
                let arm_name = if matches!(arm_kind, "else (implicit)" | "default (implicit)") {
                    "all_false_bin".to_string()
                } else {
                    let token = if matches!(arm_kind, "else" | "default") {
                        "default"
                    } else {
                        "true"
                    };
                    format!(
                        "#{token}#{}#{}#{arm}#",
                        files.get(&file).copied().unwrap_or(1),
                        arm_line.max(1)
                    )
                };
                xml.open("branchBin", &bin_attrs(&[counts, row]));
                xml.empty(
                    "contents",
                    &[
                        ("nameComponent", arm_name),
                        ("typeComponent", ":6:".to_string()),
                        ("coverageCount", s(number(counts, "count"))),
                    ],
                );
                xml.close("branchBin");
                xml.close("branch");
            }
        }
        xml.close("statement");
    }
    xml.close("branchCoverage");
}

/// silimate: one `expr` per file, line, start and kind, named `#<scope_kind>#<file id>#<line>#<item>#`,
/// where items number a line's expressions. `scope_kind` and `type_component` are `cond` and `:8:` for
/// conditions, `expr` and `:7:` for expressions. The bin `term<index>.<value>` counts how often that
/// term had that value.
fn render_conditions(
    xml: &mut Xml,
    files: &BTreeMap<String, u32>,
    rows: &[Value],
    scope_kind: &str,
    type_component: &str,
) {
    let mut groups: BTreeMap<(String, u64, u64, String), &Value> = BTreeMap::new();
    for (index, row) in rows.iter().enumerate() {
        groups.insert(
            (
                string(row, "file").to_string(),
                number(row, "line"),
                row_start(row, index),
                string(row, "kind").to_string(),
            ),
            row,
        );
    }
    if groups.is_empty() {
        return;
    }
    xml.open(
        "conditionCoverage",
        &[("metricMode", "BITWISE_FLAT".to_string())],
    );
    let mut inline: BTreeMap<(String, u64), u64> = BTreeMap::new();
    for (expr_index, ((file, line, start, kind), row)) in groups.into_iter().enumerate() {
        let item = inline.entry((file.clone(), line)).or_default();
        *item += 1;
        let source_text = string(row, "text");
        let source_text = if source_text.is_empty() {
            kind.as_str()
        } else {
            source_text
        };
        xml.open(
            "expr",
            &[
                (
                    "name",
                    format!(
                        "#{scope_kind}#{}#{}#{}#",
                        files.get(&file).copied().unwrap_or(1),
                        line.max(1),
                        *item
                    ),
                ),
                ("key", s(expr_index)),
                ("exprString", source_text.to_string()),
                ("index", s(start)),
                ("width", "1".to_string()),
                ("statementType", kind),
            ],
        );
        source_id(xml, files, &file, line, *item);
        // silimate: a native item has the two rows of each of its terms; a row without terms is one
        // condition with its true and false counts.
        let terms = array(row, "terms");
        let mut bins = Vec::new();
        if terms.is_empty() {
            xml.text("subExpr", &format!("term{start}"));
            for outcome in ["false", "true"] {
                bins.push((format!("term{start}.{outcome}"), number(row, outcome)));
            }
        }
        for (index, term) in terms.iter().enumerate() {
            xml.text("subExpr", string(term, "term"));
            for (value, hits) in array(term, "hits").iter().enumerate() {
                bins.push((
                    format!("term{index}.{value}"),
                    hits.as_u64().unwrap_or_default(),
                ));
            }
        }
        for (name, count) in bins {
            xml.open("bin", &[]);
            xml.empty(
                "contents",
                &[
                    ("nameComponent", name),
                    ("typeComponent", type_component.to_string()),
                    ("coverageCount", s(count)),
                ],
            );
            xml.close("bin");
        }
        xml.close("expr");
    }
    xml.close("conditionCoverage");
}

/// silimate: one `fsm` per state variable. Its `:11:` (FSM) bins are named by the state, or
/// `<from>-><to>` for a transition.
fn render_fsms(xml: &mut Xml, rows: &[Value]) {
    if rows.is_empty() {
        return;
    }
    xml.open("fsmCoverage", &[]);
    for row in rows {
        // silimate: a native FSM is named by its `variable` and its states by `name`, and has no width.
        let mut attrs = vec![
            ("name", either(row, "fsm", "variable").to_string()),
            ("type", "REG".to_string()),
        ];
        if row.get("width").is_some() {
            attrs.push(("width", s(number(row, "width").max(1))));
        }
        xml.open("fsm", &attrs);
        for state in array(row, "states") {
            let name = either(state, "state", "name");
            xml.open(
                "state",
                &[
                    ("stateName", name.to_string()),
                    ("stateValue", s(number(state, "value"))),
                ],
            );
            xml.open("stateBin", &[]);
            xml.empty(
                "contents",
                &[
                    ("nameComponent", name.to_string()),
                    ("typeComponent", ":11:".to_string()),
                    ("coverageCount", s(number(state, "count"))),
                ],
            );
            xml.close("stateBin");
            xml.close("state");
        }
        for transition in array(row, "transitions") {
            xml.open("stateTransition", &[]);
            xml.text("state", string(transition, "from"));
            xml.text("state", string(transition, "to"));
            xml.open("transitionBin", &[]);
            xml.empty(
                "contents",
                &[
                    (
                        "nameComponent",
                        format!(
                            "{}->{}",
                            string(transition, "from"),
                            string(transition, "to")
                        ),
                    ),
                    ("typeComponent", ":11:".to_string()),
                    ("coverageCount", s(number(transition, "count"))),
                ],
            );
            xml.close("transitionBin");
            xml.close("stateTransition");
        }
        xml.close("fsm");
    }
    xml.close("fsmCoverage");
}

/// silimate: one `instanceCoverages` per assertion, numbered from `key_offset`, with a bin each for
/// passes (`:10:`), failures (`:2:`) and attempts (`:17:`, their sum).
fn render_assertion_instances(
    xml: &mut Xml,
    files: &BTreeMap<String, u32>,
    rows: &[Value],
    key_offset: usize,
) {
    for (index, row) in rows.iter().enumerate() {
        let file = string(row, "file");
        let line = number(row, "line");
        let name = if string(row, "name").is_empty() {
            format!("assertion#{index}")
        } else {
            string(row, "name").to_string()
        };
        xml.open(
            "instanceCoverages",
            &[("name", name.clone()), ("key", s(key_offset + index))],
        );
        source_id(xml, files, file, line, 1);
        xml.open("assertionCoverage", &[]);
        xml.open(
            "assertion",
            &[
                ("name", name.clone()),
                ("assertionKind", string(row, "kind").to_string()),
            ],
        );
        for (tag, key, type_component) in [("passBin", "pass", ":10:"), ("failBin", "fail", ":2:")]
        {
            xml.open(tag, &[]);
            xml.empty(
                "contents",
                &[
                    ("nameComponent", format!("{key}bin")),
                    ("typeComponent", type_component.to_string()),
                    ("coverageCount", s(number(row, key))),
                ],
            );
            xml.close(tag);
        }
        let attempts = number(row, "pass") + number(row, "fail");
        xml.open("attemptBin", &[]);
        xml.empty(
            "contents",
            &[
                ("nameComponent", "attemptbin".to_string()),
                ("typeComponent", ":17:".to_string()),
                ("coverageCount", s(attempts)),
            ],
        );
        xml.close("attemptBin");
        xml.close("assertion");
        xml.close("assertionCoverage");
        xml.close("instanceCoverages");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_ucis_structure_counts_and_escaping() {
        let json = r##"{
          "assertions": [{"name":"a&b","file":"a&b.sv","line":9,"kind":"assert","pass":3,"fail":1}],
          "code_coverage": {
            "scopes": [{
              "scope":"tb.<gen>","design_unit":"tb","kind":"instance",
              "statements": [{"file":"a&b.sv","line":4,"start":10,"kind":"statement","count":2},{"file":"a&b.sv","line":4,"start":20,"kind":"statement","count":5}],
              "branches": [{"file":"a&b.sv","line":5,"start":10,"kind":"if","arms":[{"line":6,"arm":"if","count":2},{"line":7,"arm":"else (implicit)","count":0}]},{"file":"a&b.sv","line":5,"start":20,"kind":"if","arms":[{"line":8,"arm":"else","count":7}]}],
              "conditions": [{"file":"a&b.sv","line":7,"start":1,"kind":"condition","text":"a && b","true":3,"false":1}],
              "expressions": [{"file":"a&b.sv","line":7,"start":2,"kind":"expression","text":"!ready","true":4,"false":0}],
              "fsms": [{"file":"a&b.sv","line":8,"fsm":"state","width":2,"states":[{"state":"IDLE","value":0,"count":2}],"transitions":[{"from":"IDLE","to":"RUN","count":1}]}]
            }]
          }
        }"##;
        let xml = coverage_json_to_xml(json, "test<&").unwrap();
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        assert!(xml.contains("<UCIS xmlns=\"UCIS\" ucisVersion=\"1.0\""));
        assert!(xml.contains("logicalName=\"test&lt;&amp;\""));
        assert!(xml.contains("fileName=\"a&amp;b.sv\""));
        assert!(xml.contains("<instanceCoverages name=\"tb.&lt;gen&gt;\""));
        assert!(xml.contains("<blockCoverage>"));
        let block = xml
            .split("<blockCoverage>")
            .nth(1)
            .and_then(|rest| rest.split("</blockCoverage>").next())
            .unwrap();
        assert_eq!(block.matches("<statement>").count(), 2);
        assert!(block.contains("inlineCount=\"2\""));
        assert!(block.contains("nameComponent=\"#stmt#1#4#1#\""));
        assert!(block.contains("nameComponent=\"#stmt#1#4#2#\""));
        assert!(xml.contains("coverageCount=\"2\""));
        assert!(xml.contains("coverageCount=\"5\""));
        assert!(xml.contains("<branchBin>"));
        let branches = xml
            .split("<branchCoverage>")
            .nth(1)
            .and_then(|rest| rest.split("</branchCoverage>").next())
            .unwrap();
        assert_eq!(branches.matches("<statement ").count(), 2);
        assert!(branches.contains("line=\"5\" inlineCount=\"1\""));
        assert!(branches.contains("line=\"5\" inlineCount=\"2\""));
        assert!(branches.contains("coverageCount=\"7\""));
        assert!(branches.contains("line=\"6\" inlineCount=\"1\""));
        assert!(branches.contains("line=\"7\" inlineCount=\"2\""));
        assert!(branches.contains("line=\"8\" inlineCount=\"1\""));
        assert!(branches.contains("nameComponent=\"#true#1#6#1#\""));
        assert!(branches.contains("nameComponent=\"all_false_bin\""));
        assert!(branches.contains("nameComponent=\"#default#1#8#1#\""));
        assert!(!xml.contains("<toggleCoverage>"));
        assert!(xml.contains("metricMode=\"BITWISE_FLAT\""));
        assert!(xml.contains("exprString=\"a &amp;&amp; b\""));
        assert!(xml.contains("exprString=\"!ready\""));
        assert!(xml.contains("typeComponent=\":7:\""));
        assert!(xml.contains("typeComponent=\":8:\""));
        assert!(xml.contains("name=\"#cond#1#7#1#\""));
        assert!(xml.contains("name=\"#expr#1#7#1#\""));
        assert!(xml.contains("<subExpr>term1</subExpr>"));
        assert!(xml.contains("<fsmCoverage>"));
        assert_eq!(xml.matches("typeComponent=\":11:\"").count(), 2);
        assert!(xml.contains("stateValue=\"0\""));
        assert!(xml.contains("<assertionCoverage>"));
        assert!(xml.contains("<passBin>"));
        assert!(xml.contains("typeComponent=\":2:\""));
        assert!(xml.contains("typeComponent=\":10:\""));
        assert!(xml.contains("typeComponent=\":17:\""));
        assert!(xml.contains("nameComponent=\"passbin\""));
        assert!(xml.contains("nameComponent=\"failbin\""));
        assert!(xml.contains("nameComponent=\"attemptbin\""));
        assert!(xml.ends_with("</UCIS>\n"));
    }

    /// silimate: the layout `code_cov` writes: no `start`, items with terms, excluded rows and FSMs
    /// named by `variable`.
    #[test]
    fn exports_native_items_exclusions_and_fsms() {
        let json = r##"{
          "code_coverage": {
            "scopes": [{
              "scope":"tb","design_unit":"tb","kind":"instance",
              "statements": [{"file":"t.sv","line":4,"kind":"statement","count":2},{"file":"t.sv","line":4,"kind":"statement","count":5},{"file":"t.sv","line":5,"kind":"statement","count":0,"excluded":"constant"}],
              "branches": [{"file":"t.sv","line":6,"kind":"if","arms":[{"line":6,"arm":"if","count":3},{"line":6,"arm":"else","count":0,"excluded":"constant"}]},{"file":"t.sv","line":6,"kind":"if","arms":[{"line":6,"arm":"if","count":7}]}],
              "conditions": [{"file":"t.sv","line":7,"kind":"if","text":"a && b","terms":[{"term":"a","hits":[1,2]},{"term":"b","hits":[0,3]}]}],
              "fsms": [{"variable":"state","next":null,"file":"t.sv","line":8,"reset":[],"states":[{"name":"IDLE","value":0,"line":8,"count":2}],"transitions":[],"unreachable":[],"illegal":0}]
            }]
          }
        }"##;
        let xml = coverage_json_to_xml(json, "test").unwrap();
        let part = |tag: &str| {
            let rest = xml.split(&format!("<{tag}")).nth(1).unwrap();
            rest.split(&format!("</{tag}>")).next().unwrap()
        };
        let block = part("blockCoverage");
        assert_eq!(block.matches("<statement>").count(), 3);
        for count in [2, 5] {
            assert!(
                block.contains(&format!("coverageCount=\"{count}\"")),
                "{block}"
            );
        }
        let excluded = "excluded=\"true\" excludedReason=\"constant\"";
        assert_eq!(block.matches(&format!("<bin {excluded}>")).count(), 1);
        let branches = part("branchCoverage");
        assert_eq!(branches.matches("<statement ").count(), 2);
        assert_eq!(branches.matches("<branchBin").count(), 3);
        assert_eq!(
            branches.matches(&format!("<branchBin {excluded}>")).count(),
            1
        );
        let conditions = part("conditionCoverage");
        assert!(conditions.contains("exprString=\"a &amp;&amp; b\""));
        assert_eq!(conditions.matches("<subExpr>").count(), 2);
        for (name, count) in [
            ("term0.0", 1),
            ("term0.1", 2),
            ("term1.0", 0),
            ("term1.1", 3),
        ] {
            let bin =
                format!("nameComponent=\"{name}\" typeComponent=\":8:\" coverageCount=\"{count}\"");
            assert!(conditions.contains(&bin), "{conditions}");
        }
        assert!(xml.contains("<fsm name=\"state\" type=\"REG\">"));
        assert!(xml.contains("<state stateName=\"IDLE\" stateValue=\"0\">"));
    }

    #[test]
    fn test_status_follows_the_run_outcome() {
        // A run that ended in $fatal reports a failed test even though no
        // assertion failed anywhere.
        let xml =
            coverage_json_to_xml(r#"{"test_status": false, "assertion_fail_total": 0}"#, "fatal")
                .unwrap();
        assert!(xml.contains("testStatus=\"false\""), "{xml}");
        // A database that carries the verdict decides, and the assertion
        // counts do not overrule it.
        let xml =
            coverage_json_to_xml(r#"{"test_status": true, "assertion_fail_total": 3}"#, "pass")
                .unwrap();
        assert!(xml.contains("testStatus=\"true\""), "{xml}");
        // A database written before the field existed keeps the assertion
        // heuristic.
        let xml = coverage_json_to_xml(r#"{"assertion_fail_total": 1}"#, "legacy").unwrap();
        assert!(xml.contains("testStatus=\"false\""), "{xml}");
        let xml = coverage_json_to_xml("{}", "empty").unwrap();
        assert!(xml.contains("testStatus=\"true\""), "{xml}");
    }

    #[test]
    fn empty_database_still_has_required_top_level_nodes() {
        let xml = coverage_json_to_xml("{}", "empty").unwrap();
        assert!(xml.contains("<sourceFiles"));
        assert!(xml.contains("<historyNodes"));
        assert!(xml.contains("<instanceCoverages name=\"empty\""));
    }
}
