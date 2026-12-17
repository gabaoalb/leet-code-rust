pub struct Solution;

impl Solution {
    /// Returns the index of the target in an ascending array of distinct integers.
    /// Returns -1 if the target is absent.
    /// Takes O(log n) time and O(log n) stack space.
    pub fn search_recursive(nums: Vec<i32>, target: i32) -> i32 {
        // The half-open range [left, right) is empty when its bounds meet.
        fn helper(nums: &[i32], target: i32, left: usize, right: usize) -> i32 {
            if left >= right {
                return -1;
            }
            let mid = left + (right - left) / 2;
            if nums[mid] == target {
                mid as i32
            } else if nums[mid] < target {
                helper(nums, target, mid + 1, right)
            } else {
                helper(nums, target, left, mid)
            }
        }

        helper(&nums, target, 0, nums.len())
    }

    /// Narrows an inclusive search range until the target is found or the range is empty.
    /// Takes O(log n) time and O(1) extra space.
    pub fn search_iterative(nums: Vec<i32>, target: i32) -> i32 {
        let mut left = 0;
        let mut right = nums.len() as i32 - 1;
        while left <= right {
            let mid = left + (right - left) / 2;
            if nums[mid as usize] == target {
                return mid;
            } else if nums[mid as usize] < target {
                left = mid + 1;
            } else {
                right = mid - 1;
            }
        }
        -1
    }

    /// Returns the last exact match, or -1 if absent.
    /// Continues searching to the right after each match.
    /// Takes O(log n) time and O(1) extra space.
    pub fn search_upper_bound(nums: Vec<i32>, target: i32) -> i32 {
        let mut left = 0;
        let mut right = nums.len() as i32 - 1;
        let mut result = -1;
        while left <= right {
            let mid = left + (right - left) / 2;
            if nums[mid as usize] == target {
                result = mid;
                left = mid + 1;
            } else if nums[mid as usize] < target {
                left = mid + 1;
            } else {
                right = mid - 1;
            }
        }
        result
    }

    /// Returns the first exact match, or -1 if absent.
    /// Continues searching to the left after each match.
    /// Takes O(log n) time and O(1) extra space.
    pub fn search_lower_bound(nums: Vec<i32>, target: i32) -> i32 {
        let mut left = 0;
        let mut right = nums.len() as i32 - 1;
        let mut result = -1;
        while left <= right {
            let mid = left + (right - left) / 2;
            if nums[mid as usize] == target {
                result = mid;
                right = mid - 1;
            } else if nums[mid as usize] < target {
                left = mid + 1;
            } else {
                right = mid - 1;
            }
        }
        result
    }

    /// Uses the standard library's binary search and returns -1 if the target is absent.
    pub fn search_built_in(nums: Vec<i32>, target: i32) -> i32 {
        match nums.binary_search(&target) {
            Ok(index) => index as i32,
            Err(_) => -1,
        }
    }
}
