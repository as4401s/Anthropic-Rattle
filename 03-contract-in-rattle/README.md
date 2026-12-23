# 03: A contract in Rattle

| File | Contents | Who reads it |
|---|---|---|
| [`src/lib.rt`](src/lib.rt) | the function and its promise, the `ensures` line | a person |
| [`specs/Lib.antt`](specs/Lib.antt) | the meaning of `larger`, used by the promise | a person |
| [`proofs/Lib.antt`](proofs/Lib.antt) | the proof | the checker |

- `#[total]`: the function never panics and always finishes.
- `ensures { ... }`: what holds when the function returns.
- `result`: the value that the function returns.
- `≡`: equals.

The code comes from Anthropic's Rattle repository, reduced to one function. It follows [the guide](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md) and was not built for the video, because building the Rattle compiler takes four to six hours on 12 cores with 32 GiB of memory. To build it, set up the compiler as Rattle's README describes, place this folder in a Bazel module that depends on `rattle` (see `rattle/tests/outside` in Anthropic's repository), and run `bazel build //:larger`.
