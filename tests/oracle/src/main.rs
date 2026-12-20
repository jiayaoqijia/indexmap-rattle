// Copyright 2026 The indexmap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random runs of calls on an `IndexMap`, with what the Rust crate's map gives and has after each call.
//
// A line is `CALL A B = ANSWER LEFT`. ANSWER and LEFT are numbers with commas between them, and `-` is an empty list
// or no answer. LEFT has each key, followed by its value, in the order of the map. `new` starts a run, with room for
// A pairs.

use indexmap::IndexMap;
use std::fmt::Write;

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }
}

fn shown(items: &[usize]) -> String {
    if items.is_empty() {
        return "-".to_string();
    }
    let words: Vec<String> = items.iter().map(|x| x.to_string()).collect();
    words.join(",")
}

// The pairs that `extend` and `from_iter` get.
fn several(a: usize, b: usize) -> Vec<(usize, usize)> {
    (0..5).map(|i| ((a * (i + 1)) % 23, b + i)).collect()
}

// The calls that ask for an index rather than a key, or for nothing.
const BY_INDEX: [&str; 5] = ["get_index", "get_index_mut", "swap_remove_index", "shift_remove_index", "truncate"];
const WITH_NONE: [&str; 9] =
    ["first", "last", "pop", "clear", "keys", "values", "iter_rev", "iter_both", "into_iter"];
const WITH_VALUE: [&str; 8] =
    ["get_mut", "get_full_mut", "get_index_mut", "insert", "insert_full", "extend", "from_iter", "from"];

const CALLS: [&str; 32] = [
    "get", "get_full", "get_key_value", "get_mut", "get_full_mut", "get_index", "get_index_mut", "get_index_of",
    "contains_key", "index", "first", "last", "swap_remove", "swap_remove_entry", "swap_remove_full",
    "swap_remove_index", "shift_remove", "shift_remove_entry", "shift_remove_full", "shift_remove_index", "pop",
    "truncate", "clear", "reserve", "keys", "values", "iter_rev", "iter_both", "iter_clone", "into_iter", "extend",
    "from_iter",
];

