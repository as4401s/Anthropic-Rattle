# 02: A proof is as good as its promise

`always_255` ignores its inputs and returns 255. It keeps the weak promise "the result is at least x" for every pair. The full promise, "the result equals the larger of x and y", exposes it.

```sh
cargo run --release
```

Output:

```text
weak promise, max:        65536 of 65536 pairs
weak promise, always_255: 65536 of 65536 pairs
full promise, max:        65536 of 65536 pairs
full promise, always_255:   511 of 65536 pairs
```

The 511 pairs are the ones where x or y is 255. The folder [`04-real-checker/weak`](../04-real-checker/weak) shows Rattle's own checker accepting the weak promise.
