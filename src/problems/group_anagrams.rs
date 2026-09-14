use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /// Sorting-based solution to group anagrams together.
    pub fn group_anagrams_sorting(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut map: HashMap<Vec<char>, Vec<String>> = HashMap::new();
        for s in strs {
            let mut chars: Vec<char> = s.chars().collect();
            chars.sort_unstable();
            map.entry(chars).or_default().push(s);
        }
        map.into_values().collect()
    }

    /// HashTable-based solution to group anagrams together.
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
