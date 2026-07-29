use std::collections::HashSet;

pub struct Solution;

impl Solution {
    /// Brute force solution
    pub fn contains_duplicate_brute_force(nums: Vec<i32>) -> bool {
        for i in 0..nums.len() {
            for j in (i + 1)..nums.len() {
                if nums[i] == nums[j] {
                    return false;
                }
            }
        }

        true
    }

    /// Sort solution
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

    /// Hash Set solution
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

    /// Hash Set length solution
    pub fn contains_duplicate_hash_set_length(nums: Vec<i32>) -> bool {
        let nums_len = nums.len();
        let hash_set: HashSet<_> = nums.into_iter().collect();
        hash_set.len() != nums_len
    }
}
