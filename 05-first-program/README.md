# 05: From Rust to Rattle with one line

`bank.rt` is one of Anthropic's own test programs. It is an ordinary Rust program with one extra line at the top:

```rust
#![dialect(Rust)]
```

With that line, Rattle proves that the program uses memory safely, with no contract. The proof is about safety. It leaves open whether the program panics, or prints the right answer.

`bank.rs` is the same program without the extra line, so ordinary Rust can run it:

```sh
rustc --edition 2021 bank.rs -o bank
./bank
```

```text
transfer failed: needed 900.00 but had 55.25
transfer failed: no account with id 7
moved 0.05 from #2 to #1
#1 Ines        95.30
#2 Tomas       55.20
total: 150.50
```

This equals `expected.txt`, the output that Anthropic's own test expects from Rattle.
