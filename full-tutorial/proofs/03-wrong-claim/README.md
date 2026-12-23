# A wrong claim

Chapter 6 of the video. The sum of two whole numbers is below 256. It is wrong on purpose, and the checker shows an example where it fails.

```sh
antt check Lib.antt
```

Expected output (exit code 1):

```text
Lib.antt:4:19: TacticRefused: in `fits-a-byte`: `omega`: the goal does not follow from what it read. All of that holds, and the goal fails, at `a` = 256, `b` = 0. It read 0 hypotheses about numbers. A fact that it needs may stand in no hypothesis: hand it over in the list, `omega h`
  `grind` with the same list may prove it: it also splits on the premise of a hypothesis, opens more records and compares products by their factors
Lib.antt: 0 declaration(s) admitted, 1 rejected, 0 with holes
```

**Try it:** Compare it with folder 04.
