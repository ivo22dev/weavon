### Fixed

- Find an image in a folder that `\graphicspath` names in LaTeX input, as Pandoc does. Each folder goes to the end of the resource path, so DOCX, EPUB, and HTML with `--embed-resources` embed the image, and the document keeps the image name. A `\graphicspath` argument that is not a list of braced folders is a parse error, as in Pandoc (#237).
