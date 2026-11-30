use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /// Groups anagrams by using each string's sorted characters as the map key.
    ///
    /// For n strings of maximum length k, expected time is O(n (1 + k log(k + 1))).
    pub fn group_anagrams_sorting(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut map: HashMap<String, Vec<String>> = HashMap::new();
        for s in &strs {
            let mut chars: Vec<char> = s.chars().collect();
            chars.sort_unstable();
            let key = chars.into_iter().collect::<String>();
            map.entry(key).or_default().push(s.clone());
        }

        map.into_values().collect()
    }

    /// Groups anagrams by using the counts of the 26 lowercase English letters as the map key.
    ///
    /// Each count fits in a u8 because the problem limits strings to 100 bytes.
    /// For n strings of maximum length k, expected time is O(n (1 + k)).
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut result: HashMap<[u8; 26], Vec<String>> = HashMap::new();
        for s in &strs {
            let count = s.bytes().fold([0u8; 26], |mut acc, c| {
                acc[(c - b'a') as usize] += 1;
                acc
            });
            result.entry(count).or_default().push(s.clone());
        }

        result.into_values().collect()
    }
}
