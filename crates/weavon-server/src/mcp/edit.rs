use std::path::Path;

use weavon::Context;
use weavon_core::PathKind;
use weavon_core::revision::Sha256Digest;

use super::document::parse_bytes;
use super::handlers::io_error;
use super::tools::{Out, ToolError};
use super::{Args, McpServer};
use crate::rpc::quote as q;

enum Destination {
    NewFile(String),
    Source { expected: Sha256Digest },
}

impl McpServer {
    pub(super) fn edit(&self, a: Args<'_>, cx: &mut Context) -> Result<Out, ToolError> {
        let path = a.need("path")?;
        let (old, new) = (a.need("old")?, a.need("new")?);
        let dry_run = a.flag("dry_run");
        if self.root.is_none() {
            return Err(ToolError::option(
                "edit is off in sandbox mode; start weavon mcp with --root",
            ));
        }
        if !dry_run && !self.config.allow_write {
            return Err(ToolError::option(
                "edit needs --allow-write; `dry_run` writes nothing and needs no --allow-write",
            ));
        }
        if old.is_empty() {
            return Err(ToolError::option("argument `old` must not be empty"));
        }
        let expected = match a.str("expect_sha256") {
            Some(hex) => Some(hex.parse::<Sha256Digest>().map_err(|_| {
                ToolError::option(
                    "argument `expect_sha256` must be 64 lowercase hexadecimal digits",
                )
            })?),
            None => None,
        };
        let destination = match (a.flag("in_place"), a.str("output"), expected) {
            (true, Some(_), _) => {
                return Err(ToolError::option("give `output` or `in_place`, not both"));
            }
            (true, None, Some(expected)) => Destination::Source { expected },
            (true, None, None) => {
                return Err(ToolError::option("`in_place` needs `expect_sha256`"));
            }
            (false, output, _) => {
                Destination::NewFile(output.map_or_else(|| edited_name(path), str::to_owned))
            }
        };
        let bytes = self.read_file(path, cx)?;
        let current = Sha256Digest::of(&bytes);
        if let Some(expected) = expected
            && expected != current
        {
            return Err(stale(path, &expected, &current));
        }
        let text = std::str::from_utf8(&bytes)
            .map_err(|_| ToolError::option("edit changes UTF-8 text files only"))?;
        let mut offsets: Vec<usize> = text.match_indices(old).map(|(offset, _)| offset).collect();
        match offsets.len() {
            0 => {
                return Err(ToolError::new(
                    "E_NO_MATCH",
                    weavon_data::concat2(path, " does not hold `old`"),
                ));
            }
            1 => {}
            count if !a.flag("replace_all") => {
                return Err(ToolError::new(
                    "E_AMBIGUOUS",
                    format!(
                        "{path} holds `old` {count} times; give more text in `old`, or set `replace_all`"
                    ),
                ));
            }
            _ => {}
        }
        if !a.flag("replace_all") {
            offsets.truncate(1);
        }
        let edited = text.replacen(old, new, offsets.len());
        let result = Sha256Digest::of(edited.as_bytes());
        let parsed = parse_bytes(Some(path), &bytes, a, cx).ok();
        let mut line = 1;
        let mut counted = 0;
        let changes: Vec<String> = offsets
            .iter()
            .map(|&offset| {
                line += text[counted..offset].matches('\n').count();
                counted = offset;
                let address = parsed
                    .as_ref()
                    .and_then(|p| p.block_at(offset).and_then(|index| p.address(index)));
                format!(
                    r#"{{"address":{},"line":{line},"old":{},"new":{}}}"#,
                    address.as_deref().map_or_else(|| "null".to_owned(), q),
                    q(old),
                    q(new)
                )
            })
            .collect();
        let output = match &destination {
            Destination::NewFile(output) => output.as_str(),
            Destination::Source { .. } => path,
        };
        if !dry_run {
            self.publish(path, &destination, edited.as_bytes(), cx)?;
        }
        Ok(Out::Members(format!(
            r#""old_sha256":"{current}","new_sha256":"{result}","output_path":{},"in_place":{},"dry_run":{dry_run},"changes":[{}]"#,
            q(output),
            matches!(destination, Destination::Source { .. }),
            changes.join(",")
        )))
    }

