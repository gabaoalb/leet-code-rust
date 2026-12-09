use leet_code_rust::problems::single_number::Solution;

#[test]
fn case_1() {
    // Arrange
    let nums = vec![2, 2, 1];
    let expected = 1;

    // Act
    let result = Solution::single_number_sorting(nums);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case_2() {
    // Arrange
    let nums = vec![4, 1, 2, 1, 2];
    let expected = 4;

    // Act
    let result = Solution::single_number_sorting(nums);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case_3() {
    // Arrange
    let nums = vec![1];
    let expected = 1;

    // Act
    let result = Solution::single_number_sorting(nums);

    // Assert
    assert_eq!(result, expected);
}
