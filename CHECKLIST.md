# fs-object-stylesheet: checklist

Origin: ruling 13071, R1 and R6. The object kind `stylesheet`: what the CSS reader `fs-format-css` produces, and what the token operator `fs-operator-theme` reads.

- [ ] Shape row first: the kind's value type (rules, selectors, declarations, at-rules as closed data, custom properties kept by name), its marking, sight and AI ceiling, its refusal words; one value type for both the reader and the operator.
- [ ] The checked constructor is the only way to make a stylesheet (bounds as compiled ceilings that a caller may only lower: rules, nesting depth, bytes).
- [ ] The kind declaration with its golden row (marking, sight, AI ceiling, `VERSION`), like the other value kinds.
- [ ] Text form (so the object contract can store it): the canonical CSS text of the stylesheet; `make` refuses what the reader refuses.
- [ ] No parser in this repo: parsing is `fs-format-css`; no theme logic: that is `fs-operator-theme`.
