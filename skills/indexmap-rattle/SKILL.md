---
name: indexmap-rattle
description: "Use indexmap-rattle, a proved `IndexMap<K, V>` and `IndexSet<T>` for Rattle, a hash map and a hash set that keep the order of insertion and give each key an index. Use when Rattle code (.rt files) needs a map or a set with a predictable order, numbers for keys (interning), or look-ups by both key and index, when porting Rust code that uses the `indexmap` crate, or when a proof has to say what such a map holds."
license: GPL-3.0-only
---

# indexmap-rattle

An `IndexMap` is a hash map that keeps its pairs in the order in which their keys came in, and each pair has an index.
An `IndexSet` does the same for single items. Here its contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `indexmap-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/indexmap-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "indexmap_rattle")
   local_path_override(module_name = "indexmap_rattle", path = "../indexmap-rattle")
   ```

3. Add `"@indexmap_rattle//indexmap"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use indexmap::IndexMap;

let mut stock = IndexMap::new();
stock.insert("pear", 3);                        // Some(old value) if the key was known, which keeps its place
let (index, old) = stock.insert_full("fig", 2); // its index too
if let Some(count) = stock.get("pear") { }
let index = stock.get_index_of("fig");          // Some(1)
let pair = stock.get_index(0);                  // Some((&"pear", &3))
*stock.entry("plum").or_insert(0) = 7;          // the value of a key, which is added if it's new
let gone = stock.swap_remove("pear");           // fast, and the last pair takes its place
let gone = stock.shift_remove("fig");           // slow, and the later pairs move down
for (name, count) in &stock { }                 // in order
```

There are also `get_mut`, `get_full`, `get_full_mut`, `get_key_value`, `get_index_mut`, `contains_key`, `first`, `last`,
`map[&key]`, `swap_remove` and `shift_remove` as `_entry`, `_full` and `_index`, `pop`, `truncate`, `clear`, `retain`,
`reserve`, `swap_indices`, `move_index`, `shift_insert`, `reverse`, `sort_keys`, `len`, `is_empty`, `iter`, `keys`,
`values`, `into_iter`, `from`, `collect` and `extend`. An entry has `or_insert`, `or_insert_with`, `or_default`, `key`
and `index`.

An `IndexSet<T>` has the same functions for single items, with `contains` for `contains_key`, `sort` for `sort_keys`,
and `swap_take` and `shift_take`, which give the item back.

Missing are `iter_mut`, `and_modify`, a `match` on an entry, the other sorts, `union` and the like, `Clone`, `Debug` and
`==`.

- **Keys** need an `Eq` and a `Hash` with laws. A derive gives them in a `.rt` file. In a `.rs` file, first write
  `use std::lang::rust::native::{Eq, Hash, PartialEq};`, for your own key type and for a function that is generic over
  the key. Without it, the error is "doesn't implement `Hash`" or "no bound in scope and no impl shows what this type
  needs".
- **A look-up** takes a reference, as `&K`, or a `&str` for a `String`, and not a key by value.
- **Don't use keys that an attacker picks.** The hash has a fixed seed, so equal hashes can be made on purpose, and the
  map gets slow.
- **Another hasher** needs `impl SteadyHasher for …`, with a proof that it gives a key the same hash each time.
  [`tests/vector_test`](../../tests/vector_test) has one.

## Prove with it

A contract sees an `IndexMap<K, V>` as the `List (K × V)` of its pairs, in order. The words for what happens to it are
in `Rattle.indexmap.specs`. An `IndexSet<T>` is the `List T` of its items, and has the words in the second table.

