pub struct Solution;

impl Solution {
    /// Filters out non-alphanumeric ASCII characters and converts the remaining
    /// characters to lowercase before comparing them with their reversed order.
    /// Takes O(n) time and O(n) extra space, where n is the input length.
    pub fn is_palindrome_reverse_string(s: String) -> bool {
        let newstr: Vec<u8> = s
            .bytes()
            .filter(|b| b.is_ascii_alphanumeric())
            .map(|b| b.to_ascii_lowercase())
            .collect();

        newstr == newstr.iter().cloned().rev().collect::<Vec<u8>>()
    }

    /// Scans inward from both ends, skipping non-alphanumeric ASCII characters
    /// and comparing the remaining characters case-insensitively.
    /// Takes O(n) time and O(1) extra space, where n is the input length.
    pub fn is_palindrome_two_pointers(s: String) -> bool {
        let (mut left, mut right) = (0, s.len() - 1);
        let s = s.as_bytes();
        while left < right {
            while left < right && !s[left].is_ascii_alphanumeric() {
                left += 1;
            }
            while left < right && !s[right].is_ascii_alphanumeric() {
                right -= 1;
            }
            // The pointers may meet while skipping characters, leaving no pair to compare.
            if left >= right {
                break;
            }
            if s[left].to_ascii_lowercase() != s[right].to_ascii_lowercase() {
                return false;
            }
            left += 1;
            right -= 1;
        }
        true
    }
}
