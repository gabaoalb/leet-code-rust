pub struct Solution;

impl Solution {
    pub fn is_palindrome_reverse_string(s: String) -> bool {
        let newstr: Vec<u8> = s
            .bytes()
            .filter(|b| b.is_ascii_alphanumeric())
            .map(|b| b.to_ascii_lowercase())
            .collect();

        newstr == newstr.iter().cloned().rev().collect::<Vec<u8>>()
    }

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
