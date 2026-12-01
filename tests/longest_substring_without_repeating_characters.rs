use leet_code_rust::problems::longest_substring_without_repeating_characters::Solution;

#[test]
fn case_1() {
    // Arrange
    let input = "abcabcbb".to_string();
    let expected = 3;

    // Act
    let result = Solution::length_of_longest_substring_sliding_window_optimized(input);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case_2() {
    // Arrange
    let input = "bbbbb".to_string();
    let expected = 1;

    // Act
    let result = Solution::length_of_longest_substring_sliding_window_optimized(input);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case_3() {
    // Arrange
    let input = "pwwkew".to_string();
    let expected = 3;

    // Act
    let result = Solution::length_of_longest_substring_sliding_window_optimized(input);

    // Assert
    assert_eq!(result, expected);
}
