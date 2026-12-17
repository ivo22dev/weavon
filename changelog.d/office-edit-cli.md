### Added

- Build with `--features office-edit` to edit DOCX, XLSX and PPTX files with `weavon edit`. In DOCX files, it replaces text, inserts a paragraph or a table row, and fills a template. In XLSX files, it sets a cell, replaces text in a range, inserts or deletes rows, and adds a chart. In PPTX files, it replaces text, inserts a slide, and adds a chart. `--ops SPEC` applies a JSON list of operations and writes no file when one operation fails. By default, an edit writes a new copy. Use `--in-place` with `--expect-sha256` to replace the source and keep an undo copy. Before `weavon edit` writes a file, it checks the content types and the relationship targets of the package.

### Fixed

- The XLSX chart cases of the Office edit gate now compare each cell of the host sheet with the input. Before, a chart edit that changed a header cell or added a cell passed.
