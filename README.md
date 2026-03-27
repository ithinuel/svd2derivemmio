# svd2derivemmio

This is a command-line tool which takes in Arm [CMSIS-SVD] files and outputs Rust source code. The Rust source code generated uses the [bitbybit] and [derive-mmio] crates.

It can also be used as a library, in case you want to make your own conversion tool.

[CMSIS-SVD]: https://open-cmsis-pack.github.io/svd-spec/main/index.html
[bitbybit]: https://crates.io/crates/bitbybit
[derive-mmio]: https://crates.io/crates/derive-mmio

## Licence

* Copyright (c) 2026 The svd2derivemmio developers
* Licensed under either [MIT](./LICENSE-MIT) or [Apache-2.0](./LICENSE-APACHE) at
  your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you shall be licensed as above, without any
additional terms or conditions.
