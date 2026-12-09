use std::collections::{HashMap, HashSet};

pub struct Solution;

impl Solution {
    /// Counts each candidate's occurrences by scanning the entire input.
    /// Returns the first candidate that appears exactly once.
    ///
    /// Worst-case time is O(n²), where n is the number of elements.
    /// Auxiliary space is O(1).
    pub fn single_number_brute_force(nums: Vec<i32>) -> i32 {
        for &candidate in &nums {
            let mut matches = 0;

            for &value in &nums {
                if candidate == value {
                    matches += 1;
                }
            }

            if matches == 1 {
                return candidate;
            }
        }

        0
    }

    /// Sorts a copy of the input and skips adjacent pairs until an unpaired value remains.
    ///
    /// Worst-case time is O(n log n), where n is the number of elements.
    /// Auxiliary space is O(n) for the copy.
    pub fn single_number_sorting(nums: Vec<i32>) -> i32 {
        let mut sorted_nums = nums.clone();
        sorted_nums.sort_unstable();

        let n = sorted_nums.len();
        let mut index = 0;
        while index < n {
            if index + 1 < n && sorted_nums[index] == sorted_nums[index + 1] {
                index += 2;
            } else {
                return sorted_nums[index];
            }
        }

        0
    }

    /// Inserts each value on its first occurrence and removes it on its second.
    /// The value that appears once remains in the set.
    ///
    /// Expected time is O(n), where n is the number of elements.
    /// Auxiliary space is O(n) for the set.
    pub fn single_number_hashset(nums: Vec<i32>) -> i32 {
        let mut hashset: HashSet<i32> = HashSet::new();

        for &candidate in &nums {
            if hashset.contains(&candidate) {
                hashset.remove(&candidate);
            } else {
                hashset.insert(candidate);
            }
        }

        *hashset.iter().next().unwrap_or(&0)
    }

    /// Counts occurrences in a map and returns the value with a count of one.
    ///
    /// Expected time is O(n), where n is the number of elements.
    /// Auxiliary space is O(n) for the map.
    pub fn single_number_hashmap(nums: Vec<i32>) -> i32 {
        let mut hashmap: HashMap<i32, i32> = HashMap::new();

        for &candidate in &nums {
            *hashmap.entry(candidate).or_insert(0) += 1;
        }

        hashmap
            .iter()
            .find_map(|(&key, &count)| (count == 1).then_some(key))
            .unwrap_or(0)
    }

    /// XORs all values so each duplicate pair cancels out, leaving the unpaired value.
    ///
    /// Time is O(n), where n is the number of elements.
    /// Auxiliary space is O(1).
    pub fn single_number(nums: Vec<i32>) -> i32 {
        let mut result = 0;

        for &n in &nums {
            result ^= n;
        }

        result
    }
}
