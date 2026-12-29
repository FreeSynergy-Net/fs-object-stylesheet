# Changelog

## 0.1.0

AI-written (Claude Sonnet 5.5). First version: the value of a stylesheet (`Stylesheet`, `Rule`, `Selector`, `Declaration`, `Property`, `AtRule`, `AtKind`: `@media`, `@font-face`, `@keyframes`, `@property`, `@supports` only), `Limits` (a builder, no long argument list) with compiled ceilings that a caller may only lower (bytes 256 KiB, 4096 rules, 256 at-rules, 16384 declarations, 128 per rule, selector 256, value 1024, property 64, at-rule depth 2; the text bytes of the whole sheet are counted against the byte bound), the closed `StylesheetProblem`, one checked constructor `Stylesheet::new`. Not released.
