# A loop invariant

Chapter 10 of the video. The three facts behind the loop of `count_above`: the invariant holds at the start, each step keeps it, and at the end it gives the answer.

```sh
antt check Lib.antt
```

Expected output (exit code 0):

```text
Lib.antt: 5 declaration(s) admitted, 0 rejected, 0 with holes
```

**Try it:** Leave out the second half of the invariant. What still works?
