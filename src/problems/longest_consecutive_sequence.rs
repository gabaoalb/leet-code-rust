use std::collections::{HashMap, HashSet};

pub struct Solution;

impl Solution {
    /// Counts consecutive values starting from each input element.
    /// Repeated scans can take O(n²) time with expected constant-time lookups.
    /// The set uses O(n) extra space.
    pub fn longest_consecutive_brute_force(nums: Vec<i32>) -> i32 {
        let mut longest = 0;
        let store: HashSet<i32> = nums.iter().copied().collect();

        for &num in &nums {
            let mut streak = 0;
            let mut curr = num;
            while store.contains(&curr) {
                streak += 1;
                curr += 1;
            }
            longest = longest.max(streak);
        }

        longest
    }

    /// Sorts the input in place, then scans for runs of consecutive values.
    /// Takes O(n log n) time in the worst case.
    pub fn longest_consecutive_sorting(nums: Vec<i32>) -> i32 {
        let mut sorted_nums = nums;
        sorted_nums.sort_unstable();
        let mut longest = 0;
        let mut streak = 0;
        let mut prev = None;

        for &num in &sorted_nums {
            if let Some(p) = prev {
                if num == p + 1 {
                    streak += 1;
                } else if num != p {
                    // A gap starts a new run. A duplicate leaves the streak unchanged.
                    streak = 1;
                }
            } else {
                streak = 1;
            }
            prev = Some(num);
            longest = longest.max(streak);
        }

        longest
    }

    /// Scans each run once by starting only at distinct values with no predecessor.
    /// Takes O(n) expected time and O(n) extra space.
    pub fn longest_consecutive_hashset(nums: Vec<i32>) -> i32 {
        let store: HashSet<i32> = nums.iter().copied().collect();
        let mut longest = 0;

        for &num in &store {
            if !store.contains(&(num - 1)) {
                let mut curr = num;
                let mut streak = 1;
                while store.contains(&(curr + 1)) {
                    curr += 1;
                    streak += 1;
                }
                longest = longest.max(streak);
            }
        }

        longest
    }

    /// Builds consecutive runs by extending or merging them as values arrive.
    /// Takes O(n) expected time and O(n) extra space.
    pub fn longest_consecutive_hashmap(nums: Vec<i32>) -> i32 {
        let mut map: HashMap<i32, i32> = HashMap::new();
        let mut longest = 0;

        for &num in &nums {
            if !map.contains_key(&num) {
                // Any existing neighbor must be an endpoint because num is new.
                let left = *map.get(&(num - 1)).unwrap_or(&0);
                let right = *map.get(&(num + 1)).unwrap_or(&0);
                let sum = left + right + 1;
                map.insert(num, sum);
                longest = longest.max(sum);

                // Only the endpoints need the updated length for future merges.
                if left > 0 {
                    map.insert(num - left, sum);
                }
                if right > 0 {
                    map.insert(num + right, sum);
                }
            }
        }

        longest
    }
}
