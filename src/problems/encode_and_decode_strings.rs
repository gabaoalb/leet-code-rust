use std::fmt::Write;

pub struct Solution;

impl Solution {
    /// Encodes each string as its byte length, a slash, and its contents.
    /// This version formats each entry into a temporary string before collecting.
    pub fn encode_functional(strs: Vec<String>) -> String {
        strs.iter().map(|s| format!("{}/{}", s.len(), s)).collect()
    }

    /// Writes each length prefix and its contents directly to the output buffer.
    pub fn encode(strs: Vec<String>) -> String {
        let mut encoded = String::new();
        for s in &strs {
            let _ = write!(encoded, "{}/{}", s.len(), s);
        }
        encoded
    }

    /// Decodes input produced by either encoder using byte offsets.
    pub fn decode(s: String) -> Vec<String> {
        let mut position = 0;
        let mut vec_strs: Vec<String> = Vec::new();

        while position < s.len() {
            let Some(offset) = s[position..].find('/') else {
                break;
            };
            let slash_index = position + offset;

            let Ok(length) = s[position..slash_index].parse::<usize>() else {
                break;
            };
            let start = slash_index + 1;
            // The length determines where the contents end, even if they contain slashes.
            let end = start + length;

            let str = &s[start..end];
            vec_strs.push(str.to_string());
            position = end;
        }

        vec_strs
    }
}
