use leet_code_rust::problems::valid_palindrome::Solution;

#[test]
fn case1() {
    // Arrange
    let s = String::from("A man, a plan, a canal: Panama");
    let expected = true;

    // Act
    let result = Solution::is_palindrome_two_pointers(s);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case2() {
    // Arrange
    let s = String::from("race a car");
    let expected = false;

    // Act
    let result = Solution::is_palindrome_two_pointers(s);

    // Assert
    assert_eq!(result, expected);
}

#[test]
fn case3() {
    // Arrange
    let s = String::from(" ");
    let expected = true;

    // Act
    let result = Solution::is_palindrome_two_pointers(s);

    // Assert
    assert_eq!(result, expected);
}
