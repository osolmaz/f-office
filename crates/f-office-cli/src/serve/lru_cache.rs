//! The caches of the server: values kept up to a total weight, which drop the value that was used
//! least recently when a new one needs room.

use std::collections::{HashMap, VecDeque};
use std::hash::Hash;

/// A cache of values of `V` by keys of `K`. Each value has a weight, and the weights of the
/// values in the cache are at most the capacity: an insert drops the values used least recently
/// until the new value fits, and a value heavier than the capacity is not kept.
pub(crate) struct LruCache<K, V> {
    /// The keys, from the one used least recently to the one used last.
    order: VecDeque<K>,
    /// The values.
    items: HashMap<K, V>,
    /// The sum of the weights of the values.
    total_weight: usize,
    /// The most weight that the values may have together.
    capacity: usize,
    /// The weight of a value.
    weight: fn(&V) -> usize,
}

impl<K: Clone + Eq + Hash, V: Clone> LruCache<K, V> {
    /// An empty cache of `capacity`, which weighs each value by `weight`.
    pub(crate) fn new(capacity: usize, weight: fn(&V) -> usize) -> Self {
        Self {
            order: VecDeque::new(),
            items: HashMap::new(),
            total_weight: 0,
            capacity,
            weight,
        }
    }

    /// The value of `key`, which becomes the value used last.
    pub(crate) fn get(&mut self, key: &K) -> Option<V> {
        let value = self.items.get(key)?.clone();
        self.order.retain(|kept| kept != key);
        self.order.push_back(key.clone());
        Some(value)
    }

    /// Keeps `value` under `key` as the value used last, in place of the value that `key` had,
    /// and drops the values used least recently until it fits. A value heavier than the capacity
    /// is not kept, and the cache stays as it was.
    pub(crate) fn insert(&mut self, key: K, value: V) {
        let weight = (self.weight)(&value);
        if weight > self.capacity {
            return;
        }
        if let Some(previous) = self.items.remove(&key) {
            self.total_weight = self.total_weight.saturating_sub((self.weight)(&previous));
            self.order.retain(|kept| kept != &key);
        }
        while self.total_weight.saturating_add(weight) > self.capacity {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if let Some(dropped) = self.items.remove(&oldest) {
                self.total_weight = self.total_weight.saturating_sub((self.weight)(&dropped));
            }
        }
        self.total_weight = self.total_weight.saturating_add(weight);
        self.order.push_back(key.clone());
        self.items.insert(key, value);
    }

    /// Drops every value whose key `keep` refuses.
    pub(crate) fn retain(&mut self, keep: impl Fn(&K) -> bool) {
        self.order.retain(&keep);
        let weight = self.weight;
        let mut dropped_weight = 0_usize;
        self.items.retain(|key, value| {
            let kept = keep(key);
            if !kept {
                dropped_weight = dropped_weight.saturating_add(weight(value));
            }
            kept
        });
        self.total_weight = self.total_weight.saturating_sub(dropped_weight);
    }
}

#[cfg(test)]
mod tests {
    use super::LruCache;

    #[test]
    fn drops_the_value_used_least_recently_when_the_count_is_full() {
        let mut cache = LruCache::new(2, |_: &u8| 1);
        cache.insert("a", 1);
        cache.insert("b", 2);
        assert_eq!(cache.get(&"a"), Some(1));
        cache.insert("c", 3);
        assert_eq!(cache.get(&"b"), None);
        assert_eq!(cache.get(&"a"), Some(1));
        assert_eq!(cache.get(&"c"), Some(3));
        // A new value of a key that the cache holds drops nothing.
        cache.insert("a", 4);
        assert_eq!(cache.get(&"a"), Some(4));
        assert_eq!(cache.get(&"c"), Some(3));
    }

    #[test]
    fn keeps_values_up_to_their_total_weight_and_refuses_a_heavier_value() {
        let mut cache = LruCache::new(4, Vec::len);
        cache.insert("a", vec![0; 2]);
        cache.insert("b", vec![0; 2]);
        cache.insert("c", vec![0; 3]);
        assert_eq!(cache.get(&"a"), None);
        assert_eq!(cache.get(&"b"), None);
        assert_eq!(cache.get(&"c"), Some(vec![0; 3]));
        cache.insert("d", vec![0; 5]);
        assert_eq!(cache.get(&"d"), None);
        assert_eq!(cache.get(&"c"), Some(vec![0; 3]));
    }

    #[test]
    fn retain_drops_the_refused_keys_and_their_weight() {
        let mut cache = LruCache::new(4, Vec::len);
        cache.insert(("doc-1", "r1"), vec![0; 2]);
        cache.insert(("doc-2", "r1"), vec![0; 2]);
        cache.retain(|(doc, _)| *doc != "doc-1");
        assert_eq!(cache.get(&("doc-1", "r1")), None);
        // The weight of the dropped value is free again, so nothing more is dropped.
        cache.insert(("doc-3", "r1"), vec![0; 2]);
        assert_eq!(cache.get(&("doc-2", "r1")), Some(vec![0; 2]));
        assert_eq!(cache.get(&("doc-3", "r1")), Some(vec![0; 2]));
    }
}
