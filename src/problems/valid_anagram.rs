use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /// Sorting approach: sort both strings and compare them.
    pub fn is_anagram_sorting(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false;
        }

        let mut s_chars: Vec<char> = s.chars().collect();
        let mut t_chars: Vec<char> = t.chars().collect();

        s_chars.sort_unstable();
        t_chars.sort_unstable();

        s_chars == t_chars
    }

    /// Hash map approach: count character occurrences in both strings and compare them.
    pub fn is_anagram_hash_map(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false;
        }

        let mut char_count: HashMap<char, i32> = HashMap::new();
        for c in s.chars() {
            *char_count.entry(c).or_insert(0) += 1;
        }

        for c in t.chars() {
            if let Some(count) = char_count.get_mut(&c) {
                *count -= 1;
                if *count == 0 {
                    char_count.remove(&c);
                }
            } else {
                return false;
            }
        }

        char_count.is_empty()
    }

    /// Functional hash map approach: use fold to build character count maps and compare them.
    pub fn is_anagram_hash_map_functional(s: String, t: String) -> bool {
        let hash_map: HashMap<char, i32> = s.chars().fold(HashMap::new(), |mut map, c| {
            *map.entry(c).or_insert(0) += 1;
            map
        });

        let hash_map = t.chars().fold(hash_map, |mut map, c| {
            *map.entry(c).or_insert(0) -= 1;
            map
        });

        hash_map.values().all(|&v| v == 0)
    }

    /// Hash table approach: use a fixed-size array to count character occurrences.
    pub fn is_anagram_hash_table(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false;
        }

        let mut char_count: [i32; 26] = [0; 26];
        for c in s.chars() {
            char_count[(c as u8 - b'a') as usize] += 1;
        }

        for c in t.chars() {
            char_count[(c as u8 - b'a') as usize] -= 1;
            if char_count[(c as u8 - b'a') as usize] < 0 {
                return false;
            }
        }

        true
    }
}
