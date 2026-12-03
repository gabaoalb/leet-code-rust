use leet_code_rust::problems::best_time_to_buy_and_sell_stock::Solution;

#[test]
fn case_1() {
    // Arrange
    let prices = vec![7, 1, 5, 3, 6, 4];
    let expected = 5;

    // Act
    let result = Solution::max_profit_two_pointer(prices);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case_2() {
    // Arrange
    let prices = vec![7, 6, 4, 3, 1];
    let expected = 0;

    // Act
    let result = Solution::max_profit_two_pointer(prices);

    // Assert
    assert_eq!(result, expected);
}