| Word | Meaning |
|:--|:--|
| `keys pairs`, `values pairs` | The keys, or the values, in order |
| `place test keys` | The index of the first key that passes the test, as an `Option` |
| `find test pairs`, `find_full test pairs` | That pair, or the index, the key and the value. `value_of` takes a pair's value. |
| `inserted eq key value pairs` | The map after `insert`. `inserted_at eq key pairs` is the key's index in it. |
| `inserted_all eq more pairs` | The map after inserting the pairs `more`, one after another |
| `swapped_out i pairs`, `without i pairs` | The map after `swap_remove` and `shift_remove` of the pair `i`. `change` does nothing if there is none. |
| `with_value i value pairs` | The pair `i` has another value |
| `exchanged a b`, `moved from to`, `reverse` | Two pairs change places, one goes to another index, or all turn around |
| `shift_inserted eq to key value pairs` | The map after `shift_insert` |
| `Retains gives state before after` | What `retain` did, pair by pair. `gives` is what the closure's contract says of its state, what it sees, its answer and its next state. |
| `Enters eq key made before after lent` | What `or_insert` and the like did. `lent.old` is the value that they lend, `lent.new` the one that is there when you are done, and `made` what holds of a new value. |
| `Apart eq keys` | No two keys are equal. Call `map.laws()`, which does nothing, to learn this. |

| Word for a set | Meaning |
|:--|:--|
| `added eq item items`, `added_at eq item items` | The set after `insert`, and the item's index in it |
| `added_all eq more items` | The set after inserting the items `more`, one after another |
| `found test items` | The item that passes the test, as an `Option`. Its index is `place test items`. |
| `shift_added eq to item items`, `RetainsItems` | The same for `shift_insert` and `retain` |

`swapped_out`, `without`, `change`, `exchanged`, `moved` and `Apart` are the same words for both.

The test of a look-up is `against Q-PartialEq.eq K-Borrow.borrowed key`. After `map.get(&n)`, the fact is
`known.get.ensures.value` (the result is the value that `find` gives). After `map.insert(n, value)`, the facts are
`known.insert.ensures.value` and `.after` (`self.new ≡ inserted … self.old`).

`Rattle.indexmap.specs.Lemmas` has the laws that callers need. `KeepsKeys before after` says that every key keeps its
index, and `Each P pairs` that `P` holds of every pair:

| Lemma | Says |
|:--|:--|
| `inserted_there eq key value pairs itself` | After `insert`, the index `inserted_at …` has a key that is equal to this one |
| `find_inserted`, `find_other` | After `insert`, the key has the new value, and a search for another key finds what it found before |
| `keeps_inserted`, `keeps_inserted_all`, `key_stays` | `insert`, `extend` and `from` keep `KeepsKeys`, and what that means for one index |
| `each_value P test pairs each value is` | A value that a look-up gives has a key that passes the test, and `P` holds of the two |
| `keeps_entered` | `or_insert` and the like keep `KeepsKeys` |
| `keeps_added`, `item_stays`, `stored_there` | The same for a set: `insert` keeps `KeepsItems`, what that means for one index, and that the index `added_at …` has the item |
| `each_inserted`, `each_without`, `each_swapped_out`, `each_take` | The map keeps `Each P`, if `P` holds of what comes in |

So this function, which gives numbers to keys, is proved to give each key one number, and never to change it:

```rattle
ghost { from native.List use get_elem? };
ghost { from Rattle.indexmap.specs use keys };

#[total]
pub fn number_of(numbers: &mut IndexMap<u64, ()>, key: u64) -> usize
    ensures { get_elem? (keys numbers.new) result ≡ Some key }
    ensures stays {
        (i : ℕ) (other : ℕ) → get_elem? (keys numbers.old) i ≡ Some other
        → get_elem? (keys numbers.new) i ≡ Some other
    }
{
    numbers.insert_full(key, ()).0
}
```

Its two answers are in [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt). This is the second:

```antt
pub number_of-returns-clause-stays {𝓁} : number_of-returns-clause-stays-goal {𝓁}
number_of-returns-clause-stays known =
    let old = known.args.numbers.old in
    let equal = (cmp-scalars-impl-PartialEq-for-u64-members {𝓁}).eq in
    key_stays old known.args.numbers.new
      (subst (KeepsKeys old) (sym known.insert_full.ensures.after)
        (keeps_inserted equal known.args.key tt old old (keeps_same old)))
```

The keys' `eq` has a name like `(cmp-scalars-impl-PartialEq-for-u64-members {𝓁}).eq`, from `Rattle.core.contracts`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
