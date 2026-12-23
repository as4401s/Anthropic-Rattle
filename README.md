# Anthropic-Rattle

Code for two WhiskerBrief videos about [Rattle](https://github.com/anthropics/rattle):

- **The one-hour full tutorial**, "Rattle Full Course for Beginners: Prove Your Code Is Right": everything is in [`full-tutorial`](full-tutorial).
- **The short introduction**, "Rattle: Anthropic's New Language That Proves Code": folders 01 to 06.

[Rattle](https://github.com/anthropics/rattle) is a Rust-like programming language that Anthropic released on 17 December 2026 as a research preview. A function carries a promise, called a *contract*. A program called a *checker* reads a proof that the promise holds for every input.

| Folder | What it shows | What you need |
|---|---|---|
| [`full-tutorial`](full-tutorial) | The full tutorial: 23 proof files for the real checker, 8 Rust programs, Rattle listings, and the token budget project | Rust, and a copy of Anthropic's repository |
| [`01-tests-vs-proof`](01-tests-vs-proof) | Three tests cover 3 of 65,536 input pairs | Rust |
| [`02-weak-contract`](02-weak-contract) | A useless function that keeps a weak promise | Rust |
| [`03-contract-in-rattle`](03-contract-in-rattle) | A function, its contract, its specification and its proof, in Rattle | Rattle's compiler |
| [`04-real-checker`](04-real-checker) | The real proof checker accepts a true claim and rejects a wrong one | Rust, and a copy of Anthropic's repository |
| [`05-first-program`](05-first-program) | An ordinary Rust program, and the one extra line that makes it a Rattle program | Rust |
| [`06-parser-gap`](06-parser-gap) | Two almost identical programs: Rattle's proven parser accepts one and rejects the other | reading only |

Start with folders 01 and 02. They run with ordinary Rust in a few seconds.

## What was run

- **Run for the videos, with the output in each README:** folders 01, 02, 04 and 05, and all proofs and Rust programs in `full-tutorial`.
- **Follows Anthropic's guide, and was not built for the video:** folder 03. Building the Rattle compiler takes four to six hours on 12 cores with 32 GiB of memory, according to its README.
- **Reported by Modestas Valauskas and checked against the released rules by reading them:** folder 06.

## Good to know

Anthropic calls Rattle a research preview. It is not security audited, it has known holes, and it is not meant for production.

## Sources

- Anthropic, [Rattle repository](https://github.com/anthropics/rattle), its [guide](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md) and its [threat model](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md)
- Modestas Valauskas, [Bugs in a verified parser](https://modulovalue.com/blog/bugs-in-a-verified-parser/), 19 December 2026

## Licenses

Folders 03 and 05, and `full-tutorial/rattle-examples`, contain code from Anthropic's Rattle repository, under the [Apache License 2.0](LICENSES/Apache-2.0.txt) with its [notice](LICENSES/NOTICE-Rattle.txt). This is an independent teaching repository. It is not affiliated with Anthropic.
