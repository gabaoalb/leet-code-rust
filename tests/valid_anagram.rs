use leet_code_rust::problems::valid_anagram::Solution;

#[test]
fn case_1() {
    // Arrange
    let s = String::from("anagram");
    let t = String::from("nagaram");

    // Act
    let result = Solution::is_anagram_hash_table(s, t);

    // Assert
    assert!(result);
}

#[test]
fn case_2() {
    // Arrange
    let s = String::from("rat");
    let t = String::from("car");

    // Act
    let result = Solution::is_anagram_hash_table(s, t);

    // Assert
    assert!(!result);
}
