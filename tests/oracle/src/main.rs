// Copyright 2026 The indexmap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random runs of calls on an `IndexMap` and on an `IndexSet`, with what the Rust crate gives and has after each.
//
// A line is `CALL A B = ANSWER LEFT`. ANSWER and LEFT are numbers with commas between them, and `-` is an empty list
// or no answer. LEFT has each key, followed by its value, in the order of the map. `new` starts a run, with room for
// A pairs. The calls on a set start with `set_`, and there LEFT has the items.

use indexmap::{IndexMap, IndexSet};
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
const WITH_NONE: [&str; 11] =
    ["first", "last", "pop", "clear", "keys", "values", "iter_rev", "iter_both", "into_iter", "reverse", "sort_keys"];
const WITH_VALUE: [&str; 11] = [
    "get_mut", "get_full_mut", "get_index_mut", "insert", "insert_full", "extend", "from_iter", "retain", "or_insert",
    "or_insert_with", "or_default",
];

const CALLS: [&str; 41] = [
    "get", "get_full", "get_key_value", "get_mut", "get_full_mut", "get_index", "get_index_mut", "get_index_of",
    "contains_key", "index", "first", "last", "swap_remove", "swap_remove_entry", "swap_remove_full",
    "swap_remove_index", "shift_remove", "shift_remove_entry", "shift_remove_full", "shift_remove_index", "pop",
    "truncate", "clear", "reserve", "keys", "values", "iter_rev", "iter_both", "iter_clone", "into_iter", "extend",
    "from_iter", "swap_indices", "move_index", "shift_insert", "reverse", "sort_keys", "retain", "or_insert",
    "or_insert_with", "or_default",
];

// Two indices for a call that moves things, or none if there is nothing to move.
fn two(random: &mut Random, len: usize) -> Option<(usize, usize)> {
    if len == 0 { None } else { Some((random.below(len), random.below(len))) }
}

