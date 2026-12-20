<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">indexmap-rattle</h1>

<p align="center">
  <strong>A hash map and a hash set that keep the order of insertion, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/indexmap-rs/indexmap"><code>indexmap</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20indexmap%202.15.0-430%2C020%20calls-blue" alt="tested against indexmap 2.15.0: 430,020 calls" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/indexmap-rs/indexmap"><img src="https://img.shields.io/badge/port%20of-indexmap-dea584?logo=rust&amp;logoColor=white" alt="port of: indexmap" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

An `IndexMap` is a hash map that remembers in which order its keys came in. Each pair has an index, from 0 up. So a
pair is found by its key or by its index, and a loop over the map goes in the order of insertion, whatever the hashes
are. An `IndexSet` does the same for single items.

```rust
use indexmap::{IndexMap, IndexSet};

let mut stock = IndexMap::new();
stock.insert("pear", 3);
stock.insert("apple", 5);
stock.insert("fig", 2);
assert!(stock.insert("pear", 4) == Some(3));  // a known key keeps its place
assert!(stock.get("apple") == Some(&5));

for (name, count) in &stock {  // pear, apple, fig
    println!("{name}: {count}");
}
assert!(stock.get_index_of("fig") == Some(2));
assert!(stock.get_index(0) == Some((&"pear", &4)));

let mut seen = IndexSet::from([30, 10, 30, 20]);
assert!(!seen.insert(10));  // it's there already
assert!(seen.get_index_of(&20) == Some(2));
```

| Claim | Basis |
|:--|:--|
| Each function does what its contract says, with any hasher that gives a key the same hash each time, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| It behaves as the Rust crate does, on 430,020 random calls | **Tested** |
| With the same hash, it's faster than the Rust crate in most benchmarks, and slower at looking up keys that a large map doesn't have | **Measured**, on one machine |
| How long a call takes, how much memory it uses, and what its timing gives away | **No claim** |

**Related work.** Rattle's standard library has a
[`HashMap`](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/std/src/collections/hash_map.rt)
with contracts of its own. It has no order and no indices. A search of GitHub found no other map in Rattle that keeps
the order of insertion.

## Features

- **Proved for every `K` and `V`**: each function does what its contract says, for all inputs and not only for tested
  ones.
- **Proved for every steady hasher**: if all keys get the same hash, the map is slow and still right.
- **No `unsafe`**: the map is a `Vec` of entries and a `Vec` of numbers.
- **Every call ends**, and none panics but those that [say so](#what-is-proved), if your keys' `==`, hash and
  order, your hasher, your closures and your destructors do the same.
- **The interface of the Rust crate's `IndexMap` and `IndexSet`**, without [some parts](#what-is-missing).
- **Proved laws for callers**, such as that a key which was just inserted is found, and that the others are as before.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/indexmap-rattle.git
cd indexmap-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, which needs Rust 1.85 or later, and replay
# them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/indexmap.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/indexmap.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take one minute more on 32 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "indexmap_rattle")
local_path_override(module_name = "indexmap_rattle", path = "../indexmap-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@indexmap_rattle//indexmap",
    ],
)
```

**Your own type as a key** needs an `Eq` and a `Hash` with laws, since the proofs rest on them. In a `.rt` file that is
what `#[derive(PartialEq, Eq, Hash)]` gives. In a plain `.rs` file, where these names mean traits without laws, add
this line, which a generic function over the keys needs too:

```rust
use std::lang::rust::native::{Eq, Hash, PartialEq};
```

**Your own hasher** needs the trait `SteadyHasher`, with a proof that it gives a key the same hash each time.
[`tests/vector_test`](tests/vector_test) has one, with a proof of a few lines.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees an `IndexMap`
as the list of its pairs, in order, and an `IndexSet` as the list of its items.
[`Pairs.antt`](indexmap/specs/Pairs.antt), [`Items.antt`](indexmap/specs/Items.antt) and
[`Lists.antt`](indexmap/specs/Lists.antt) say what each function does to that list. This is all of `insert`, with two
notes added:

