use leet_code_rust::{problems::group_anagrams::Solution, vec_of_strings};

/// The solutions build their output from a `HashMap`, so the order of the
/// groups is not deterministic. Sort the outer `Vec` before comparing; the
/// order *within* each group is stable, since it follows the input order.
fn normalized(mut groups: Vec<Vec<String>>) -> Vec<Vec<String>> {
    groups.sort();
    groups
}

#[test]
fn case_1() {
    // Arrange
    let strs = vec_of_strings!["eat", "tea", "tan", "ate", "nat", "bat"];
    let expected = vec![
        vec_of_strings!["bat"],
        vec_of_strings!["tan", "nat"],
        vec_of_strings!["eat", "tea", "ate"],
    ];

    // Act
    let result = Solution::group_anagrams_hash_table(strs);

    // Assert
    assert_eq!(normalized(result), normalized(expected));
}

#[test]
fn case_2() {
    // Arrange
    let strs = vec_of_strings![""];
    let expected = vec![vec_of_strings![""]];

    // Act
    let result = Solution::group_anagrams_hash_table(strs);

    // Assert
    assert_eq!(normalized(result), normalized(expected));
}

#[test]
fn case_3() {
    // Arrange
    let strs = vec_of_strings!["a"];
    let expected = vec![vec_of_strings!["a"]];

    // Act
    let result = Solution::group_anagrams_hash_table(strs);

    // Assert
    assert_eq!(normalized(result), normalized(expected));
}
