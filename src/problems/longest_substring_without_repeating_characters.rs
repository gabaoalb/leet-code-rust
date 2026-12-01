use std::collections::{HashMap, HashSet};

pub struct Solution;

impl Solution {
    /// Finds the longest substring without repeated characters by trying every starting position.
    /// Extends each candidate with a set until it encounters a repeated character or reaches the end.
    ///
    /// Expected worst-case time is O(n² · min(n, k)) because each `chars().nth(j)` scans from the start.
    /// Auxiliary space is O(min(n, k)), where n is the input length and k is the alphabet size.
    /// Assumes ASCII input.
    pub fn length_of_longest_substring_brute_force(s: String) -> i32 {
        let mut max_len = 0;
        for i in 0..s.len() {
            let mut seen: HashSet<char> = HashSet::new();
            for j in i..s.len() {
                let ch = s.chars().nth(j).unwrap();
                if seen.contains(&ch) {
                    break;
                }
                seen.insert(ch);
            }
            max_len = max_len.max(seen.len());
        }
        max_len as i32
    }

    /// Finds the longest substring without repeated characters using a sliding window backed by a set.
    /// When a character repeats, shrinks the window from the left until its previous occurrence leaves.
    ///
    /// Expected time is O(n) because each window boundary advances through its own iterator,
    /// and each character is inserted into and removed from the set at most once per occurrence.
    /// Auxiliary space is O(min(n, k)), where n is the number of Unicode scalar values in the input
    /// and k is the alphabet size.
    pub fn length_of_longest_substring_sliding_window(s: String) -> i32 {
        let mut left = 0;
        let mut max_len = 0;
        let mut seen: HashSet<char> = HashSet::new();
        let mut left_chars = s.chars();

        for (right, ch) in s.chars().enumerate() {
            while seen.contains(&ch) {
                let left_ch = left_chars.next().unwrap();
                seen.remove(&left_ch);
                left += 1;
            }
            seen.insert(ch);
            max_len = max_len.max(right - left + 1);
        }

        max_len as i32
    }

    /// Finds the longest substring without repeated characters using a sliding window and a map of last-seen positions.
    /// When a character repeats inside the window, jumps the left boundary past its previous occurrence.
    ///
    /// Expected time is O(n) because a single pass performs a constant number of map operations
    /// per character.
    /// Auxiliary space is O(min(n, k)), where n is the number of Unicode scalar values in the input
    /// and k is the alphabet size.
    pub fn length_of_longest_substring_sliding_window_optimized(s: String) -> i32 {
        let mut left = 0;
        let mut max_len = 0;
        let mut frequencies: HashMap<char, usize> = HashMap::new();

        for (right, ch) in s.chars().enumerate() {
            if let Some(value) = frequencies.get(&ch) {
                left = left.max(*value + 1);
            }
            frequencies.insert(ch, right);
            max_len = max_len.max(right - left + 1);
        }

        max_len as i32
    }
}
