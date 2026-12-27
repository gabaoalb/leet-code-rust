pub struct Solution;

impl Solution {
    /// Tries eating speeds in ascending order until all piles can be finished within h hours.
    /// Takes O(n * m) time in the worst case, where n is the number of piles
    /// and m is the largest pile size.
    /// Uses O(1) extra space.
    pub fn min_eating_speed_brute_force(piles: Vec<i32>, h: i32) -> i32 {
        let mut speed = 1;
        loop {
            let mut hours = 0;
            for &bananas in &piles {
                // Round up because even a partially eaten pile consumes an hour.
                hours += (bananas + speed - 1) / speed;
                if hours > h {
                    break;
                }
            }

            if hours <= h {
                return speed;
            }

            speed += 1;
        }
    }

    /// Binary-searches the minimum feasible eating speed from 1 to the largest pile size.
    /// Takes O(n * log(m + 1)) time, where n is the number of piles
    /// and m is the largest pile size.
    /// Uses O(1) extra space.
    pub fn min_eating_speed_binary_search(piles: Vec<i32>, h: i32) -> i32 {
        let (mut left, mut right) = (1, *piles.iter().max().unwrap());

        while left < right {
            let middle = ((right - left) / 2) + left;

            let mut hours = 0;
            for &bananas in &piles {
                hours += (bananas + middle - 1) / middle;
                if hours > h {
                    break;
                }
            }

            if hours > h {
                left = middle + 1;
            } else {
                // Keep this feasible speed as a candidate for the minimum.
                right = middle;
            }
        }

        left
    }
}
