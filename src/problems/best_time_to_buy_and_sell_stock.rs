pub struct Solution;

impl Solution {
    /// Brute Force solution
    pub fn max_profit_brute_force(prices: Vec<i32>) -> i32 {
        let mut max_profit = 0;
        for left in 0..prices.len() {
            for right in left..prices.len() {
                max_profit = max_profit.max(prices[right] - prices[left]);
            }
        }
        max_profit
    }

    /// Two Pointers solution
    pub fn max_profit_two_pointer(prices: Vec<i32>) -> i32 {
        let (mut left, mut right) = (0, 1);
        let mut max_profit = 0;

        while right < prices.len() {
            if prices[left] < prices[right] {
                let profit = prices[right] - prices[left];
                max_profit = max_profit.max(profit);
            } else {
                left = right;
            }
            right += 1;
        }

        max_profit
    }

    /// Dynamic Programming solution
    pub fn max_profit_optimized(prices: Vec<i32>) -> i32 {
        let mut min_price = i32::MAX;
        let mut max_profit = 0;

        for price in prices {
            min_price = min_price.min(price);
            max_profit = max_profit.max(price - min_price);
        }

        max_profit
    }
}
