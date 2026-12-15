use leet_code_rust::problems::longest_consecutive_sequence::Solution;

#[test]
fn case1() {
    // Arrange
    let nums = vec![100, 4, 200, 1, 3, 2];
    let expected = 4;

    // Act
    let result = Solution::longest_consecutive_hashmap(nums);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case2() {
    // Arrange
    let nums = vec![0, 3, 7, 2, 5, 8, 4, 6, 0, 1];
    let expected = 9;

    // Act
    let result = Solution::longest_consecutive_hashmap(nums);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case3() {
    // Arrange
    let nums = vec![1, 2, 0, 1];
    let expected = 3;

    // Act
    let result = Solution::longest_consecutive_hashmap(nums);

    // Assert
    assert_eq!(result, expected);
}
