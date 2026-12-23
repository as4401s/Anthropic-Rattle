# A claim about every number

Chapter 6 of the video. For every whole number `n`, `n ≤ n + 1`. The tactic `omega` finds the proof.

```sh
antt check Lib.antt
```

Expected output (exit code 0):

```text
Lib.antt: 1 declaration(s) admitted, 0 rejected, 0 with holes
```

**Try it:** Turn the claim around: `n + 1 ≤ n`. Which number does the checker show?
