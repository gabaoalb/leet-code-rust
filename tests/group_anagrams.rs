use leet_code_rust::problems::group_anagrams::Solution;

#[test]
fn case_1() {
    // Arrange
    let strs = vec![
        "eat".to_string(),
        "tea".to_string(),
        "tan".to_string(),
        "ate".to_string(),
        "nat".to_string(),
        "bat".to_string(),
    ];

    let result = Solution::group_anagrams(strs);
    let expected = vec![
        vec!["eat".to_string(), "tea".to_string(), "ate".to_string()],
        vec!["tan".to_string(), "nat".to_string()],
        vec!["bat".to_string()],
    ];
    assert_eq!(result.len(), expected.len());
}

#[test]
fn case_2() {
    let strs = vec!["".to_string()];
    let result = Solution::group_anagrams(strs);
    let expected = vec![vec!["".to_string()]];
    assert_eq!(result.len(), expected.len());
}

#[test]
fn case_3() {
    let strs = vec!["a".to_string(), "a".to_string(), "b".to_string()];
    let result = Solution::group_anagrams(strs);
    let expected = vec![
        vec!["a".to_string(), "a".to_string()],
        vec!["b".to_string()],
    ];
    assert_eq!(result.len(), expected.len());
}
