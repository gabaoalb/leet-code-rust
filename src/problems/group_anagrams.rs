use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /// Groups anagrams by using each string's sorted characters as the map key.
    ///
    /// For n strings of maximum length k, expected time is O(n (1 + k log(k + 1))).
    pub fn group_anagrams_sorting(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut map: HashMap<Vec<char>, Vec<String>> = HashMap::new();
        for s in strs {
            let mut chars: Vec<char> = s.chars().collect();
            chars.sort_unstable();
            map.entry(chars).or_default().push(s);
        }
        map.into_values().collect()
    }

    /// Groups anagrams by counting the 26 lowercase English letters.
    ///
    /// Each count fits in a u8 because the problem limits strings to 100 bytes.
    /// For n strings of maximum length k, expected time is O(n (1 + k)).
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        Self::group_anagrams_hash_table(strs)
    }

    /// Groups anagrams by counting lowercase English letters.
    pub fn group_anagrams_hash_table(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut map: HashMap<[u8; 26], Vec<String>> = HashMap::new();
        for s in strs {
            let mut count = [0; 26];
            for b in s.bytes() {
                count[(b - b'a') as usize] += 1;
            }
            map.entry(count).or_default().push(s);
        }
        map.into_values().collect()
    }
}