```
inserted eq key value pairs =
    elim (place (eq key) (keys pairs)) [       -- the index of the first key that is equal, if there is one
      | some i ↦ with_value i value pairs      -- known: a new value, and the old key and its place stay
      | none ↦ pairs ++ [ (key, value) ]       -- new: the pair goes to the end
    ]
```

```mermaid
flowchart LR
    src["<b>indexmap/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>indexmap/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>indexmap/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function of the map | Promise |
|:--|:--|
| `insert`, `insert_full` | A known key keeps its place and gets the new value, and the old one comes back. A new pair goes to the end. Nothing else changes. `insert_full` gives the index too. |
| `entry` with `or_insert`, `or_insert_with`, `or_default` | They lend the value of the key. A key that is new gets the one that is given or made, at the end. What you write goes to this pair only. |
| `get`, `get_full`, `get_key_value`, `get_index_of`, `contains_key` | They find the pair whose key is equal, if there is one. |
| `get_mut`, `get_full_mut`, `get_index_mut` | What you write goes to this pair only. |
| `get_index`, `first`, `last` | They give the pair with that index, if there is one. |
| `swap_remove` and its three variants | They take out that pair, and the last one takes its place. |
| `shift_remove` and its three variants | They take out that pair, and the later ones move down by one. |
| `pop`, `truncate`, `clear` | Only the last pair, those after the first `len`, or all of them go. |
| `retain` | The closure sees each pair once, in order. The pairs stay for which it says `true`, with the values that it leaves. |
| `swap_indices`, `move_index`, `reverse` | Two pairs change places, one pair goes to another index and those between move by one, or all pairs turn around. The first two panic only if an index is too large. |
| `shift_insert` | It does what `insert` does, and then moves the pair to the index. It panics only if the index is too large. |
| `sort_keys` | The same pairs are there, in the order of their keys. |
| `map[&key]` | It gives the value, and panics only if the key is missing. |
| `from`, `collect` | The map is what inserting the pairs one after another gives. |
| `extend` | It inserts some pairs one after another, so no key changes its index. Rattle's trait can't say there which pairs the iterator gives. |
| `iter`, `keys`, `values`, `into_iter` | They give each pair, key or value once, in order or from the end. Their `len` is exact. |
| `with_capacity`, `reserve` | The map has the same pairs as without them. |
| `laws` | It does nothing, and tells your proof that no two keys of a map are equal. |

The functions of the set promise the same about its items. `insert` there says whether the item is new, and keeps the
old one if it isn't. `swap_take` and `shift_take` give the item that goes.

The hash table finds every key that is there and no other, nothing overflows, and nothing reads outside its memory.
[`indexmap/specs/Lemmas.antt`](indexmap/specs/Lemmas.antt) has laws for callers. [`example`](example) uses them to
prove that an index may stand for its key: a function that gives numbers to keys gives each key one number, and never
changes it.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in `map.rt`, `entry.rt`, `set.rt`, `iter.rt` and `building.rt` in
  [`indexmap/src`](indexmap/src), and the 159 lines of `Lists.antt`, `Pairs.antt` and `Items.antt`.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, how much memory it uses or what can be learnt from its timing. A
program can still end because it has no stack or heap left. Nor do the contracts say that pairs are dropped when they
go. The tests count that.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list. RustSec lists no advisory for the Rust crate.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,379 | 723 | 4,900 |

Most of the proof is about the hash table: that a search finds an entry's number wherever others were put and taken out,
that it ends, and that the table still has the right numbers after entries changed places. A reader can skip that,
since the build checks it. The contracts and the specification have to be read.

## Design

The pairs are in one `Vec`, in order, each with the hash of its key. So the index of a pair is its place there, and a
loop over the map just goes through the `Vec`. A hash table beside it finds the index of a key:

- **A ring of slots**, as many as a power of two. The low bits of a hash say where its search starts, and the search
  goes on to the next slot until it finds the key or an empty slot. At most five of eight slots are ever filled.
- **A slot is one number of 64 bits.** Its low bits are the entry's index, as many as it takes to count the slots, and
  the others are the high bits of the hash. So a search looks at an entry only if these bits agree.

```mermaid
flowchart LR
    key(["'fig'<br/>hash …a4<b>6</b>"]) -- "the low bits say: slot 6" --> s6
    subgraph table["hash table, 8 slots"]
        direction LR
        s5["5<br/>empty"]
        s6["<b>6</b><br/>…13 | <b>0</b>"] -- "other high bits:<br/>the next slot" --> s7["<b>7</b><br/>…a4 | <b>2</b>"]
        s7 -.-> s0["0<br/>empty"]
        s1["1<br/>…5c | <b>1</b>"]
    end
    subgraph entries["entries, a Vec in order"]
        direction LR
        e0["<b>0</b><br/>'pear', 4"] ~~~ e1["<b>1</b><br/>'apple', 5"] ~~~ e2["<b>2</b><br/>'fig', 2"]
    end
    s7 -- "the same high bits:<br/>compare the key" --> e2
    classDef found fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef passed fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class s7,e2 found
    class s6 passed
