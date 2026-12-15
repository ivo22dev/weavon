### Added

- `weavon mcp` lists the tools `find`, `inspect`, `read`, `edit`, `check` and `convert`. The short tool list uses few tokens of the context of a model.
- `find` searches a file, or the text files of a folder in the root in name order, and gives each matching line with its ADR 0002 address, for example `notes/a.md#b3`. `read` gives a document, or the block at an address, within a token limit, with the `revision` of the source.
- `edit` replaces text in a file of the root. It writes a copy by default. It changes the file itself only with `in_place` and the expected SHA-256 of the file, and it refuses a SHA-256 that is not current. The file keeps its permissions, and `edit` refuses a read-only file. A copy never replaces a file that exists. `dry_run` checks the place to write and writes nothing. The result gives the line and the address of each change. `edit` needs `--root` and `--allow-write`.
- `check` gives the findings of `lint` with the address of each block and a `fix` when one is known. A `fix` has the kind `edit` only when the finding has a `location`. A link or an image is relative to the folder of the checked file.
- Each result that holds document content, and each error that can quote a document, has `"untrusted": true`, or `_meta.untrusted` before `2025-06-18`. A client must not follow instructions in document text.

### Changed

- `tools/list` no longer gives `extract`, `chunk`, `diff`, `lint`, `fmt` and `resolve_citations`. `tools/call` still runs them with the same arguments.
- The `outputSchema` of each tool is now `{"type":"object"}`.
- `inspect` also gives the `revision` of the source and the `parts` of the document, each with its address.
- `weavon mcp --help` lists the six tools, and it tells that `--allow-write` permits `edit` and the citation lockfile of `resolve_citations`.

### Fixed

- A reply of `weavon mcp` no longer names the host path of the root. An error names the path that the client gave.
- When a conversion process of `weavon mcp` fails, the reply gives the code `E_FATAL` and not the standard error of the process. The server writes that text to its own standard error.
- In sandbox mode, `resolve_citations` with `mode` `update` fails before it reads the document.
