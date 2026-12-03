pub struct Solution;

impl Solution {
    /// Checks every buy day against each day from then onward and keeps the largest profit.
    ///
    /// Time is O(n²), where n is the number of prices.
    /// Auxiliary space is O(1).
    pub fn max_profit_brute_force(prices: Vec<i32>) -> i32 {
        let mut max_profit = 0;
        for left in 0..prices.len() {
            for right in left..prices.len() {
                max_profit = max_profit.max(prices[right] - prices[left]);
            }
        }
        max_profit
    }

    /// Scans sell days with one pointer and tracks the cheapest buy day with the other.
    /// Moves the buy pointer when the current price is at or below the previous minimum.
    ///
    /// Time is O(n), where n is the number of prices.
    /// Auxiliary space is O(1).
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

    /// Scans prices once, tracking the lowest price seen so far.
    /// Compares the profit from selling at each price with the best profit so far.
    ///
    /// Time is O(n), where n is the number of prices.
    /// Auxiliary space is O(1).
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
