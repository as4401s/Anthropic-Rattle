# The middle bug

Chapter 6 of the video. `low + high` fits into 32 bits. It is wrong on purpose: the checker finds the numbers where the sum gets too large.

```sh
antt check Lib.antt
```

Expected output (exit code 1):

```text
Lib.antt:5:35: TacticRefused: in `sum-fits`: `omega`: the goal does not follow from what it read. All of that holds, and the goal fails, at `low` = 2147483648, `high` = 2147483648. It read 2 hypotheses about numbers. A fact that it needs may stand in no hypothesis: hand it over in the list, `omega h`
  `grind` with the same list may prove it: it also splits on the premise of a hypothesis, opens more records and compares products by their factors
Lib.antt: 0 declaration(s) admitted, 1 rejected, 0 with holes
```

**Try it:** Compare it with folder 11.
