# 01: Tests check a few inputs

The function `max` takes two numbers from 0 to 255, so it has 256 × 256 = 65,536 pairs of inputs. Three tests look at three of them.

```sh
cargo run --release
```

Output:

```text
tests passed: 3 of 3
pairs in total: 65536
share the tests cover: 0.005 %
pairs that keep the promise: 65536 of 65536
```

Checking every pair works here because the numbers are small. With two 64-bit numbers there are about 3.4 × 10³⁸ pairs, far too many to try. A proof covers them all at once.
