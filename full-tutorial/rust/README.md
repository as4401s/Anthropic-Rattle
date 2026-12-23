# The Rust programs

Each file is one small program. You need [Rust](https://rustup.rs).

## overflow.rs

Chapter 2. 200 + 100 in a u8.

```sh
rustc overflow.rs && ./overflow 200 100
```

Expected output (debug build):

```text
thread 'main' panicked at overflow.rs:3:5:
attempt to add with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```sh
rustc -O overflow.rs && ./overflow 200 100
```

Expected output (release build):

```text
200 + 100 = 44
```

## middle.rs

Chapter 2. The middle of two positions.

```sh
rustc middle.rs && ./middle
```

Expected output:

```text
low and high:  2147483648
(low + high) / 2 gives       0
low + (high - low) / 2 gives 2147483648
```

## moved_error.rs

Chapter 4. Using a value after it moved: this one stops with an error on purpose.

```sh
rustc moved_error.rs && ./moved_error
```

The compiler stops here, and prints more lines around this one:

```text
error[E0382]: borrow of moved value: `prompt`
```

## ownership.rs

Chapter 4. One owner at a time, and borrowing.

```sh
rustc ownership.rs && ./ownership
```

Expected output:

```text
3 words: explain proofs simply
```

## change.rs

Chapter 4. Lending a value for changing.

```sh
rustc change.rs && ./change
```

Expected output:

```text
[4, 12, 30]
```

## option.rs

Chapter 4. Some or None.

```sh
rustc option.rs && ./option
```

Expected output:

```text
found 12
```

## count_above.rs

Chapter 4 and 10. A loop, and its invariant at every step.

```sh
rustc count_above.rs && ./count_above
```

Expected output:

```text
count 0 + still above 2 = 2   left: [4, 12, 30]
count 0 + still above 2 = 2   left: [12, 30]
count 1 + still above 1 = 2   left: [30]
count 2 + still above 0 = 2   left: []
count_above returns 2
```

## budget.rs

Chapter 12. The token budget in plain Rust; the third call shows the bug.

```sh
rustc budget.rs && ./budget
```

Expected output (debug build):

```text
500
96

thread 'main' panicked at budget.rs:3:16:
attempt to subtract with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```sh
rustc -O budget.rs && ./budget
```

Expected output (release build):

```text
500
96
500
```
