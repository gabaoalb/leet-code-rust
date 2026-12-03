use leet_code_rust::{problems::encode_and_decode_strings::Solution, vec_of_strings};

#[test]
fn case1() {
    // Arrange
    let strs: Vec<String> = vec_of_strings!("Hello", "World");

    // Act
    let encoded = Solution::encode(strs.clone());
    let decoded = Solution::decode(encoded);

    // Assert
    assert_eq!(strs, decoded);
}

#[test]
fn case2() {
    // Arrange
    let strs: Vec<String> = vec_of_strings!("Foo", "Bar", "Baz");

    // Act
    let encoded = Solution::encode(strs.clone());
    let decoded = Solution::decode(encoded);

    // Assert
    assert_eq!(strs, decoded);
}

#[test]
fn case3() {
    // Arrange
    let strs: Vec<String> = vec_of_strings!("", " ", "   ");

    // Act
    let encoded = Solution::encode(strs.clone());
    let decoded = Solution::decode(encoded);

    // Assert
    assert_eq!(strs, decoded);
}

#[test]
fn case4() {
    // Arrange
    let strs: Vec<String> = vec_of_strings!("a/b", "12/abc", "", "/");

    // Act
    let encoded = Solution::encode(strs.clone());
    let decoded = Solution::decode(encoded);

    // Assert
    assert_eq!(strs, decoded);
}
