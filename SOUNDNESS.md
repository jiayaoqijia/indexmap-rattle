# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function of the map and of the set does what its contract says.** This holds for every type of key and value,
every number of pairs, every sequence of calls, and every hasher that gives a key the same hash each time. A bad hasher,
even one that gives all keys the same hash, makes a map slow and not wrong. The contracts are in `map.rt`, `entry.rt`,
`set.rt`, `iter.rt` and `building.rt` in [`indexmap/src`](indexmap/src). Their words are in `Lists.antt`, `Pairs.antt`
and `Items.antt` in [`indexmap/specs`](indexmap/specs).

**They panic only where a contract says so, and always end.** `map[&key]` does if the key is missing, and
`swap_indices`, `move_index` and `shift_insert` do if there is no such index.
The proof assumes that your own code that they call doesn't panic and ends: the `==`, the hash and the order of your
keys, your hasher, the closures that you give to `retain` and `or_insert_with`, and the destructors of your keys and
values. `extend` and `from_iter` end if the iterator that they get does. Running out of memory or stack isn't a panic,
and ends the program.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the map needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? Finding, adding and removing a pair should take constant time, except for `shift_remove` | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can someone make it slow by picking the keys? | Yes. The hash has a fixed seed |
| How much memory does it use? The functions that remove pairs don't make the table or the `Vec` smaller | Nothing |
| Are pairs dropped as soon as they go, and once? | A test counts the drops of `Rc`s |
| Does it behave as the Rust crate does? | 430,020 random calls give the same answers and leave the same pairs. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **Your keys.** Rattle asks for a proof that `==` is an equivalence, and that equal keys have equal hashes. A derive
  has it.
- **Your hasher**, if you bring one. The trait `SteadyHasher` asks for a proof that it gives a key the same hash each
  time.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was of a copy of this repository, with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
