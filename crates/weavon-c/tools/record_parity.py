#!/usr/bin/env python3
"""Record the expected results of the cross-interface parity tests.

Each parity test gives the files of crates/weavon-c/tests/parity/ to one
interface (the C ABI, the WebAssembly module, the Python package or the
Node.js package) and compares the results with the files that this script
writes to crates/weavon-c/tests/parity/expected/. The script takes the
results from the Rust program: the MCP tools `inspect`, `read` and `check` of
`weavon mcp`, and `weavon chunk`.

In each revision, the analysis id has the placeholder VERSION in place of the
Weavon version, so a new version does not change the files.

Usage: record_parity.py [--weavon PATH] [--check]

`--check` compares the results with the files and changes no file. The exit
code is 1 when a file differs.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

PARITY = Path(__file__).resolve().parent.parent / "tests" / "parity"
# Each fixture and the block address of its `extract_address` result.
FIXTURES = {"notes.md": "b2", "page.html": "b2", "table.csv": "b1", "report.docx": "b2"}
CHUNK_OPTIONS = {"max_tokens": 40, "overlap_tokens": 8}
ENVELOPE_KEYS = ("schema", "schema_version", "untrusted")
VERSION = re.compile(r"^weavon-[^/]+/")


class Mcp:
    """One `weavon mcp` session over standard input and output."""

    def __init__(self, weavon: str) -> None:
        self.process = subprocess.Popen(
            [weavon, "mcp"],
            cwd=PARITY,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            encoding="utf-8",
        )
        self.next_id = 0
        self.request("initialize", {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "record_parity", "version": "1"},
        })
        self.send({"jsonrpc": "2.0", "method": "notifications/initialized"})

    def send(self, message: dict) -> None:
        assert self.process.stdin is not None
        self.process.stdin.write(json.dumps(message) + "\n")
        self.process.stdin.flush()

    def request(self, method: str, params: dict) -> dict:
        self.next_id += 1
        self.send({"jsonrpc": "2.0", "id": self.next_id, "method": method, "params": params})
        assert self.process.stdout is not None
        for line in self.process.stdout:
            reply = json.loads(line)
            if reply.get("id") == self.next_id:
                if "error" in reply:
                    raise RuntimeError(f"{method}: {reply['error']}")
                return reply["result"]
        raise RuntimeError(f"weavon mcp stopped before the reply to {method}")

    def tool(self, name: str, arguments: dict) -> dict:
        result = self.request("tools/call", {"name": name, "arguments": arguments})
        content = result["structuredContent"]
        if result.get("isError"):
            raise RuntimeError(f"{name} {arguments}: {content}")
        return {key: value for key, value in content.items() if key not in ENVELOPE_KEYS}

    def close(self) -> None:
        assert self.process.stdin is not None
        self.process.stdin.close()
        self.process.wait(timeout=30)


def without_version(value):
    """Replaces the Weavon version in each analysis id with VERSION."""
    if isinstance(value, dict):
        return {
            key: VERSION.sub("weavon-VERSION/", item) if key == "analysis_id" else without_version(item)
            for key, item in value.items()
        }
    if isinstance(value, list):
        return [without_version(item) for item in value]
    return value


def chunks(weavon: str, fixture: str) -> list:
    argv = [
        weavon, "chunk",
        "--max-tokens", str(CHUNK_OPTIONS["max_tokens"]),
        "--overlap", str(CHUNK_OPTIONS["overlap_tokens"]),
        fixture,
    ]
    output = subprocess.run(argv, cwd=PARITY, check=True, capture_output=True, text=True).stdout
    return [json.loads(line) for line in output.splitlines() if line]


def record(weavon: str) -> dict[str, str]:
    mcp = Mcp(weavon)
    files = {}
    try:
        for fixture, address in FIXTURES.items():
            expected = {
                "source": fixture,
                "address": address,
                "chunk_options": CHUNK_OPTIONS,
                "inspect": mcp.tool("inspect", {"path": fixture}),
                "extract": mcp.tool("read", {"path": fixture}),
                "extract_address": mcp.tool("read", {"path": fixture, "address": address}),
                "check": mcp.tool("check", {"path": fixture}),
                "chunks": chunks(weavon, fixture),
            }
            text = json.dumps(without_version(expected), indent=2, ensure_ascii=False) + "\n"
            files[f"{fixture}.json"] = text
    finally:
        mcp.close()
    return files


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--weavon", default="weavon", help="the weavon program")
    parser.add_argument("--check", action="store_true", help="compare and change no file")
    args = parser.parse_args()
    expected_dir = PARITY / "expected"
    differ = []
    for name, text in record(args.weavon).items():
        path = expected_dir / name
        if args.check:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                differ.append(name)
        else:
            expected_dir.mkdir(exist_ok=True)
            path.write_text(text, encoding="utf-8")
    for name in differ:
        print(f"record_parity: {name} differs from the Rust program", file=sys.stderr)
    return 1 if differ else 0


if __name__ == "__main__":
    sys.exit(main())
