// The Node.js package gives the results of the Rust program for each file of
// crates/weavon-c/tests/parity/ whose reader is in the loaded module.
// crates/weavon-c/tools/record_parity.py writes the expected results from
// `weavon mcp` and `weavon chunk`.
//
//   WEAVON_WASM_PATH=.../weavon_wasm.wasm node --test bindings/node/tests/test_parity.mjs

import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

import { check, chunk, extract, inspect, version } from "../index.mjs";

const PARITY = fileURLToPath(new URL("../../../crates/weavon-c/tests/parity/", import.meta.url));
// The module feature that has the reader of each file.
const FIXTURES = { "notes.md": "markdown", "page.html": "html", "table.csv": "office", "report.docx": "office" };

test(
  "the package gives the results of the Rust program",
  { skip: existsSync(PARITY) ? false : "the parity files are in the source tree only" },
  (t) => {
    const { version: current, features } = version();
    const prefix = `weavon-${current}/`;
    let compared = 0;
    for (const [fixture, feature] of Object.entries(FIXTURES)) {
      if (!features.includes(feature)) {
        t.diagnostic(`${fixture}: the module has no ${feature} feature`);
        continue;
      }
      const text = readFileSync(`${PARITY}expected/${fixture}.json`, "utf8");
      const expected = JSON.parse(text.replaceAll("weavon-VERSION/", prefix));
      const input = readFileSync(`${PARITY}${fixture}`);
      const options = { source: fixture };
      const { max_tokens: maxTokens, overlap_tokens: overlapTokens } = expected.chunk_options;
      const actual = {
        inspect: inspect(input, options),
        extract: extract(input, options),
        extract_address: extract(input, { ...options, address: expected.address }),
        check: check(input, options),
        chunks: chunk(input, { ...options, maxTokens, overlapTokens }),
      };
      for (const [member, result] of Object.entries(actual)) {
        assert.deepEqual(result, expected[member], `${fixture} ${member}`);
      }
      compared += 1;
    }
    assert.ok(compared >= 2, `only ${compared} files had a reader`);
  },
);
