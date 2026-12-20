// Copyright 2026 The indexmap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the runs of calls in the files named on the command line, which tests/oracle wrote. It compares what each
// call gives and leaves with what the Rust crate's map gave and had. Each run is done three times: with numbers as keys,
// with numbers and a bad hasher, and with strings that are looked up by `&str`.

mod crowded;

use crowded::Crowded;
use indexmap::{IndexMap, SteadyHasher};
use std::rc::Rc;

#[derive(Drop)]
struct Call<'a> {
    name: &'a [u8],
    a: usize,
    b: usize,
    answer: Vec<usize>,
    left: Vec<usize>,
}

fn number(shown: &[u8]) -> usize {
    let mut n = 0;
    for &c in shown {
        n = n * 10 + (c - b'0') as usize;
    }
    n
}

// The parts of a text between these bytes.
fn parts(text: &[u8], end: u8) -> Vec<&[u8]> {
    let mut all: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i <= text.len() {
        if i == text.len() || text[i] == end {
            all.push(&text[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    all
}

fn numbers(shown: &[u8]) -> Vec<usize> {
    let mut all: Vec<usize> = Vec::new();
    if shown != b"-" {
        for part in parts(shown, b',') {
            all.push(number(part));
        }
    }
    all
}

fn call_of<'a>(line: &'a [u8]) -> Call<'a> {
    let w = parts(line, b' ');
    Call { name: w[0], a: number(w[1]), b: number(w[2]), answer: numbers(w[4]), left: numbers(w[5]) }
}

fn several(a: usize, b: usize) -> Vec<(usize, usize)> {
    let mut all: Vec<(usize, usize)> = Vec::new();
    for i in 0..5 {
        all.push(((a * (i + 1)) % 23, b + i));
    }
    all
}

// ---- Numbers as keys

fn contents<S: SteadyHasher>(s: &IndexMap<usize, usize, S>) -> Vec<usize> {
    let mut all: Vec<usize> = Vec::new();
    for (key, value) in s {
        all.push(*key);
        all.push(*value);
    }
    all
}

fn add(all: &mut Vec<usize>, pair: Option<(&usize, &usize)>) {
    if let Some((key, value)) = pair {
        all.push(*key);
        all.push(*value);
    }
}

fn add_owned(all: &mut Vec<usize>, pair: Option<(usize, usize)>) {
    if let Some((key, value)) = pair {
        all.push(key);
        all.push(value);
    }
}

fn add_full(all: &mut Vec<usize>, found: Option<(usize, usize, usize)>) {
    if let Some((index, key, value)) = found {
        all.push(index);
        all.push(key);
        all.push(value);
    }
}

fn look<S: SteadyHasher>(s: &mut IndexMap<usize, usize, S>, call: &Call, answer: &mut Vec<usize>) -> bool {
    let (name, a, b) = (call.name, call.a, call.b);
    if name == b"get" {
        if let Some(value) = s.get(&a) {
            answer.push(*value);
        }
    } else if name == b"get_full" {
        if let Some((index, key, value)) = s.get_full(&a) {
            add_full(answer, Some((index, *key, *value)));
        }
    } else if name == b"get_key_value" {
        add(answer, s.get_key_value(&a));
    } else if name == b"get_mut" {
        if let Some(value) = s.get_mut(&a) {
            answer.push(*value);
            *value = b;
        }
    } else if name == b"get_full_mut" {
        if let Some((index, key, value)) = s.get_full_mut(&a) {
            add_full(answer, Some((index, *key, *value)));
            *value = b;
        }
    } else if name == b"get_index" {
        add(answer, s.get_index(a));
    } else if name == b"get_index_mut" {
        if let Some((key, value)) = s.get_index_mut(a) {
            answer.push(*key);
            answer.push(*value);
            *value = b;
        }
    } else if name == b"get_index_of" {
        answer.extend(s.get_index_of(&a));
    } else if name == b"contains_key" {
        answer.push(s.contains_key(&a) as usize);
    } else if name == b"index" {
        answer.push(s[&a]);
    } else if name == b"first" {
        add(answer, s.first());
    } else if name == b"last" {
        add(answer, s.last());
    } else {
        return false;
    }
    true
}

fn walk<S: SteadyHasher + Default + Drop>(s: &IndexMap<usize, usize, S>, call: &Call, answer: &mut Vec<usize>) -> bool {
    let name = call.name;
    if name == b"keys" {
        for key in s.keys() {
            answer.push(*key);
        }
    } else if name == b"values" {
        for value in s.values() {
            answer.push(*value);
        }
    } else if name == b"iter_rev" {
        for (key, value) in s.iter().rev() {
            answer.push(*key);
            answer.push(*value);
        }
    } else if name == b"iter_both" {
        let mut left = s.iter();
        loop {
            answer.push(left.len());
            let Some((key, value)) = left.next() else { break };
            answer.push(*key);
            answer.push(*value);
            let Some((key, value)) = left.next_back() else { break };
            answer.push(*key);
            answer.push(*value);
        }
    } else if name == b"iter_clone" {
        let mut left = s.iter();
        for _ in 0..call.a {
            left.next_back();
        }
        for (key, value) in left.clone() {
            answer.push(*key);
            answer.push(*value);
        }
        answer.push(left.len());
    } else if name == b"into_iter" {
        // There is no `clone`, so this fills another map.
        let mut copy: IndexMap<usize, usize, S> = IndexMap::with_hasher(S::default());
        for (key, value) in s {
            copy.insert(*key, *value);
        }
        let mut left = copy.into_iter();
        answer.push(left.len());
        while let Some((key, value)) = left.next() {
            answer.push(key);
            answer.push(value);
            answer.push(left.len());
            add_owned(answer, left.next_back());
        }
    } else {
        return false;
    }
    true
}

fn change<S: SteadyHasher + Default + Drop>(s: &mut IndexMap<usize, usize, S>, call: &Call, answer: &mut Vec<usize>) {
    let (name, a, b) = (call.name, call.a, call.b);
    if name == b"new" {
        *s = IndexMap::with_capacity_and_hasher(a, S::default());
    } else if name == b"insert" {
        answer.extend(s.insert(a, b));
    } else if name == b"insert_full" {
        let (index, old) = s.insert_full(a, b);
        answer.push(index);
        answer.extend(old);
    } else if name == b"swap_remove" {
        answer.extend(s.swap_remove(&a));
    } else if name == b"swap_remove_entry" {
        add_owned(answer, s.swap_remove_entry(&a));
    } else if name == b"swap_remove_full" {
        add_full(answer, s.swap_remove_full(&a));
    } else if name == b"swap_remove_index" {
        add_owned(answer, s.swap_remove_index(a));
    } else if name == b"shift_remove" {
        answer.extend(s.shift_remove(&a));
    } else if name == b"shift_remove_entry" {
        add_owned(answer, s.shift_remove_entry(&a));
    } else if name == b"shift_remove_full" {
        add_full(answer, s.shift_remove_full(&a));
    } else if name == b"shift_remove_index" {
        add_owned(answer, s.shift_remove_index(a));
    } else if name == b"pop" {
        add_owned(answer, s.pop());
    } else if name == b"truncate" {
        s.truncate(a);
    } else if name == b"clear" {
        s.clear();
    } else if name == b"reserve" {
        s.reserve(a);
    } else if name == b"extend" {
        s.extend(several(a, b));
    } else if name == b"from_iter" {
        *s = several(a, b).into_iter().collect();
    } else {
        panic!("no such call");
    }
}

fn passes<S: SteadyHasher + Default + Drop>(s: &mut IndexMap<usize, usize, S>, call: &Call) -> bool {
    let mut answer: Vec<usize> = Vec::new();
    if !look(s, call, &mut answer) && !walk(s, call, &mut answer) {
        change(s, call, &mut answer);
    }
    answer == call.answer
        && contents(s) == call.left
        && s.len() == call.left.len() / 2
        && s.is_empty() == call.left.is_empty()
}

// ---- Strings as keys

type Named = IndexMap<String, usize>;

fn spelled(key: usize) -> String {
    format!("key {key}")
}

fn read(key: &str) -> usize {
    number(&key.as_bytes()[4..])
}

fn add_named(all: &mut Vec<usize>, pair: Option<(String, usize)>) {
    if let Some((key, value)) = pair {
        all.push(read(&key));
        all.push(value);
    }
}

// The calls that look up a key, add one or take one out.
fn named_answer(s: &mut Named, call: &Call) -> Option<Vec<usize>> {
    let (name, a, b) = (call.name, call.a, call.b);
    let key = spelled(a);
    let mut answer: Vec<usize> = Vec::new();
    if name == b"new" {
        *s = IndexMap::with_capacity(a);
    } else if name == b"insert" {
        answer.extend(s.insert(key, b));
    } else if name == b"insert_full" {
        let (index, old) = s.insert_full(key, b);
        answer.push(index);
        answer.extend(old);
    } else if name == b"get" {
        if let Some(value) = s.get(key.as_str()) {
            answer.push(*value);
        }
    } else if name == b"get_full" {
        if let Some((index, key, value)) = s.get_full(key.as_str()) {
            add_full(&mut answer, Some((index, read(key), *value)));
        }
    } else if name == b"get_mut" {
        if let Some(value) = s.get_mut(key.as_str()) {
            answer.push(*value);
            *value = b;
        }
    } else if name == b"get_full_mut" {
        if let Some((index, key, value)) = s.get_full_mut(key.as_str()) {
            add_full(&mut answer, Some((index, read(key), *value)));
            *value = b;
        }
    } else if name == b"get_index_mut" {
        if let Some((key, value)) = s.get_index_mut(a) {
            answer.push(read(key));
            answer.push(*value);
            *value = b;
        }
    } else if name == b"get_index_of" {
        answer.extend(s.get_index_of(key.as_str()));
    } else if name == b"contains_key" {
        answer.push(s.contains_key(key.as_str()) as usize);
    } else if name == b"index" {
        answer.push(s[key.as_str()]);
    } else if name == b"swap_remove" {
        answer.extend(s.swap_remove(key.as_str()));
    } else if name == b"swap_remove_entry" {
        add_named(&mut answer, s.swap_remove_entry(key.as_str()));
    } else if name == b"swap_remove_full" {
        if let Some((index, key, value)) = s.swap_remove_full(key.as_str()) {
            add_full(&mut answer, Some((index, read(&key), value)));
        }
    } else if name == b"swap_remove_index" {
        add_named(&mut answer, s.swap_remove_index(a));
    } else if name == b"shift_remove" {
        answer.extend(s.shift_remove(key.as_str()));
    } else if name == b"shift_remove_entry" {
        add_named(&mut answer, s.shift_remove_entry(key.as_str()));
    } else if name == b"shift_remove_full" {
        if let Some((index, key, value)) = s.shift_remove_full(key.as_str()) {
            add_full(&mut answer, Some((index, read(&key), value)));
        }
    } else if name == b"shift_remove_index" {
        add_named(&mut answer, s.shift_remove_index(a));
    } else if name == b"pop" {
        add_named(&mut answer, s.pop());
    } else if name == b"truncate" {
        s.truncate(a);
    } else if name == b"clear" {
        s.clear();
    } else if name == b"extend" || name == b"from_iter" {
        if name == b"from_iter" {
            *s = IndexMap::new();
        }
        for (key, value) in several(a, b) {
            s.insert(spelled(key), value);
        }
    } else {
        // It changes nothing, and the maps of numbers test it.
        return None;
    }
    Some(answer)
}

fn passes_named(s: &mut Named, call: &Call) -> bool {
    if let Some(answer) = named_answer(s, call) {
        if answer != call.answer {
            return false;
        }
    }
    let mut left: Vec<usize> = Vec::new();
    for (key, value) in &*s {
        left.push(read(key));
        left.push(*value);
    }
    left == call.left
}

// ---- All of them

fn replay(data: &[u8]) -> (usize, usize) {
    let mut s: IndexMap<usize, usize> = IndexMap::new();
    let mut crowded: IndexMap<usize, usize, Crowded> = IndexMap::with_hasher(Crowded);
    let mut named: Named = IndexMap::new();
    let (mut passed, mut failed) = (0, 0);
    let mut start = 0;
    let mut i = 0;
    while i < data.len() {
        if data[i] == b'\n' {
            let line = &data[start..i];
            let call = call_of(line);
            let one = passes(&mut s, &call);
            let two = passes(&mut crowded, &call);
            let three = passes_named(&mut named, &call);
            if one && two && three {
                passed += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    println!("failed: {one} {two} {three}: {}", String::from_utf8_lossy(line));
                }
            }
            start = i + 1;
        }
        i += 1;
    }
    (passed, failed)
}

// Counts the clones of an `Rc` that are alive, so a value that is dropped twice or never shows.
fn counts() {
    let one = Rc::new(7u32);
    {
        let mut s: IndexMap<usize, Rc<u32>> = IndexMap::new();
        for i in 0..20 {
            s.insert(i, one.clone());
        }
        assert!(Rc::strong_count(&one) == 21);
        s.insert(19, one.clone());
        assert!(Rc::strong_count(&one) == 21);
        let gone = s.swap_remove(&3);
        assert!(Rc::strong_count(&one) == 21);
        drop(gone);
        assert!(Rc::strong_count(&one) == 20);
        s.shift_remove(&4);
        assert!(Rc::strong_count(&one) == 19);
        s.truncate(10);
        assert!(Rc::strong_count(&one) == 11);
        s.reserve(1000);
        let mut left = s.into_iter();
        left.next();
        left.next_back();
        assert!(Rc::strong_count(&one) == 9);
    }
    assert!(Rc::strong_count(&one) == 1);
    let mut s: IndexMap<Rc<u32>, u8> = IndexMap::new();
    s.insert(one.clone(), 1);
    s.insert(one.clone(), 2);
    assert!(Rc::strong_count(&one) == 2);
    s.clear();
    assert!(Rc::strong_count(&one) == 1);
}

fn main() {
    counts();
    let (mut passed, mut failed) = (0, 0);
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        let (p, f) = replay(&data);
        passed += p;
        failed += f;
    }
    println!("{passed} passed, {failed} failed");
    if passed == 0 || failed > 0 {
        std::process::exit(1);
    }
}
