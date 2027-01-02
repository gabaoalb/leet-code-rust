use std::collections::HashSet;

pub struct Solution;

impl Solution {
    /// Checks every pair of distinct indices and returns true if their values match.
    ///
    /// Worst-case time is O(n²), where n is the number of elements.
    /// Auxiliary space is O(1).
    pub fn contains_duplicate_brute_force(nums: Vec<i32>) -> bool {
        for i in 0..nums.len() {
            for j in i + 1..nums.len() {
                if nums[i] == nums[j] {
                    return true;
                }
            }
        }
        false
    }

    /// Sorts a copy of the input and checks adjacent elements for duplicates.
    ///
    /// Worst-case time is O(n log n), where n is the number of elements.
    /// Auxiliary space is O(n) for the copy and sorting.
    pub fn contains_duplicate_sort(nums: Vec<i32>) -> bool {
        let mut sorteable = nums.clone();
        sorteable.sort();
        for n in 1..sorteable.len() {
            if sorteable[n - 1] == sorteable[n] {
                return true;
            }
        }

        false
    }

    /// Scans the input once, storing previously seen values in a hash set.
    /// Returns true when a value is already in the set.
    ///
    /// Expected time is O(n), where n is the number of elements.
    /// Auxiliary space is O(n) for the set.
    pub fn contains_duplicate_hash_set(nums: Vec<i32>) -> bool {
        let mut hash_set: HashSet<i32> = HashSet::new();
        for n in nums {
            if hash_set.contains(&n) {
                return true;
            }
            hash_set.insert(n);
        }
        false
    }

    /// Collects the input into a hash set and compares its size with the original length.
    /// A smaller set indicates that the input contains duplicates.
    ///
    /// Expected time is O(n), where n is the number of elements.
    /// Auxiliary space is O(n) for the set.
    pub fn contains_duplicate_hash_set_length(nums: Vec<i32>) -> bool {
        let nums_len = nums.len();
        let hash_set: HashSet<_> = nums.into_iter().collect();
        hash_set.len() != nums_len
    }
}
