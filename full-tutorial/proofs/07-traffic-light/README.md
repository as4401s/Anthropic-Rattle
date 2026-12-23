# A traffic light, first try

Chapter 7 of the video. Three steps of a traffic light lead back to the start. The proof is right, and the checker asks for one more line: `unfolding next`.

```sh
antt check Lib.antt
```

Expected output (exit code 1):

```text
Lib.antt:12:19: TypeMismatch: in `three-steps`: write the line `unfolding next` under the signature, as its one such line: a trial run with it got past this refusal
  `next` does not unfold here: if the body needs it, name it on an `unfolding` line under this declaration's signature (in a `mutual` block: first inside the block; a definition unfolds by itself only if it is marked `abbrev` and unfolds nothing itself; a line can name it in its own module and those below it, and everywhere if it is marked `unfoldable`)
  expected type `next (next (next red)) ≡ red`, but this has type `next (next (next red)) ≡ next (next (next red))`
Lib.antt:11:1: note: a trial run of this declaration was admitted by the kernel. (in `three-steps`)
  That run had the line `unfolding next` under its signature.
  antt tried what this refusal may wait on.
  Nothing of the trial is kept: the declaration stays refused until the line is written.
  Added: `next` (`trafficlight.next`).
  These suffice; fewer may do.
  Each added name stands on that line as this file can write it there.
Lib.antt: 2 declaration(s) admitted, 1 rejected, 0 with holes
```

**Try it:** Add the line under the claim.
