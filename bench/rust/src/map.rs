// Copyright 2026 The indexmap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The Rust crate's map. Its own hash is SipHash, which is slow and resists an attacker who picks the keys. The
// feature `fold` takes the hash that Rattle's library has for a `u64` instead, so that just the maps differ.

#[cfg(not(feature = "fold"))]
pub type Map<K, V> = indexmap::IndexMap<K, V>;

#[cfg(feature = "fold")]
pub type Map<K, V> = indexmap::IndexMap<K, V, std::hash::BuildHasherDefault<Fold>>;

#[cfg(feature = "fold")]
pub struct Fold(u64);

#[cfg(feature = "fold")]
impl Default for Fold {
    #[inline]
    fn default() -> Fold {
        Fold(0x243f_6a88_85a3_08d3)
    }
}

#[cfg(feature = "fold")]
impl std::hash::Hasher for Fold {
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, _: &[u8]) {
        unimplemented!("only for a u64")
    }

    #[inline]
    fn write_u64(&mut self, word: u64) {
        let product = (self.0 ^ word) as u128 * (0x9e37_79b9_7f4a_7c15u64 ^ 16) as u128;
        self.0 = product as u64 ^ (product >> 64) as u64;
    }
}
