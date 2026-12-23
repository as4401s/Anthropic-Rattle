# Exercise 1

Chapter 6 of the video. For every `n`, `n - 1 < n`. Is it true? Which condition repairs it?

```sh
antt check Lib.antt
```

Expected output (exit code 1):

```text
Lib.antt:4:13: TacticRefused: in `smaller`: `omega`: the goal does not follow from what it read. All of that holds, and the goal fails, at `n` = 0, `n - 1` = 0. It read 0 hypotheses about numbers. A fact that it needs may stand in no hypothesis: hand it over in the list, `omega h`
  `grind` with the same list may prove it: it also splits on the premise of a hypothesis, opens more records and compares products by their factors
Lib.antt: 0 declaration(s) admitted, 1 rejected, 0 with holes
```

**Try it:** The solution is in `e1-solution`.