fn run(random: &mut Random, calls: usize, room: usize, keys: usize, grows: usize, out: &mut String) {
    let mut s: IndexMap<usize, usize> = IndexMap::with_capacity(room);
    writeln!(out, "new {room} 0 = - -").unwrap();
    for _ in 0..calls {
        let mut name = match CALLS.get(random.below(CALLS.len() + grows)) {
            Some(name) => *name,
            None => ["insert", "insert_full"][random.below(2)],
        };
        // These would keep a map too small.
        if matches!(name, "clear" | "truncate" | "from_iter" | "retain") && random.below(8) != 0 {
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
        if name == "swap_indices" || name == "move_index" {
            match two(random, s.len()) {
                Some(both) => (a, b) = both,
                None => (name, a) = ("reverse", 0),
            }
        } else if name == "shift_insert" {
            // B is the index. A new key may also go to the end.
            b = random.below(s.len() + !s.contains_key(&a) as usize);
        }
        let mut answer: Vec<usize> = Vec::new();
        match name {
            "swap_indices" => s.swap_indices(a, b),
            "move_index" => s.move_index(a, b),
            "shift_insert" => answer.extend(s.shift_insert(b, a, a + b)),
            "reverse" => s.reverse(),
            "sort_keys" => s.sort_keys(),
            "retain" => s.retain(|key, value| {
                answer.push(*key);
                *value += b;
                (*key + *value) % 4 != 0
            }),
            "or_insert" => {
                let entry = s.entry(a);
                answer.extend([entry.index(), *entry.key()]);
                let value = entry.or_insert(b);
                answer.push(*value);
                *value += 1;
            }
            "or_insert_with" => {
                let mut asked = 0;
                *s.entry(a).or_insert_with(|| {
                    asked = 1;
                    b
                }) += 2;
                answer.push(asked);
            }
            "or_default" => *s.entry(a).or_default() += b,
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

const SET_CALLS: [&str; 29] = [
    "set_contains", "set_get", "set_get_index_of", "set_get_index", "set_first", "set_last", "set_swap_take",
    "set_swap_remove", "set_swap_remove_index", "set_shift_take", "set_shift_remove", "set_shift_remove_index",
    "set_pop", "set_truncate", "set_clear", "set_reserve", "set_swap_indices", "set_move_index", "set_shift_insert",
    "set_reverse", "set_sort", "set_retain", "set_iter", "set_into_iter", "set_extend", "set_from_iter", "set_insert",
    "set_insert_full", "set_insert",
];
const SET_BY_INDEX: [&str; 4] = ["set_get_index", "set_swap_remove_index", "set_shift_remove_index", "set_truncate"];
const SET_WITH_NONE: [&str; 8] =
    ["set_first", "set_last", "set_pop", "set_clear", "set_reverse", "set_sort", "set_iter", "set_into_iter"];

fn run_set(random: &mut Random, calls: usize, room: usize, items: usize, grows: usize, out: &mut String) {
    let mut s: IndexSet<usize> = IndexSet::with_capacity(room);
    writeln!(out, "set_new {room} 0 = - -").unwrap();
    for _ in 0..calls {
        let mut name = *SET_CALLS.get(random.below(SET_CALLS.len() + grows)).unwrap_or(&"set_insert_full");
        if matches!(name, "set_clear" | "set_truncate" | "set_from_iter" | "set_retain") && random.below(8) != 0 {
            name = "set_insert";
        }
        let mut a = random.below(items);
        let mut b = 0;
        if SET_BY_INDEX.contains(&name) {
            a = random.below(s.len() + 2);
        } else if SET_WITH_NONE.contains(&name) {
            a = 0;
        } else if name == "set_swap_indices" || name == "set_move_index" {
            match two(random, s.len()) {
                Some(both) => (a, b) = both,
                None => (name, a) = ("set_reverse", 0),
            }
        } else if name == "set_shift_insert" {
            b = random.below(s.len() + !s.contains(&a) as usize);
        }
        let mut answer: Vec<usize> = Vec::new();
        let several = several(a, b).into_iter().map(|pair| pair.0);
        match name {
            "set_insert" => answer.push(s.insert(a) as usize),
            "set_insert_full" => {
                let (index, is_new) = s.insert_full(a);
                answer.extend([index, is_new as usize]);
            }
            "set_contains" => answer.push(s.contains(&a) as usize),
            "set_get" => answer.extend(s.get(&a).copied()),
            "set_get_index_of" => answer.extend(s.get_index_of(&a)),
            "set_get_index" => answer.extend(s.get_index(a).copied()),
            "set_first" => answer.extend(s.first().copied()),
            "set_last" => answer.extend(s.last().copied()),
            "set_swap_take" => answer.extend(s.swap_take(&a)),
            "set_swap_remove" => answer.push(s.swap_remove(&a) as usize),
            "set_swap_remove_index" => answer.extend(s.swap_remove_index(a)),
            "set_shift_take" => answer.extend(s.shift_take(&a)),
            "set_shift_remove" => answer.push(s.shift_remove(&a) as usize),
            "set_shift_remove_index" => answer.extend(s.shift_remove_index(a)),
            "set_pop" => answer.extend(s.pop()),
            "set_truncate" => s.truncate(a),
            "set_clear" => s.clear(),
            "set_reserve" => s.reserve(a),
            "set_swap_indices" => s.swap_indices(a, b),
            "set_move_index" => s.move_index(a, b),
            "set_shift_insert" => answer.push(s.shift_insert(b, a) as usize),
            "set_reverse" => s.reverse(),
            "set_sort" => s.sort(),
            "set_retain" => s.retain(|item| {
                answer.push(*item);
                (*item + a) % 4 != 0
            }),
            "set_iter" => {
                let mut left = s.iter();
                while let Some(item) = left.next_back() {
                    answer.extend([*item, left.len()]);
                    answer.extend(left.next().copied());
                }
            }
            "set_into_iter" => {
                let mut left = s.clone().into_iter();
                while let Some(item) = left.next() {
                    answer.extend([item, left.len()]);
                    answer.extend(left.next_back());
                }
            }
            "set_extend" => s.extend(several),
            "set_from_iter" => s = several.collect(),
            _ => unreachable!(),
        }
        let left: Vec<usize> = s.iter().copied().collect();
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
    for i in 0..2000 {
        run_set(&mut random, 40, i % 20, 6 + i % 24, i % 30, &mut out);
    }
    for i in 0..10 {
        run_set(&mut random, 1000, 0, 300, [200, 60][i % 2], &mut out);
    }
    print!("{out}");
}
