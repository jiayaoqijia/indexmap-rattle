# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `indexmap`

Copyright (c) 2016--2017, under the [Apache License 2.0](licenses/indexmap/LICENSE-APACHE) or the
[MIT license](licenses/indexmap/LICENSE-MIT), at your choice. The crate names no holder of the copyright. Its
[repository](https://github.com/indexmap-rs/indexmap) lists who wrote it.

| Files | Follow |
|:--|:--|
| `map.rt`, `entry.rt`, `set.rt`, `iter.rt` and `building.rt` in `indexmap/src` | The interface of version 2.15.0, in its `src/map.rs`, `src/set.rs` and the folders beside them: the names, the signatures and what each function does |

The code inside is new. Like the crate, it has a `Vec` of entries and a hash table of their numbers. The crate takes
its table from `hashbrown`, and this one has its own.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
