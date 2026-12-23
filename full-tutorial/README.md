# Rattle: the full tutorial

Code for the one-hour video **"Rattle Full Course for Beginners: Prove Your Code Is Right"**, by WhiskerBrief. It starts from zero: why proofs are useful, the Rust you need, contracts, your first proofs, lists, loops, and a small project about the token budget of an AI model.

## Set up the checker

All proofs here run on AnTT, the real proof checker of Anthropic's Rattle. Its name is pronounced "ant". You need x86-64 Linux, Rust and a C compiler. Run this from the top folder of this repository:

```sh
git clone --depth 1 https://github.com/anthropics/rattle
cd rattle/antt
cargo build --release -p antt
cd ../..
export PATH="$PWD/rattle/antt/target/release:$PATH"
```

With 8 GB of memory, these settings skip one slow step:

```sh
RUSTUP_TOOLCHAIN=stable CARGO_PROFILE_RELEASE_LTO=off CARGO_BUILD_JOBS=2 \
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS=64 cargo build --release -p antt
```

Then go into any proof folder and run the checker:

```sh
cd full-tutorial/proofs/01-first-fact
antt check Lib.antt
```

## The proofs

| Folder | Chapter | What it shows | The checker says |
|---|---|---|---|
| [`01-first-fact`](proofs/01-first-fact) | 6 | Two plus two is four | accepted |
| [`02-every-number`](proofs/02-every-number) | 6 | A claim about every number | accepted |
| [`03-wrong-claim`](proofs/03-wrong-claim) | 6 | A wrong claim | rejected, on purpose |
| [`04-with-a-condition`](proofs/04-with-a-condition) | 6 | The same claim, with a condition | accepted |
| [`05-a-hole`](proofs/05-a-hole) | 6 | A hole | one hole left |
| [`06-larger`](proofs/06-larger) | 7 | Two facts about `larger` | accepted |
| [`07-traffic-light`](proofs/07-traffic-light) | 7 | A traffic light, first try | rejected, on purpose |
| [`07b-traffic-light-fixed`](proofs/07b-traffic-light-fixed) | 7 | A traffic light, repaired | accepted |
| [`08-lists`](proofs/08-lists) | 8 | Counting in a list, and induction | accepted |
| [`09-loop-invariant`](proofs/09-loop-invariant) | 10 | A loop invariant | accepted |
| [`10-middle-wrong`](proofs/10-middle-wrong) | 6 | The middle bug | rejected, on purpose |
| [`11-middle-right`](proofs/11-middle-right) | 6 | The middle, repaired | accepted |
| [`12-project-first-try`](proofs/12-project-first-try) | 12 | Project: first try | rejected, on purpose |
| [`13-project-two-promises`](proofs/13-project-two-promises) | 12 | Project: two promises | accepted |
| [`14-project-full-promise`](proofs/14-project-full-promise) | 12 | Project: the full promise | accepted |
| [`15-project-zero-fails`](proofs/15-project-zero-fails) | 12 | Project: zero fails | rejected, on purpose |
| [`16-even`](proofs/16-even) | 11 | A type that keeps a rule | accepted |
| [`17-weak-max`](proofs/17-weak-max) | 5 | A weak promise | accepted |
| [`e1-minus-one`](proofs/e1-minus-one) | 6 | Exercise 1 | rejected, on purpose |
| [`e1-solution`](proofs/e1-solution) | 6 | Exercise 1, solution | accepted |
| [`e2-halves-solution`](proofs/e2-halves-solution) | 7 | Exercise 2, solution | accepted |
| [`e3-sum-solution`](proofs/e3-sum-solution) | 8 | Exercise 3, solution | accepted |
| [`e4-sum-invariant-solution`](proofs/e4-sum-invariant-solution) | 10 | Exercise 4, solution | accepted |

An exit code of 0 means that the file is accepted, and 1 means that something is rejected. The checker ends its last line with notes about its cache and its fast arithmetic. The README files leave those notes out.

## The other folders

| Folder | What is inside |
|---|---|
| [`rust`](rust) | The ordinary Rust programs of the video, with their output |
| [`rattle-examples`](rattle-examples) | Listings in Rattle itself: contracts, a loop with its invariant, and types with rules |
| [`project`](project) | The token budget, written in Rattle |

## What was run

- **Run for the video:** every file in `proofs` with the real checker, and every file in `rust`. The outputs in the README files are the recorded ones.
- **From Anthropic's repository and guide:** the listings in `rattle-examples`.
- **`project`:** compiled with the small first compiler that Anthropic uses to build Rattle, with proofs switched off, and run: the exit code is 96. The promises themselves are proved in `proofs/13` and `proofs/14`, for the same function written in AnTT.

## Five words to remember

- **contract**: the promise of a function. `requires` asks something of the caller, `ensures` promises something about the result.
- **proof**: a reason that a program can check.
- **tactic**: a small program inside the checker that searches for a proof, such as `omega` or `grind`.
- **induction**: a proof for every list, from two small proofs: the empty list, and one more item.
- **invariant**: a fact that holds before a loop, and after every step of it.
