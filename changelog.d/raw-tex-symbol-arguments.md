### Fixed

- End raw TeX in Markdown after a command that takes no argument, such as `\bar`, `\ss`, or `\LaTeX`, so `a \bar{L} b` keeps `{L}` as text like Pandoc (#229).
- Read `\bar` in LaTeX text as a vertical bar like Pandoc (#229).
