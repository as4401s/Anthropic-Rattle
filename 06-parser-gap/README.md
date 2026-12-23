# 06: A gap in a proven parser

Rattle's parser, the part that reads source code, comes with a proof. On 19 December 2026, Modestas Valauskas [reported three programs](https://modulovalue.com/blog/bugs-in-a-verified-parser/) that it rejects by accident. This folder shows the first one.

| File | Hint in front of | Result |
|---|---|---|
| [`accepted.rt`](accepted.rt) | the number `1` | accepted |
| [`rejected.rt`](rejected.rt) | the character `'a'` | rejected |

## Why it happens

The written rules live in [`Hints.antt`](https://github.com/anthropics/rattle/blob/main/rattle/compiler/syntax/specs/Hints.antt). While the rule `after_bracket` looks for the closing `]` of a hint, it first asks `at_stray`. One part of that test, `at_prefix`, also looks at the *next* token. When a quoted value such as `'a'` follows the `]`, the test says "stray", and the hint is refused.

The proof is right: the parser does what the rules say. The rules say something their authors did not intend. That is why a person still has to read them.

The results in the table are from the original report. The explanation was checked by reading the rule file. The author notes that a community fork has since fixed this case.
