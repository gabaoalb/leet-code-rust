pub struct Solution;

impl Solution {
    /// Computes each product by scanning the input and skipping the current index.
    /// Takes O(n²) time and O(1) extra space, excluding the output.
    pub fn product_except_self_brute_force(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut results: Vec<i32> = vec![0; n];

        let zeros = nums.iter().filter(|&&n| n == 0).count();
        // Removing one element still leaves a zero in every product.
        if zeros >= 2 {
            return results;
        }

        for i in 0..n {
            // An intermediate product can exceed i32 before a later factor makes it zero.
            let mut product: i64 = 1;
            for j in 0..n {
                if j != i {
                    product *= nums[j] as i64;
                }
            }
            results[i] = product as i32;
        }

        results
    }

    /// Uses the total product and division when the input contains no zeros.
    /// Takes O(n) time and O(1) extra space, excluding the output.
    /// This variant uses an operation forbidden by the exercise.
    pub fn product_except_self_division(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let zeros = nums.iter().filter(|&&n| n == 0).count();

        if zeros > 1 {
            return vec![0; n];
        }

        // Only the output at the zero's index can be nonzero.
        if zeros == 1 {
            return nums
                .iter()
                .map(|&n| {
                    if n == 0 {
                        nums.iter()
                            .filter(|&&n| n != 0)
                            .map(|&n| n as i64)
                            .product::<i64>() as i32
                    } else {
                        0
                    }
                })
                .collect();
        }

        let product: i64 = nums.iter().map(|&n| n as i64).product::<i64>();

        nums.iter()
            .map(|n| (product / (*n as i64)) as i32)
            .collect()
    }

    /// Stores the products strictly to the left and right of each index.
    /// Takes O(n) time and O(n) extra space, excluding the output.
    pub fn product_except_self_prefix_and_suffix(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut result: Vec<i32> = vec![1; n];
        let mut prefix: Vec<i32> = vec![1; n];
        let mut suffix: Vec<i32> = vec![1; n];

        for i in 1..n {
            prefix[i] = nums[i - 1] * prefix[i - 1];
        }

        for j in (0..=n - 2).rev() {
            suffix[j] = nums[j + 1] * suffix[j + 1];
        }

        for k in 0..n {
            result[k] = prefix[k] * suffix[k];
        }

        result
    }

    /// Stores left products in the output, then multiplies them by right products.
    /// Takes O(n) time and O(1) extra space, excluding the output.
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut result: Vec<i32> = vec![1; n];

        let mut prefix = 1;
        for i in 0..n {
            result[i] = prefix;
            prefix *= nums[i];
        }

        let mut suffix = 1;
        for j in (0..n).rev() {
            result[j] *= suffix;
            suffix *= nums[j];
        }

        result
    }
}
