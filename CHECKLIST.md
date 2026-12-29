# fs-object-stylesheet: checklist

What is left to complete THIS repo (English; public). The crate holds only the value of a stylesheet, its ceilings and its one checked constructor.

## Open
- [ ] The module that stores themes declares the kind `stylesheet` in its sheet (fields plus owned parts `rule` and `declaration`), all `word_written`, built by the module's own words through `Stylesheet::new`, with a row that proves a generic create cannot store an unchecked sheet. Not this repo; named here so it is not lost.
- [ ] Row for `fs-format-css` (not this repo): declarations and rules of the 3D look, `--fs-scene-*` custom properties and `.fs-scene-*` classes, round-trip unchanged (`read(write(x)) == x`).
- [ ] Release: the first tag after the CSS reader exists and the index run; no tag before.
- [ ] The CI callers are copied from the geometry repo with its tool pin: bring the pin to the current round at the next pin round.

## Rules this repo keeps
1. No parser, no theme logic, no kind declaration, no file or network access.
2. A ceiling can only be lowered by a caller; the defaults are the code ceilings.
3. A refusal names a closed cause, never the refused text.
