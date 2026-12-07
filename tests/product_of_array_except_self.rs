use leet_code_rust::problems::product_of_array_except_self::Solution;

#[test]
pub fn case1() {
    // Arrange
    let nums = vec![1, 2, 3, 4];
    let expected = vec![24, 12, 8, 6];

    // Act
    let result = Solution::product_except_self(nums);

    // Assert
    assert_eq!(result, expected);
}

#[test]
pub fn case2() {
    // Arrange
    let nums = vec![-1, 1, 0, -3, 3];
    let expected = vec![0, 0, 9, 0, 0];

    // Act
    let result = Solution::product_except_self(nums);

    // Assert
    assert_eq!(result, expected);
}
