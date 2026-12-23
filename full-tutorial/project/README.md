# The token budget in Rattle

Chapter 12 of the video. `new_tokens` decides how many new tokens an AI model may write, when its window has a limit.

- `requires { prompt ≤ limit }`: the caller proves that the prompt fits.
- `ensures { prompt + result ≤ limit }`: the window always holds everything.
- `ensures { result ≤ wanted }`: the answer is at most the wish.

`main` asks for 500 new tokens after a prompt of 4,000, in a window of 4,096. The answer, 96, is the exit code of the program.

The proofs behind these promises are in [`../proofs/13-project-two-promises`](../proofs/13-project-two-promises) and [`../proofs/14-project-full-promise`](../proofs/14-project-full-promise).

To build it with the full toolchain, start from Anthropic's [`tests/outside`](https://github.com/anthropics/rattle/tree/main/rattle/tests/outside) example. Exercise: add the third promise, `ensures { (result ≡ wanted) ⊎ (prompt + result ≡ limit) }`.

## The run

For the video, this file was compiled with the small first compiler from Anthropic's repository, with proofs switched off.

```sh
./budget; echo $?
```

```text
96
```
