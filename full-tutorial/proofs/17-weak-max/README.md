# A weak promise

Chapter 5 of the video. A function that always returns 255 keeps the promise "the result is at least x". The proof is right, and the promise is too weak.

```sh
antt check Lib.antt
```

Expected output (exit code 0):

```text
Lib.antt: 2 declaration(s) admitted, 0 rejected, 0 with holes
```

**Try it:** Write a promise that this function breaks.
