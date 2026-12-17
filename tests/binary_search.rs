use leet_code_rust::problems::binary_search::Solution;

#[test]
fn case1() {
    // Arrange
    let nums = vec![-1, 0, 3, 5, 9, 12];
    let target = 9;
    let expected = 4;

    // Act
    let result = Solution::search_recursive(nums, target);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case2() {
    // Arrange
    let nums = vec![-1, 0, 3, 5, 9, 12];
    let target = 2;
    let expected = -1;

    // Act
    let result = Solution::search_recursive(nums, target);

    // Assert
    assert_eq!(result, expected);
}
