use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /// Checks each pair of distinct indices until their values sum to the target.
    ///
    /// Worst-case time is O(n²), where n is the number of elements.
    /// Auxiliary space is O(1).
    pub fn two_sum_brute_force(nums: Vec<i32>, target: i32) -> Vec<i32> {
        for i in 0..nums.len() {
            for j in i + 1..nums.len() {
                if nums[i] + nums[j] == target {
                    return vec![i as i32, j as i32];
                }
            }
        }
        vec![]
    }

    /// Sorts the values with their original indices and scans inward from both ends.
    /// Advances the left pointer when the sum is too small and the right pointer when it is too large.
    ///
    /// Worst-case time is O(n log n) for sorting, followed by an O(n) scan.
    /// Here, n is the number of elements.
    /// Auxiliary space is O(n) for the indexed values.
    pub fn two_sum_two_pointer(nums: Vec<i32>, target: i32) -> Vec<i32> {
        if nums.len() < 2 {
            return vec![];
        }

        let mut indexed_nums: Vec<(i32, usize)> = nums
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, n)| (n, i))
            .collect();
        indexed_nums.sort_unstable_by_key(|&(num, _)| num);
        let (mut left, mut right) = (0, indexed_nums.len() - 1);

        while left < right {
            let sum = indexed_nums[left].0 + indexed_nums[right].0;
            if sum == target {
                return vec![indexed_nums[left].1 as i32, indexed_nums[right].1 as i32];
            } else if sum < target {
                left += 1;
            } else {
                right -= 1;
            }
        }

        vec![]
    }

    /// Sorts the values with their original indices, then binary-searches for each
    /// value's complement among later entries to ensure the indices are distinct.
    ///
    /// Worst-case time is O(n log n), where n is the number of elements.
    /// Auxiliary space is O(n) for the indexed values.
    pub fn two_sum_binary_search(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut indexed_nums: Vec<(i32, usize)> = nums
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, n)| (n, i))
            .collect();
        indexed_nums.sort_unstable_by_key(|&(num, _)| num);

        for (i, &(num, original_index)) in indexed_nums.iter().enumerate() {
            let complement = target - num;
            let suffix = &indexed_nums[i + 1..];

            if let Ok(offset) = suffix.binary_search_by_key(&complement, |&(value, _)| value) {
                let (_, other_original_index) = suffix[offset];
                return vec![original_index as i32, other_original_index as i32];
            }
        }

        vec![]
    }

    /// Maps each value to its last index, then looks up each value's complement
    /// in a second pass and accepts a match at a different index.
    ///
    /// Expected time is O(n), where n is the number of elements.
    /// Auxiliary space is O(n) for the map.
    pub fn two_sum_hash_map_two_pass(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut seen: HashMap<i32, i32> = HashMap::new();

        for (i, &n) in nums.iter().enumerate() {
            seen.insert(n, i as i32);
        }

        for (i, &n) in nums.iter().enumerate() {
            if let Some(&j) = seen.get(&(target - n)) {
                if i as i32 != j {
                    return vec![i as i32, j];
                }
            }
        }

        vec![]
    }

    /// Scans the values once, looking up each complement before inserting the
    /// current value and index into the map.
    /// This prevents the current element from matching itself.
    ///
    /// Expected time is O(n), where n is the number of elements.
    /// Auxiliary space is O(n) for the map.
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut seen: HashMap<i32, i32> = HashMap::new();

        for (i, &n) in nums.iter().enumerate() {
            if let Some(&j) = seen.get(&(target - n)) {
                return vec![j, i as i32];
            }
            seen.insert(n, i as i32);
        }

        vec![]
    }
}
