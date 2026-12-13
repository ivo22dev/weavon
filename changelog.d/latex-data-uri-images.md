### Fixed

- Leave out an image with a `data:` URI source in LaTeX and Beamer output, as Pandoc does. The output no longer has an `\includegraphics` command that LaTeX cannot compile, and `-s` loads `graphicx` only for the other images (#228).
