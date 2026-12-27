use leet_code_rust::problems::koko_eating_bananas::Solution;

#[test]
fn case1() {
    // Arrange
    let piles = vec![3, 6, 7, 11];
    let h = 8;
    let expected = 4;

    // Act
    let result = Solution::min_eating_speed_binary_search(piles, h);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case2() {
    // Arrange
    let piles = vec![30, 11, 23, 4, 20];
    let h = 5;
    let expected = 30;

    // Act
    let result = Solution::min_eating_speed_binary_search(piles, h);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case3() {
    // Arrange
    let piles = vec![30, 11, 23, 4, 20];
    let h = 6;
    let expected = 23;

    // Act
    let result = Solution::min_eating_speed_binary_search(piles, h);

    // Assert
    assert_eq!(result, expected);
}
