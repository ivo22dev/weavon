### Fixed

- Find an image in a folder that `\graphicspath` names in the raw TeX of Markdown input, as Pandoc does. DOCX, EPUB, and HTML with `--embed-resources` embed the image. Code, a `{=tex}` raw element, and formats without `raw_tex` add no folder. A `\graphicspath` with an argument that is not a list of braced folders stays text (#237).
