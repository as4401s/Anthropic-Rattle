# The middle, repaired

Chapter 6 of the video. `low + (high - low) / 2` fits into 32 bits, and it lies between `low` and `high`.

```sh
antt check Lib.antt
```

Expected output (exit code 0):

```text
Lib.antt: 2 declaration(s) admitted, 0 rejected, 0 with holes
```

**Try it:** Replace `2 ^ 32` by `2 ^ 64`.