fn run(random: &mut Random, calls: usize, room: usize, keys: usize, grows: usize, out: &mut String) {
    let mut s: IndexMap<usize, usize> = IndexMap::with_capacity(room);
    writeln!(out, "new {room} 0 = - -").unwrap();
    for _ in 0..calls {
        let mut name = match CALLS.get(random.below(CALLS.len() + grows)) {
            Some(name) => *name,
            None => ["insert", "insert_full"][random.below(2)],
        };
        // These would keep a map too small.
        if matches!(name, "clear" | "truncate" | "from_iter") && random.below(8) != 0 {
            name = "insert";
        }
        let mut a = random.below(keys);
        let mut b = random.below(100);
        if BY_INDEX.contains(&name) {
            a = random.below(s.len() + 2);
        } else if WITH_NONE.contains(&name) {
            a = 0;
        }
        if !WITH_VALUE.contains(&name) {
            b = 0;
        }
        if name == "index" && !s.contains_key(&a) {
            name = "contains_key";
        }
        let mut answer: Vec<usize> = Vec::new();
        match name {
            "get" => answer.extend(s.get(&a).copied()),
            "get_full" => {
                if let Some((index, key, value)) = s.get_full(&a) {
                    answer.extend([index, *key, *value]);
                }
            }
            "get_key_value" => {
                if let Some((key, value)) = s.get_key_value(&a) {
                    answer.extend([*key, *value]);
                }
            }
            "get_mut" => {
                if let Some(value) = s.get_mut(&a) {
                    answer.push(*value);
                    *value = b;
                }
            }
            "get_full_mut" => {
                if let Some((index, key, value)) = s.get_full_mut(&a) {
                    answer.extend([index, *key, *value]);
                    *value = b;
                }
            }
            "get_index" => {
                if let Some((key, value)) = s.get_index(a) {
                    answer.extend([*key, *value]);
                }
            }
            "get_index_mut" => {
                if let Some((key, value)) = s.get_index_mut(a) {
                    answer.extend([*key, *value]);
                    *value = b;
                }
            }
            "get_index_of" => answer.extend(s.get_index_of(&a)),
            "contains_key" => answer.push(s.contains_key(&a) as usize),
            "index" => answer.push(s[&a]),
            "first" => {
                if let Some((key, value)) = s.first() {
                    answer.extend([*key, *value]);
                }
            }
            "last" => {
                if let Some((key, value)) = s.last() {
                    answer.extend([*key, *value]);
                }
            }
            "swap_remove" => answer.extend(s.swap_remove(&a)),
            "swap_remove_entry" => {
                if let Some((key, value)) = s.swap_remove_entry(&a) {
                    answer.extend([key, value]);
                }
            }
            "swap_remove_full" => {
                if let Some((index, key, value)) = s.swap_remove_full(&a) {
                    answer.extend([index, key, value]);
                }
            }
            "swap_remove_index" => {
                if let Some((key, value)) = s.swap_remove_index(a) {
                    answer.extend([key, value]);
                }
            }
            "shift_remove" => answer.extend(s.shift_remove(&a)),
            "shift_remove_entry" => {
                if let Some((key, value)) = s.shift_remove_entry(&a) {
                    answer.extend([key, value]);
                }
            }
            "shift_remove_full" => {
                if let Some((index, key, value)) = s.shift_remove_full(&a) {
                    answer.extend([index, key, value]);
                }
            }
            "shift_remove_index" => {
                if let Some((key, value)) = s.shift_remove_index(a) {
                    answer.extend([key, value]);
                }
            }
            "pop" => {
                if let Some((key, value)) = s.pop() {
                    answer.extend([key, value]);
                }
            }
            "truncate" => s.truncate(a),
            "clear" => s.clear(),
            "reserve" => s.reserve(a),
            "keys" => answer.extend(s.keys().copied()),
            "values" => answer.extend(s.values().copied()),
            "iter_rev" => {
                for (key, value) in s.iter().rev() {
                    answer.extend([*key, *value]);
                }
            }
            "iter_both" => {
                // From both ends in turn.
                let mut left = s.iter();
                loop {
                    answer.push(left.len());
                    let Some((key, value)) = left.next() else { break };
                    answer.extend([*key, *value]);
                    let Some((key, value)) = left.next_back() else { break };
                    answer.extend([*key, *value]);
                }
            }
            "iter_clone" => {
                // It stops after some pairs, and a copy of the iterator goes on.
                a = random.below(6);
                let mut left = s.iter();
                for _ in 0..a {
                    left.next_back();
                }
                for (key, value) in left.clone() {
                    answer.extend([*key, *value]);
                }
                answer.push(left.len());
            }
            "into_iter" => {
                let mut left = s.clone().into_iter();
                answer.push(left.len());
                while let Some((key, value)) = left.next() {
                    answer.extend([key, value, left.len()]);
                    if let Some((key, value)) = left.next_back() {
                        answer.extend([key, value]);
                    }
                }
            }
            "extend" => s.extend(several(a, b)),
            "from_iter" => s = several(a, b).into_iter().collect(),
            "insert" => answer.extend(s.insert(a, b)),
            "insert_full" => {
                let (index, old) = s.insert_full(a, b);
                answer.push(index);
                answer.extend(old);
            }
            _ => unreachable!(),
        }
        let mut left: Vec<usize> = Vec::new();
        for (key, value) in &s {
            left.extend([*key, *value]);
        }
        assert_eq!(left.len(), 2 * s.len());
        writeln!(out, "{name} {a} {b} = {} {}", shown(&answer), shown(&left)).unwrap();
    }
}

fn main() {
    let mut random = Random(20261220);
    let mut out = String::new();
    for i in 0..4000 {
        run(&mut random, 40, 0, 6 + i % 12, 10, &mut out);
        run(&mut random, 40, i % 20, 12 + i % 20, 40, &mut out);
    }
    // Enough pairs for the table to grow several times, and then mostly calls that take pairs out.
    for i in 0..10 {
        run(&mut random, 1000, if i % 2 == 0 { 0 } else { 300 }, 300, [200, 60][i % 2], &mut out);
    }
    print!("{out}");
}
