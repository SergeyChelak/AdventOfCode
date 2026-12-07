use std::collections::HashMap;
use std::hash::Hash;

/// How many times each value occurs.
///
/// A value that occurs zero times is not kept.
#[derive(Debug, Clone)]
pub struct Counter<T> {
    counts: HashMap<T, usize>,
}

impl<T> Default for Counter<T> {
    fn default() -> Self {
        Self {
            counts: HashMap::new(),
        }
    }
}

impl<T: Eq + Hash> Counter<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Counts one more occurrence of a value.
    pub fn inc(&mut self, value: T) {
        self.add(value, 1);
    }

    /// Counts `times` more occurrences of a value.
    pub fn add(&mut self, value: T, times: usize) {
        if times > 0 {
            *self.counts.entry(value).or_default() += times;
        }
    }

    /// Takes back up to `times` occurrences of a value.
    pub fn remove(&mut self, value: &T, times: usize) {
        let Some(count) = self.counts.get_mut(value) else {
            return;
        };
        *count = count.saturating_sub(times);
        if *count == 0 {
            self.counts.remove(value);
        }
    }

    /// The number of occurrences of a value, zero for one that was never counted.
    pub fn get(&self, value: &T) -> usize {
        self.counts.get(value).copied().unwrap_or(0)
    }

    /// The values with the number of occurrences of each, in no particular order.
    pub fn iter(&self) -> impl Iterator<Item = (&T, usize)> {
        self.counts.iter().map(|(value, count)| (value, *count))
    }

    /// The values from the most frequent to the least frequent one.
    ///
    /// Values that occur equally often go in ascending order.
    pub fn most_common(&self) -> Vec<(&T, usize)>
    where
        T: Ord,
    {
        let mut ranked = self.iter().collect::<Vec<_>>();
        ranked.sort_unstable_by(|(a, a_count), (b, b_count)| {
            b_count.cmp(a_count).then_with(|| a.cmp(b))
        });
        ranked
    }
}

impl<T: Eq + Hash> Extend<T> for Counter<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for value in iter {
            self.inc(value);
        }
    }
}

impl<T: Eq + Hash> FromIterator<T> for Counter<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut counter = Self::new();
        counter.extend(iter);
        counter
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(counter: &Counter<char>) -> Vec<(char, usize)> {
        let mut pairs = counter
            .iter()
            .map(|(value, times)| (*value, times))
            .collect::<Vec<_>>();
        pairs.sort();
        pairs
    }

    #[test]
    fn collecting_counts_each_occurrence() {
        let counter = "abracadabra".chars().collect::<Counter<_>>();
        assert_eq!(counter.get(&'a'), 5);
        assert_eq!(counter.get(&'b'), 2);
        assert_eq!(counter.get(&'c'), 1);
    }

    #[test]
    fn a_value_never_counted_occurs_zero_times() {
        let counter = "abc".chars().collect::<Counter<_>>();
        assert_eq!(counter.get(&'z'), 0);
    }

    #[test]
    fn extend_adds_to_the_counts_already_there() {
        let mut counter = "aab".chars().collect::<Counter<_>>();
        counter.extend("abc".chars());
        assert_eq!(sorted(&counter), [('a', 3), ('b', 2), ('c', 1)]);
    }

    #[test]
    fn inc_counts_one_more_occurrence() {
        let mut counter = Counter::new();
        counter.inc('x');
        counter.inc('x');
        counter.inc('y');
        assert_eq!(sorted(&counter), [('x', 2), ('y', 1)]);
    }

    #[test]
    fn add_counts_several_occurrences_at_once() {
        let mut counter = Counter::new();
        counter.add('x', 3);
        counter.add('x', 2);
        counter.add('y', 4);
        assert_eq!(sorted(&counter), [('x', 5), ('y', 4)]);
    }

    #[test]
    fn adding_zero_occurrences_does_not_bring_a_value_in() {
        let mut counter = Counter::new();
        counter.add('x', 0);
        assert_eq!(sorted(&counter), []);
    }

    #[test]
    fn remove_takes_occurrences_back() {
        let mut counter = "aaab".chars().collect::<Counter<_>>();
        counter.remove(&'a', 2);
        assert_eq!(sorted(&counter), [('a', 1), ('b', 1)]);
    }

    #[test]
    fn a_value_with_no_occurrences_left_is_not_kept() {
        let mut counter = "aaab".chars().collect::<Counter<_>>();
        counter.remove(&'b', 1);
        assert_eq!(sorted(&counter), [('a', 3)]);
    }

    #[test]
    fn removing_more_than_there_is_leaves_nothing_of_the_value() {
        let mut counter = "aaab".chars().collect::<Counter<_>>();
        counter.remove(&'a', 10);
        assert_eq!(counter.get(&'a'), 0);
        assert_eq!(sorted(&counter), [('b', 1)]);
    }

    #[test]
    fn removing_a_value_never_counted_changes_nothing() {
        let mut counter = "ab".chars().collect::<Counter<_>>();
        counter.remove(&'z', 1);
        assert_eq!(sorted(&counter), [('a', 1), ('b', 1)]);
    }

    #[test]
    fn most_common_goes_from_the_most_frequent_value_to_the_least_frequent() {
        let counter = "cbbaaa".chars().collect::<Counter<_>>();
        assert_eq!(counter.most_common(), [(&'a', 3), (&'b', 2), (&'c', 1)]);
    }

    #[test]
    fn most_common_puts_equally_frequent_values_in_ascending_order() {
        let counter = "abracadabra".chars().collect::<Counter<_>>();
        assert_eq!(
            counter.most_common(),
            [(&'a', 5), (&'b', 2), (&'r', 2), (&'c', 1), (&'d', 1)]
        );
    }
}
