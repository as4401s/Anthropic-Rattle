# The same claim, with a condition

Chapter 6 of the video. If `a` and `b` are at most 100, then their sum is below 256.

```sh
antt check Lib.antt
```

Expected output (exit code 0):

```text
Lib.antt: 1 declaration(s) admitted, 0 rejected, 0 with holes
```

**Try it:** How large may the two limits get before the claim fails?
