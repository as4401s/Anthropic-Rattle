# 04: The real checker

Rattle's proofs are read by a checker named AnTT, pronounced "ant". It builds with ordinary Cargo, so you can try it without the Rattle compiler.

## Build the checker

Run this from the top folder of this repository. It needs x86-64 Linux, Rust, a C compiler and about 9 GiB of memory, and takes about 15 minutes.

```sh
git clone --depth 1 https://github.com/anthropics/rattle
cd rattle/antt
cargo build --release -p antt
cd ../..
export PATH="$PWD/rattle/antt/target/release:$PATH"
```

On a computer with 8 GiB of memory, these settings worked for the video, with stable Rust. They skip one slow optimisation step:

```sh
RUSTUP_TOOLCHAIN=stable CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=64 \
    CARGO_BUILD_JOBS=2 cargo build --release -p antt
```

## A true claim

`x` is at most the larger of `x` and `y`, for every `x` and every `y`.

```sh
(cd 04-real-checker/right && antt check Lib.antt)
```

```text
Lib.antt: 1 declaration(s) admitted, 0 rejected, 0 with holes
```

## A wrong claim

The larger of `x` and `y` is always `y`. The checker rejects it and shows numbers where it fails.

```sh
(cd 04-real-checker/wrong && antt check Lib.antt)
```

```text
Lib.antt:6:26: TacticRefused: in `larger-is-always-y`: `omega`: the goal does not follow
from what it read. All of that holds, and the goal fails, at `x` = 1, `y` = 0, `max x y` = 1.
Lib.antt: 0 declaration(s) admitted, 1 rejected, 0 with holes
```

## A weak promise

A function that always returns 255 keeps the promise "the result is at least x", for every `x` up to 255. The checker accepts it, because the claim is true. Choosing a good promise is still a person's job.

```sh
(cd 04-real-checker/weak && antt check Lib.antt)
```

```text
Lib.antt: 2 declaration(s) admitted, 0 rejected, 0 with holes
```

The outputs above are shortened: the checker also prints which built-in number routines it used.
