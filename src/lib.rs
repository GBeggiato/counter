use std::collections::hash_map;
use std::hash::Hash;

#[derive(Clone, Debug)]
pub struct Counter<T>
where
    T: Eq + Hash + Copy,
{
    inner: hash_map::HashMap<T, usize>,
}

impl<T> Default for Counter<T>
where
    T: Eq + Hash + Copy,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Counter<T>
where
    T: Eq + Hash + Copy,
{
    pub fn new() -> Self {
        Self {
            inner: hash_map::HashMap::new(),
        }
    }

    pub fn clear(&mut self) {
        self.inner.clear();
    }

    pub fn drain(&mut self) -> hash_map::Drain<'_, T, usize> {
        self.inner.drain()
    }

    pub fn shrink_to_fit(&mut self) {
        self.inner.shrink_to_fit();
    }

    pub fn keys(&self) -> hash_map::Keys<'_, T, usize> {
        self.inner.keys()
    }

    pub fn values(&self) -> hash_map::Values<'_, T, usize> {
        self.inner.values()
    }

    pub fn with_capacity(cap: usize) -> Self {
        Self {
            inner: hash_map::HashMap::with_capacity(cap),
        }
    }

    pub fn remove(&mut self, key: &T) -> Option<usize> {
        self.inner.remove(key)
    }

    // ------------------------------------------------------------------------

    pub fn total(&self) -> usize {
        self.values().sum()
    }

    pub fn items(&self) -> hash_map::Iter<'_, T, usize> {
        self.inner.iter()
    }

    /// all the elements in the counter
    /// {"a": 2, "b": 2} -> {"a", "a", "b", "b"}
    pub fn elements(&self) -> Vec<&T> {
        let mut pool = Vec::with_capacity(self.total());
        for (k, v) in self.items() {
            for _ in 0..*v {
                pool.push(k);
            }
        }
        pool
    }

    pub fn insert(&mut self, key: &T) {
        self.inner.entry(*key).and_modify(|v| *v += 1).or_insert(1);
    }

    /// tries to remove a single instance of "key"
    /// if found, returns key, else none
    pub fn pop(&mut self, key: &T) -> Option<T> {
        self.inner.entry(*key).and_modify(|v| *v -= 1).or_insert(0);
        self.remove(key).map(|_| *key)
    }

    pub fn get(&self, key: &T) -> usize {
        *self.inner.get(key).unwrap_or(&0)
    }

    pub fn max(&self) -> Option<Vec<&T>> {
        self.inner.iter().max_by_key(|(_, v)| *v).map(|(_, m)| {
            self.inner
                .iter()
                .filter_map(|(k, v)| if v == m { Some(k) } else { None })
                .collect()
        })
    }

    pub fn min(&self) -> Option<Vec<&T>> {
        self.inner.iter().min_by_key(|(_, v)| *v).map(|(_, m)| {
            self.inner
                .iter()
                .filter_map(|(k, v)| if v == m { Some(k) } else { None })
                .collect()
        })
    }

    /// the union of the 2 counters
    pub fn union(&mut self, other: &Self) {
        for (k, v) in other.items() {
            self.inner
                .entry(*k)
                .and_modify(|val| *val += *v)
                .or_insert(*v);
        }
    }

    pub fn difference(&mut self, other: &Self) {
        for (k, v) in other.items() {
            if let Some(val) = self.inner.get(k) {
                let val = *val as i64 - *v as i64;
                if val.is_positive() {
                    self.inner.entry(*k).and_modify(|v| *v = val as usize);
                }
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}