    fn publish(
        &self,
        path: &str,
        destination: &Destination,
        bytes: &[u8],
        cx: &mut Context,
    ) -> Result<(), ToolError> {
        let limit = cx.limits.max_input_size;
        let source = self.full_path(path)?;
        let (shown, target) = match destination {
            Destination::NewFile(output) => (output.as_str(), self.full_path(output)?),
            Destination::Source { .. } => (path, source.clone()),
        };
        let kind = cx.host().path_kind(&target, false);
        match (destination, kind) {
            (Destination::NewFile(_), Ok(PathKind::Missing))
            | (Destination::Source { .. }, Ok(PathKind::File)) => {}
            (Destination::NewFile(_), Ok(_)) => {
                return Err(ToolError::option(weavon_data::concat2(
                    shown,
                    " exists; give another `output`, or `in_place` with `expect_sha256`",
                )));
            }
            (Destination::Source { .. }, Ok(_)) => {
                return Err(ToolError::option(weavon_data::concat2(
                    path,
                    " is not a regular file",
                )));
            }
            (_, Err(error)) => return Err(io_error(shown, error.kind(), limit)),
        }
        let random: String = cx
            .host()
            .random_bytes(8)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let target_path = Path::new(&target);
        let name = target_path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let temporary = target_path
            .with_file_name(format!(".{name}.{random}.weavon-edit"))
            .to_string_lossy()
            .into_owned();
        let host = cx.host();
        host.write_file(&temporary, bytes)
            .map_err(|error| io_error(shown, error.kind(), limit))?;
        let expected = Sha256Digest::of(bytes);
        let checked = match host.read_file_limited(&temporary, bytes.len().saturating_add(1)) {
            Ok(written) if Sha256Digest::of(&written) == expected => Ok(()),
            Ok(_) => Err(ToolError::new(
                "E_IO",
                weavon_data::concat2(shown, ": the written file does not read back the same"),
            )),
            Err(error) => Err(io_error(shown, error.kind(), limit)),
        }
        .and_then(|()| match destination {
            Destination::Source { expected } => {
                let max = usize::try_from(limit).unwrap_or(usize::MAX);
                let current = host
                    .read_file_limited(&source, max)
                    .map(|now| Sha256Digest::of(&now))
                    .map_err(|error| io_error(path, error.kind(), limit))?;
                if current == *expected {
                    Ok(())
                } else {
                    Err(stale(path, expected, &current))
                }
            }
            Destination::NewFile(_) => Ok(()),
        })
        .and_then(|()| {
            host.rename(&temporary, &target)
                .map_err(|error| io_error(shown, error.kind(), limit))
        });
        if checked.is_err() {
            let _ = host.remove_file(&temporary);
        }
        checked
    }
}

fn edited_name(path: &str) -> String {
    let file = Path::new(path);
    let stem = file
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = match file.extension() {
        Some(extension) => format!("{stem}.edited.{}", extension.to_string_lossy()),
        None => weavon_data::concat2(&stem, ".edited"),
    };
    file.with_file_name(name).to_string_lossy().into_owned()
}

