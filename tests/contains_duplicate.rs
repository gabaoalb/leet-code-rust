use leet_code_rust::problems::contains_duplicate::Solution;

#[test]
fn case_1() {
    // Arrange
    let nums = vec![1, 2, 3, 1];

    // Act
    let result = Solution::contains_duplicate_hash_set_length(nums);

    // Assert
    assert!(result);
}

#[test]
fn case_2() {
    // Arrange
    let nums = vec![1, 2, 3, 4];

    // Act
    let result = Solution::contains_duplicate_hash_set_length(nums);

    // Assert
    assert!(!result);
}

#[test]
fn case_3() {
    // Arrange
    let nums = vec![1, 1, 1, 3, 3, 4, 3, 2, 4, 2];

    // Act
    let result = Solution::contains_duplicate_hash_set_length(nums);

    // Assert
    assert!(result);
}
