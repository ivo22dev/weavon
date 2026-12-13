### Fixed

- Read the lines after a void HTML element, such as `<source>`, or after a self-closing tag in Markdown as Markdown, so a closing tag such as `</source>` that does not end a paragraph stays in it like Pandoc (#230).