fn stale(path: &str, expected: &Sha256Digest, current: &Sha256Digest) -> ToolError {
    ToolError::new(
        "E_ADDRESS_STALE",
        format!("the SHA-256 of {path} is {current}, not the expected {expected}"),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::mcp::{McpConfig, structured, temp_root};

    fn writer(root: &std::path::Path) -> McpServer {
        McpServer::new(McpConfig {
            root: Some(root.to_path_buf()),
            allow_write: true,
            ..McpConfig::default()
        })
        .unwrap()
    }

    fn sha256(bytes: &[u8]) -> String {
        Sha256Digest::of(bytes).to_string()
    }

    fn names(root: &std::path::Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    fn refusal(root: &Value) -> (&str, &str) {
        let diagnostic = &root["diagnostics"][0];
        (
            diagnostic["code"].as_str().unwrap(),
            diagnostic["message"].as_str().unwrap(),
        )
    }

    const TEXT: &str = "# Terms\n\nPay in 30 days.\n";

    #[test]
    fn an_edit_writes_a_checked_copy_and_does_not_replace_a_file() {
        let root = temp_root("edit-copy");
        std::fs::write(root.join("a.md"), TEXT).unwrap();
        let server = writer(&root);
        let args = json!({"path": "a.md", "old": "30 days", "new": "45 days"});
        let (failed, receipt) = structured(&server, "edit", args.clone());
        assert!(!failed, "{receipt}");
        let edited = TEXT.replace("30 days", "45 days");
        assert_eq!(
            std::fs::read_to_string(root.join("a.edited.md")).unwrap(),
            edited
        );
        assert_eq!(std::fs::read_to_string(root.join("a.md")).unwrap(), TEXT);
        assert_eq!(
            receipt,
            json!({
                "schema": "weavon.mcp.edit",
                "schema_version": "1.0",
                "old_sha256": sha256(TEXT.as_bytes()),
                "new_sha256": sha256(edited.as_bytes()),
                "output_path": "a.edited.md",
                "in_place": false,
                "dry_run": false,
                "changes": [{"address": "a.md#b2", "line": 3, "old": "30 days", "new": "45 days"}]
            })
        );
        let (failed, again) = structured(&server, "edit", args);
        assert!(failed, "{again}");
        assert_eq!(refusal(&again).0, "E_OPTION");
        assert!(
            refusal(&again).1.starts_with("a.edited.md exists"),
            "{again}"
        );
        for output in ["a.md", "."] {
            let args = json!({"path": "a.md", "old": "30", "new": "60", "output": output});
            let (failed, refused) = structured(&server, "edit", args);
            assert!(failed, "{output}: {refused}");
        }
        assert_eq!(std::fs::read_to_string(root.join("a.md")).unwrap(), TEXT);
        assert_eq!(names(&root), ["a.edited.md", "a.md"]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_edit_in_place_needs_the_current_sha256() {
        let root = temp_root("edit-in-place");
        std::fs::write(root.join("a.md"), TEXT).unwrap();
        let server = writer(&root);
        let stale_hash = sha256(b"another text");
        let refusals = [
            (json!({"in_place": true}), "E_OPTION"),
            (
                json!({"in_place": true, "expect_sha256": "ABC"}),
                "E_OPTION",
            ),
            (
                json!({"in_place": true, "expect_sha256": stale_hash}),
                "E_ADDRESS_STALE",
            ),
            (
                json!({"in_place": true, "expect_sha256": sha256(TEXT.as_bytes()), "output": "b.md"}),
                "E_OPTION",
            ),
        ];
        for (extra, code) in refusals {
            let mut args = json!({"path": "a.md", "old": "30", "new": "60"});
            args.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            let (failed, refused) = structured(&server, "edit", args.clone());
            assert!(failed, "{args}: {refused}");
            assert_eq!(refusal(&refused).0, code, "{args}: {refused}");
        }
        assert_eq!(std::fs::read_to_string(root.join("a.md")).unwrap(), TEXT);
        let args = json!({"path": "a.md", "old": "30", "new": "60", "in_place": true, "expect_sha256": sha256(TEXT.as_bytes())});
        let (failed, receipt) = structured(&server, "edit", args.clone());
        assert!(!failed, "{receipt}");
        assert_eq!(receipt["in_place"], true);
        assert_eq!(receipt["output_path"], "a.md");
        let edited = std::fs::read(root.join("a.md")).unwrap();
        assert_eq!(edited, TEXT.replace("30", "60").as_bytes());
        assert_eq!(receipt["new_sha256"], sha256(&edited).as_str());
        let (failed, repeated) = structured(&server, "edit", args);
        assert!(failed, "{repeated}");
        assert_eq!(refusal(&repeated).0, "E_ADDRESS_STALE");
        assert_eq!(names(&root), ["a.md"]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_edit_refuses_an_ambiguous_or_missing_match_unless_it_replaces_all() {
        let root = temp_root("edit-match");
        std::fs::write(root.join("a.md"), "x and x\n\nx\n").unwrap();
        std::fs::write(root.join("b.bin"), b"x \xff\n").unwrap();
        let server = writer(&root);
        let refusals = [
            (
                json!({"path": "a.md", "old": "x", "new": "y"}),
                "E_AMBIGUOUS",
            ),
            (
                json!({"path": "a.md", "old": "z", "new": "y"}),
                "E_NO_MATCH",
            ),
            (json!({"path": "a.md", "old": "", "new": "y"}), "E_OPTION"),
            (json!({"path": "b.bin", "old": "x", "new": "y"}), "E_OPTION"),
        ];
        for (args, code) in refusals {
            let (failed, refused) = structured(&server, "edit", args.clone());
            assert!(failed, "{args}: {refused}");
            assert_eq!(refusal(&refused).0, code, "{args}: {refused}");
        }
        let args =
            json!({"path": "a.md", "old": "x", "new": "y", "replace_all": true, "output": "c.md"});
        let (failed, receipt) = structured(&server, "edit", args);
        assert!(!failed, "{receipt}");
        let places: Vec<(&str, u64)> = receipt["changes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|change| {
                (
                    change["address"].as_str().unwrap(),
                    change["line"].as_u64().unwrap(),
                )
            })
            .collect();
        assert_eq!(places, [("a.md#b1", 1), ("a.md#b1", 1), ("a.md#b2", 3)]);
        assert_eq!(
            std::fs::read_to_string(root.join("c.md")).unwrap(),
            "y and y\n\ny\n"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_dry_run_writes_nothing_and_an_edit_needs_a_root_and_write_access() {
        let root = temp_root("edit-access");
        std::fs::write(root.join("a.md"), TEXT).unwrap();
        let read_only = McpServer::new(McpConfig {
            root: Some(root.clone()),
            ..McpConfig::default()
        })
        .unwrap();
        let args = json!({"path": "a.md", "old": "30", "new": "60"});
        let (failed, refused) = structured(&read_only, "edit", args.clone());
        assert!(failed, "{refused}");
        assert!(refusal(&refused).1.contains("--allow-write"), "{refused}");
        let mut dry = args.clone();
        dry["dry_run"] = json!(true);
        let (failed, receipt) = structured(&read_only, "edit", dry);
        assert!(!failed, "{receipt}");
        assert_eq!(receipt["dry_run"], true);
        assert_eq!(receipt["output_path"], "a.edited.md");
        assert_eq!(
            receipt["new_sha256"],
            sha256(TEXT.replace("30", "60").as_bytes()).as_str()
        );
        assert_eq!(names(&root), ["a.md"]);
        let sandbox = McpServer::new(McpConfig::default()).unwrap();
        let (failed, refused) = structured(&sandbox, "edit", args);
        assert!(failed, "{refused}");
        assert!(refusal(&refused).1.contains("sandbox mode"), "{refused}");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn an_edit_does_not_write_outside_the_root_or_through_a_link() {
        let dir = temp_root("edit-escape");
        let root = dir.join("root");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(dir.join("outside.md"), TEXT).unwrap();
        std::fs::write(root.join("a.md"), TEXT).unwrap();
        std::os::unix::fs::symlink("../outside.md", root.join("link.md")).unwrap();
        std::os::unix::fs::symlink("a.md", root.join("inner.md")).unwrap();
        let server = writer(&root);
        let hash = sha256(TEXT.as_bytes());
        let attempts = [
            json!({"path": "a.md", "old": "30", "new": "60", "output": "../out.md"}),
            json!({"path": "a.md", "old": "30", "new": "60", "output": "link.md"}),
            json!({"path": "a.md", "old": "30", "new": "60", "output": "missing/out.md"}),
            json!({"path": "../outside.md", "old": "30", "new": "60", "in_place": true, "expect_sha256": hash}),
            json!({"path": "link.md", "old": "30", "new": "60", "in_place": true, "expect_sha256": hash}),
            json!({"path": "inner.md", "old": "30", "new": "60", "in_place": true, "expect_sha256": hash}),
        ];
        for args in attempts {
            let (failed, refused) = structured(&server, "edit", args.clone());
            assert!(failed, "{args}: {refused}");
        }
        assert_eq!(
            std::fs::read_to_string(dir.join("outside.md")).unwrap(),
            TEXT
        );
        assert_eq!(std::fs::read_to_string(root.join("a.md")).unwrap(), TEXT);
        assert_eq!(names(&dir), ["outside.md", "root"]);
        assert_eq!(names(&root), ["a.md", "inner.md", "link.md"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_agent_changes_one_clause_of_300_contracts_in_few_calls() {
        let root = temp_root("contracts");
        let clause = "Clause 4.2: Payment is due in 30 days.";
        let target = "contracts/c-138.md";
        std::fs::create_dir_all(root.join("contracts")).unwrap();
        let mut originals = Vec::new();
        for number in 0..300 {
            let name = format!(
                "contracts/c-{number:03}.{}",
                if number % 2 == 0 { "md" } else { "txt" }
            );
            let body = if name == target {
                format!("# Contract 138\n\nClause 4.1: Terms apply.\n\n{clause}\n")
            } else {
                format!("# Contract {number}\n\nClause 4.2: Delivery is due in {number} days.\n")
            };
            std::fs::write(root.join(&name), &body).unwrap();
            originals.push((name, body));
        }
        let server = writer(&root);
        let calls = std::cell::Cell::new(0);
        let call = |tool: &str, args: Value| {
            calls.set(calls.get() + 1);
            structured(&server, tool, args)
        };

        let (failed, found) = call("find", json!({"query": "Clause 4.2: Payment", "path": "."}));
        assert!(!failed, "{found}");
        assert_eq!(found["matches"].as_array().unwrap().len(), 1, "{found}");
        let hit = &found["matches"][0];
        assert_eq!(hit["path"], target);
        assert_eq!(hit["text"], clause);
        let address = hit["address"].as_str().unwrap().to_owned();
        assert_eq!(address, "contracts/c-138.md#b3");

        let (failed, read) = call("read", json!({"address": address, "tokens": 200}));
        assert!(!failed, "{read}");
        assert_eq!(read["text"], clause);
        assert_eq!(read["untrusted"], true);
        assert!(read["tokens"].as_u64().unwrap() <= 200);
        let revision = read["revision"]["source_sha256"]
            .as_str()
            .unwrap()
            .to_owned();

        let change = json!({"path": target, "old": "30 days", "new": "45 days"});
        let (failed, copy) = call("edit", change.clone());
        assert!(!failed, "{copy}");
        assert_eq!(copy["output_path"], "contracts/c-138.edited.md");
        assert_eq!(copy["changes"][0]["address"], "contracts/c-138.md#b3");

        let mut in_place = change.clone();
        in_place["in_place"] = json!(true);
        in_place["expect_sha256"] = json!(revision);
        let (failed, receipt) = call("edit", in_place.clone());
        assert!(!failed, "{receipt}");
        assert_eq!(receipt["old_sha256"], revision.as_str());
        assert_eq!(calls.get(), 4);

        let (failed, stale) = call("edit", in_place);
        assert!(failed, "{stale}");
        assert_eq!(stale["diagnostics"][0]["code"], "E_ADDRESS_STALE");

        for (name, body) in &originals {
            let now = std::fs::read_to_string(root.join(name)).unwrap();
            if name == target {
                assert_eq!(now, body.replace("30 days", "45 days"));
            } else {
                assert_eq!(&now, body, "{name}");
            }
        }
        let copy = std::fs::read_to_string(root.join("contracts/c-138.edited.md")).unwrap();
        assert!(copy.contains("Payment is due in 45 days."), "{copy}");
        assert_eq!(names(&root.join("contracts")).len(), 301);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
