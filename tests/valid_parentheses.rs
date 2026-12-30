use leet_code_rust::problems::valid_parentheses::Solution;

#[test]
fn case1() {
    // Arrange
    let s = String::from("()");
    let expected = true;

    // Act
    let result = Solution::is_valid_stack(s);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case2() {
    // Arrange
    let s = String::from("()[]{}");
    let expected = true;

    // Act
    let result = Solution::is_valid_stack(s);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case3() {
    // Arrange
    let s = String::from("(]");
    let expected = false;

    // Act
    let result = Solution::is_valid_stack(s);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case4() {
    // Arrange
    let s = String::from("([])");
    let expected = true;

    // Act
    let result = Solution::is_valid_stack(s);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case5() {
    // Arrange
    let s = String::from("([)]");
    let expected = false;

    // Act
    let result = Solution::is_valid_stack(s);

    // Assert
    assert_eq!(result, expected);
}
