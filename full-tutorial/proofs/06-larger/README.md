# Two facts about `larger`

Chapter 7 of the video. The larger of two numbers is at least `x`, and it is one of the two inputs. `grind` splits into cases.

```sh
antt check Lib.antt
```

Expected output (exit code 0):

```text
Lib.antt: 3 declaration(s) admitted, 0 rejected, 0 with holes
```

**Try it:** Add a claim: `y ≤ larger x y`.
