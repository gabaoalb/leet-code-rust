use leet_code_rust::problems::two_sum::Solution;

#[test]
fn case_1() {
    // Arrange
    let nums = vec![2, 7, 11, 15];
    let target = 9;
    let expected = vec![0, 1];

    // Act
    let result = Solution::two_sum(nums, target);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case_2() {
    // Arrange
    let nums = vec![3, 2, 4];
    let target = 6;
    let expected = vec![1, 2];

    // Act
    let result = Solution::two_sum(nums, target);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case_3() {
    // Arrange
    let nums = vec![3, 3];
    let target = 6;
    let expected = vec![0, 1];

    // Act
    let result = Solution::two_sum(nums, target);

    // Assert
    assert_eq!(result, expected);
}
