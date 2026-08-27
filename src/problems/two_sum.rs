use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /// Brute Force solution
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

    /// Sorting and Two Pointers solution
    pub fn two_sum_two_pointer(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut indexed_nums: Vec<(i32, usize)> = nums
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, n)| (n, i))
            .collect();
        indexed_nums.sort_by_key(|&(num, _)| num);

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

    /// Binary Search solution
    pub fn two_sum_binary_search(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut indexed_nums: Vec<(i32, usize)> = nums
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, n)| (n, i))
            .collect();
        indexed_nums.sort_by_key(|&(num, _)| num);

        for i in 0..indexed_nums.len() {
            let complement = target - indexed_nums[i].0;
            if let Ok(j) = indexed_nums.binary_search_by_key(&complement, |&(num, _)| num) {
                if i != j {
                    return vec![indexed_nums[i].1 as i32, indexed_nums[j].1 as i32];
                }
            }
        }
        vec![]
    }

    /// Hash Map Two Pass solution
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

    /// Hash Map solution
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
