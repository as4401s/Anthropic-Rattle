# Project: zero fails

Chapter 12 of the video. The function that always answers 0 breaks the third promise. It fails on purpose.

```sh
antt check Lib.antt
```

Expected output (exit code 1):

```text
Lib.antt:8:48: TacticRefused: in `zero-full-or-filled`: `omega`: the goal does not follow from what it read. All of that holds, and the goal fails, at `prompt` = 0, `limit` = 1. It read 2 hypotheses about numbers. 1 of them has no atom in common with the goal, directly or through others, and is not absurd by itself. A fact that it needs may stand in no hypothesis: hand it over in the list, `omega h`
  `grind` with the same list may prove it: it also splits on the premise of a hypothesis, opens more records and compares products by their factors
Lib.antt: 0 declaration(s) admitted, 1 rejected, 0 with holes
```

**Try it:** Read the numbers in the message: how much room was left?
