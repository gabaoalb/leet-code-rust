use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /// Counts occurrences in a map, sorts the distinct values by decreasing frequency,
    /// and returns the first k values, breaking ties by the smaller value.
    ///
    /// Expected time is O(n + u log(u + 1)), where n is the number of elements
    /// and u is the number of distinct values.
    /// Auxiliary space is O(u) for the map and sorted entries.
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let freq_map: HashMap<i32, i32> = nums.iter().fold(HashMap::new(), |mut map, num| {
            *map.entry(*num).or_insert(0i32) += 1;
            map
        });
        let mut freq_vec: Vec<(i32, i32)> = freq_map.into_iter().collect();
        freq_vec.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        freq_vec
            .iter()
            .take(k as usize)
            .map(|&(num, _)| num)
            .collect()
    }

    /// Counts occurrences in a map and maintains a min-heap of the k most frequent values.
    /// Removes the least frequent entry whenever the heap exceeds k elements.
    ///
    /// Expected time is O(n + u log(k + 1)), where n is the number of elements
    /// and u is the number of distinct values.
    /// Auxiliary space is O(u + k) for the map and heap.
    pub fn top_k_frequent_min_heap(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let freq_map: HashMap<i32, i32> = nums.iter().fold(HashMap::new(), |mut map, num| {
            *map.entry(*num).or_insert(0i32) += 1;
            map
        });

        let mut heap = BinaryHeap::new();
        for (&num, &freq) in &freq_map {
            heap.push(Reverse((freq, num)));
            if heap.len() > k as usize {
                heap.pop();
            }
        }

        heap.into_iter().map(|Reverse((_, num))| num).collect()
    }

    /// Counts occurrences in a map and groups distinct values into buckets by frequency.
    /// Traverses the buckets from highest to lowest frequency until k values are collected.
    ///
    /// Expected time is O(n), where n is the number of elements.
    /// Auxiliary space is O(n) for the map and buckets.
    pub fn top_k_frequent_bucket_sort(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let freq_map: HashMap<i32, i32> = nums.iter().fold(HashMap::new(), |mut map, &num| {
            *map.entry(num).or_insert(0) += 1;
            map
        });

        let mut buckets: Vec<Vec<i32>> = vec![Vec::new(); nums.len() + 1];
        for (&num, &freq) in &freq_map {
            buckets[freq as usize].push(num);
        }

        let mut result = Vec::new();
        for bucket in buckets.iter_mut().rev() {
            for &num in bucket.iter() {
                result.push(num);
                if result.len() == k as usize {
                    return result;
                }
            }
        }

        result
    }
}
