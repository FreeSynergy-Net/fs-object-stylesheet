# fs-object-stylesheet

The value of a stylesheet for FreeSynergy: rules, selectors, declarations and a closed set of at-rules (`@media`, `@font-face`, `@keyframes`, `@property`, `@supports`), with compiled ceilings and one checked constructor (`Stylesheet::new`). No parser (that is `fs-format-css`), no kind declaration (the module that stores themes declares it), no theme logic (that is `fs-operator-theme`). A `url(...)` stays text; nothing is fetched, followed or read.

Written with AI assistance (Claude Sonnet 5.5). Licence: MIT or Apache-2.0.
