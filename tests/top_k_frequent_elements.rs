use leet_code_rust::problems::top_k_frequent_elements::Solution;

#[test]
fn case_1() {
    // Arrange
    let nums = vec![1, 1, 1, 2, 2, 3];
    let k = 2;
    let expected = vec![1, 2];

    // Act
    let mut result = Solution::top_k_frequent_bucket_sort(nums.clone(), k);
    result.sort_unstable();

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case_2() {
    // Arrange
    let nums = vec![1];
    let k = 1;
    let expected = vec![1];

    // Act
    let mut result = Solution::top_k_frequent_bucket_sort(nums.clone(), k);
    result.sort_unstable();

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case_3() {
    // Arrange
    let nums = vec![1, 2, 1, 2, 1, 2, 3, 1, 3, 2];
    let k = 2;
    let expected = vec![1, 2];

    // Act
    let mut result = Solution::top_k_frequent_bucket_sort(nums.clone(), k);
    result.sort_unstable();

    // Assert
    assert_eq!(result, expected);
}