```

If an entry goes, its slot becomes empty if the next one is. Otherwise it gets a mark, so that a search goes on there,
and a later `insert` may use it again. `swap_remove` then tells the table the new index of the entry that was last, and
`shift_remove` the new index of each entry that moved down.

`retain` and the functions that change the order work on the `Vec`, and then fill the table anew with the hashes that
the entries have. Only `swap_indices` just changes two numbers in it, and `retain` leaves it alone if all pairs stay.

An `IndexSet` is an `IndexMap` whose values are empty.

The Rust crate has the same two parts. It takes its table from `hashbrown`, which keeps 7 bits of each hash
apart and compares 16 of them at a time with SIMD.

## API

| Part | `IndexMap` |
|:--|:--|
| Create | `new`, `with_capacity`, `with_hasher`, `with_capacity_and_hasher`, `Default`, `From<[(K, V); N]>`, `FromIterator` |
| Size | `len`, `is_empty`, `reserve`, `truncate`, `clear` |
| Add | `insert`, `insert_full`, `shift_insert`, `Extend`, and `entry` with `or_insert`, `or_insert_with`, `or_default`, `key` and `index` |
| Find by key | `get`, `get_mut`, `get_full`, `get_full_mut`, `get_key_value`, `get_index_of`, `contains_key`, `map[&key]` |
| Find by index | `get_index`, `get_index_mut`, `first`, `last` |
| Remove | `swap_remove`, `shift_remove`, each also as `_entry`, `_full` and `_index`, `pop` and `retain` |
| Order | `swap_indices`, `move_index`, `reverse`, `sort_keys` |
| All pairs | `iter`, `keys`, `values`, `into_iter`, `for` over `&map` and `map` |

| Part | `IndexSet` |
|:--|:--|
| Create | `new`, `with_capacity`, `with_hasher`, `with_capacity_and_hasher`, `Default`, `From<[T; N]>`, `FromIterator` |
| Size | `len`, `is_empty`, `reserve`, `truncate`, `clear` |
| Add | `insert`, `insert_full`, `shift_insert`, `Extend` |
| Find | `contains`, `get`, `get_index_of`, `get_index`, `first`, `last` |
| Remove | `swap_remove`, `swap_take`, `swap_remove_index`, `shift_remove`, `shift_take`, `shift_remove_index`, `pop`, `retain` |
| Order | `swap_indices`, `move_index`, `reverse`, `sort` |
| All items | `iter`, `into_iter`, `for` over `&set` and `set` |

A key can be looked up by what it borrows as, such as a `String` by a `&str`.

This counts how often each word comes, and keeps those that come twice, in alphabetical order:

```rust
let mut counts = IndexMap::new();
for word in ["to", "be", "or", "not", "to", "be"] {
    let count: &mut u32 = counts.entry(word).or_insert(0);
    *count = count.saturating_add(1);
}
counts.sort_keys();
counts.retain(|_, count| *count > 1);
```

### What is missing

- **Of an entry**: `and_modify`, `insert_entry`, `or_insert_with_key`, and a `match` on `Occupied` and `Vacant`. Here
  an `Entry` is a struct.
- **Of the order**: the other sorts, such as `sort_by`, `sort_unstable_keys` and `sort_by_cached_key`, and
  `insert_sorted`, `insert_before`, `replace_index` and the searches in a sorted map.
- **Of the set**: the operations on two sets, such as `union` and `is_subset`, and `replace`, `get_full`,
  `swap_remove_full` and `shift_remove_full`.
- **Of both**: `iter_mut` and `values_mut`, slices, `drain`, `splice`, `split_off`, `append`, `extract_if`,
  `map[index]`, `get_disjoint_mut`, `capacity`, `hasher`, `shrink_to_fit`, `Clone`, `Debug`, `==`, and the features for
  `rayon`, `serde` and others.
- **A hasher with random keys.** The one here has a fixed seed, so someone who picks the keys can give many of them the
  same hash and make the map slow. The Rust crate's default hasher has a random seed. Don't use keys that an attacker
  picks.
- **Two savings.** The functions that remove pairs free no memory of the table. `move_index` takes time for every pair
  of the map, and in the Rust crate only for those between the two places.

## Use it with an AI model

[`skills/indexmap-rattle`](skills/indexmap-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/indexmap-rattle
/plugin install indexmap-rattle@indexmap-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/indexmap-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Give each name a number in the order in which they come, and prove that no number ever changes.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`indexmap/src`](indexmap/src) | The code, with its contracts: the map, the set, the entries, the hash table and the iterators |
| [`indexmap/specs`](indexmap/specs) | The definitions that the contracts use, and laws for callers |
| [`indexmap/proofs`](indexmap/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 430,020 random calls, on maps and sets of up to 300 keys. After each it compares the
answer and every pair in its order with those of the Rust crate 2.15.0. It does so three times: with Rattle's own
hasher, with a bad hasher that starts every search at the same slot, and with strings as keys, which are looked up by
`&str`. The last one skips the iterators and the calls that only read by index. The test also counts the drops of
`Rc`s. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-seven planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a new number goes one slot further than a search looks
- a slot that gets filled isn't counted
- a slot is emptied in the middle of another key's search
- a mark counts as an empty slot
- the new table is too small for the entries
- a search compares only the hashes, and not the keys
- a search for a free slot ends at a mark, and misses the key behind it
- `insert` leaves the old value of a known key
- the last entry moves to another place, and the table isn't told
- the table isn't told about the last of the entries that move down
- `pop` takes the number of the first entry out of the table
- `truncate` leaves one pair too many
- `insert` gives a new entry another hash than its key has
- `entry` does the same
- `get_index` goes one past the end
- `last` gives the pair before the last one
- `contains_key` says the opposite
- `swap_remove` moves the later pairs down
- `shift_remove` moves the last one to the empty place
- a map with one pair passes for an empty one
- `values` starts from the end
- `from` leaves out the last pair
- a hasher with random keys passes for a steady one
- `swap_indices` moves one pair instead
- two pairs change places, and the table is told only half of it
- `move_index` goes from the new place to the old one
- `move_index` takes an index that is one too large
- `shift_insert` leaves the pair at the end
- `retain` keeps the pairs that should go
- `retain` takes pairs out, and the table isn't told
- `reverse` doesn't tell the table
- `sort_keys` starts with the largest key
- `or_insert` lends the value of the first pair
- `index` of an entry gives 0 for a new key
- the set's `insert` says the opposite
- the set's `swap_remove` moves the later items down
- the set's `retain` keeps every item

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it, or the contract of a part inside.

</details>

## Benchmarks

Nanoseconds for one step, with keys and values of 8 bytes, and the lower the better. `Rust` is `indexmap` 2.15.0,
compiled by rustc 1.97 with LTO. As it comes, its hash is SipHash, which is slow and resists an attacker who picks the
keys. In the next columns it has the hash that this crate has, so that only the maps differ, and in the last one also
`-C target-feature=+avx2`, which Rattle always assumes.

With 1,000 pairs:

| | This crate | Rust, as it comes | Rust, the same hash | The same with AVX2 |
|:--|--:|--:|--:|--:|
| `get`, the key is there | **3.90** | 12.6 | 4.28 | 4.14 |
| `get`, the key isn't there | 3.52 | 11.8 | 3.19 | **2.95** |
| `iter`, for each pair | **0.29** | 0.38 | 0.38 | 0.31 |
| `insert` into a new map, for each pair | **10.2** | 31.4 | 22.8 | 21.6 |
| The same, `with_capacity` | **6.48** | 16.1 | 9.49 | 8.40 |
| `insert`, the key is there | **5.64** | 17.0 | 10.5 | 10.5 |
| `swap_remove`, then `insert` | **15.7** | 40.4 | 24.0 | 23.3 |
| `swap_remove` of the oldest, then `insert` of a new key | **33.6** | 55.2 | 41.0 | 37.5 |
| `pop`, then `insert` | **8.14** | 23.8 | 24.2 | 24.1 |
| `entry` with `or_insert`, the key is there | **3.98** | 13.4 | 5.10 | 4.90 |
| `retain` half, `insert` as many, for each pair | **4.33** | 10.5 | 7.31 | 6.51 |
| Move a tenth, then `sort_keys`, for each pair | **17.2** | 22.3 | 20.8 | 20.7 |
| `shift_remove`, then `insert` | **987** | 1,563 | 1,579 | 1,377 |

With 1,000,000 pairs:

| | This crate | Rust, as it comes | Rust, the same hash | The same with AVX2 |
|:--|--:|--:|--:|--:|
| `get`, the key is there | **42.1** | 120 | 44.2 | 44.7 |
| `get`, the key isn't there | 30.7 | 27.1 | 10.8 | **10.6** |
| `iter`, for each pair | 1.53 | 1.38 | 1.41 | **1.33** |
| `insert` into a new map, for each pair | **49.0** | 197 | 190 | 189 |
| The same, `with_capacity` | **26.1** | 64.1 | 56.9 | 55.4 |
| `insert`, the key is there | **141** | 210 | 204 | 211 |
| `swap_remove`, then `insert` | **129** | 273 | 236 | 232 |
| `swap_remove` of the oldest, then `insert` of a new key | **148** | 178 | 149 | 148 |
| `pop`, then `insert` | **6.04** | 23.8 | 24.2 | 24.1 |
| `entry` with `or_insert`, the key is there | **130** | 200 | 211 | 211 |
| `retain` half, `insert` as many, for each pair | **23.2** | 51.2 | 46.9 | 47.4 |
| Move a tenth, then `sort_keys`, for each pair | **78.2** | 130 | 123 | 123 |

**Where it's slower.** With the same hash, a search for a key that isn't there takes 1.7 times as long as in the Rust
crate with 100,000 pairs, and 2.8 times with 1,000,000. The Rust crate sees at once for 16 slots that a key isn't in
them, and reads one byte for each where this one reads eight. With 100,000 pairs, finding a key that is there takes 14%
longer here, and taking out the oldest pair for a new one 10%. With 10 pairs, a missing key takes 30% longer, and that
exchange 18%. A step through 1,000,000 pairs takes 9% longer.

These are the best of five runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source, also with 10 and 100,000 pairs.
`--features fold` gives the Rust crate the same hash.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `indexmap` there.

### Why can't I use a hasher with random keys?

The contracts promise that a key is found again, so a hasher has to give it the same hash each time. Rattle's
`RandomState` does that, but its contract doesn't say so, and a proof can only use what a contract says.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //indexmap:indexmap.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/indexmap-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

indexmap-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`indexmap`](https://github.com/indexmap-rs/indexmap), which is under the [Apache License
2.0](licenses/indexmap/LICENSE-APACHE) or the [MIT license](licenses/indexmap/LICENSE-MIT). Its authors have no part in
this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
