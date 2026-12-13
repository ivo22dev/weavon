### Fixed

- Keep `pandoc.system.with_working_directory` in a Lua filter inside its own conversion in a parallel `weavon build`. Before, it changed the working directory of the whole process, so another conversion ran the wrong script or wrote its output to the wrong folder.
- Keep the filter variables of `--sandbox` conversions apart in a parallel build, so a conversion never gives its environment to another one.
