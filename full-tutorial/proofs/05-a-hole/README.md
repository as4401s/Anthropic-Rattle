# A hole

Chapter 6 of the video. A `?` in place of the proof. The checker prints what you know, and the goal that is left.

```sh
antt check --allow-holes Lib.antt
```

Expected output (exit code 0):

```text
Lib.antt:6:35: goal ? in `fits-a-byte`
    a : ℕ
    b : ℕ
    a-small : a ≤ 100
    b-small : b ≤ 100
  ⊢ a + b < 256  (unfolded: suc (a + b) ≤ 256)
    (to paste this, add: from Prim.Native.Nat use suc)
Lib.antt: 0 declaration(s) admitted, 0 rejected, 1 with holes (admitted by their signatures: --allow-holes)
```

**Try it:** Replace the `?` by `omega`.
