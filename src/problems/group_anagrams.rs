use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /// Groups anagrams by sorting each string's characters and using them as the map key.
    ///
    /// Expected time is O(n · (1 + k log(k + 1))), where n is the number of strings
    /// and k is the maximum string length in characters.
    /// Auxiliary space is O(n · (1 + k)) for the map and its sorted keys.
    pub fn group_anagrams_sorting(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut map: HashMap<Vec<char>, Vec<String>> = HashMap::new();
        for s in strs {
            let mut chars: Vec<char> = s.chars().collect();
            chars.sort_unstable();
            map.entry(chars).or_default().push(s);
        }
        map.into_values().collect()
    }

    /// Groups anagrams by using each string's counts of the 26 lowercase English letters as the map key.
    ///
    /// Expected time is O(n · (1 + k)), where n is the number of strings and k is the maximum string length.
    /// Auxiliary space is O(n) because each map key holds a fixed-size count array.
    /// Assumes lowercase English letters and at most 255 occurrences of any letter per string.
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
