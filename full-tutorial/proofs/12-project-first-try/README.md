# Project: first try

Chapter 12 of the video. The prompt plus the granted tokens fit the window. It fails on purpose: a prompt can be larger than its window.

```sh
antt check Lib.antt
```

Expected output (exit code 1):

```text
Lib.antt:11:28: NoProofFound: in `fits`: change the statement, or bring in a hypothesis that rules out the values shown — `grind`: the goal does not follow.
  The hypotheses hold, and the goal fails, where it asks for `prompt + granted prompt wanted limit ≤ limit`, at `granted prompt wanted limit` = `0`, `prompt` = `1`, `compare (suc wanted) (limit - prompt)` = `gt`, `ltb wanted (limit - prompt)` = `false`, `wanted` = `0`, `limit` = `0`, `limit - prompt` = `0`
  (to paste this, add: from Prim.Native.Nat use compare, gt, suc; from std.Bool use false)
Lib.antt: 1 declaration(s) admitted, 1 rejected, 0 with holes
```

**Try it:** Which condition is missing?
