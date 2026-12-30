pub struct Solution;

impl Solution {
    /// Repeatedly removes adjacent matching bracket pairs until no more remain.
    /// The input is valid if all brackets can be removed.
    /// Takes O(n²) time in the worst case and O(n) extra space.
    pub fn is_valid_brute_force(s: String) -> bool {
        let mut s = s;
        while s.contains("()") || s.contains("[]") || s.contains("{}") {
            s = s.replace("()", "");
            s = s.replace("[]", "");
            s = s.replace("{}", "");
        }
        s.is_empty()
    }

    /// Tracks unmatched opening brackets in a stack and checks each closing
    /// bracket against the most recent opening bracket.
    /// Takes O(n) time and O(n) extra space in the worst case.
    pub fn is_valid_stack(s: String) -> bool {
        let mut stack = Vec::new();
        for c in s.chars() {
            match c {
                '(' | '[' | '{' => stack.push(c),
                ')' => {
                    if stack.pop() != Some('(') {
                        return false;
                    }
                }
                ']' => {
                    if stack.pop() != Some('[') {
                        return false;
                    }
                }
                '}' => {
                    if stack.pop() != Some('{') {
                        return false;
                    }
                }
                _ => {}
            }
        }
        // Any remaining opening brackets are unmatched.
        stack.is_empty()
    }
}
