use leet_code_rust::{problems::add_two_numbers::Solution, utils::list_node::VecToLinkedList};

#[test]
//#[ignore]
fn case_1() {
    // Arrange
    let l1 = vec![2, 4, 3].to_linked_list();
    let l2 = vec![5, 6, 4].to_linked_list();
    let expected = vec![7, 0, 8].to_linked_list();

    // Act
    let result = Solution::add_two_numbers_iterative(l1, l2);

    // Assert
    assert_eq!(result, expected);
}

#[test]
// #[ignore]
fn case_2() {
    // Arrange
    let l1 = vec![0].to_linked_list();
    let l2 = vec![0].to_linked_list();
    let expected = vec![0].to_linked_list();

    // Act
    let result = Solution::add_two_numbers_iterative(l1, l2);

    // Assert
    assert_eq!(result, expected);
}

#[test]
// #[ignore]
fn case_3() {
    // Arrange
    let l1 = vec![9, 9, 9, 9, 9, 9, 9].to_linked_list();
    let l2 = vec![9, 9, 9, 9].to_linked_list();
    let expected = vec![8, 9, 9, 9, 0, 0, 0, 1].to_linked_list();

    // Act
    let result = Solution::add_two_numbers_iterative(l1, l2);

    // Assert
    assert_eq!(result, expected);
}

#[test]
// #[ignore]
fn case_1566() {
    // Arrange
    let l1 = vec![
        2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3,
        2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3,
        9,
    ]
    .to_linked_list();
    let l2 = vec![
        5, 6, 4, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3,
        2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 2, 4, 3, 9, 9, 9,
        9,
    ]
    .to_linked_list();
    let expected = vec![
        7, 0, 8, 4, 8, 6, 4, 8, 6, 4, 8, 6, 4, 8, 6, 4, 8, 6, 4, 8, 6, 4, 8, 6, 4, 8, 6, 4, 8, 6,
        4, 8, 6, 4, 8, 6, 4, 8, 6, 4, 8, 6, 4, 8, 6, 4, 8, 6, 4, 8, 6, 4, 8, 6, 4, 8, 6, 1, 4, 3,
        9, 1,
    ]
    .to_linked_list();

    // Act
    let result = Solution::add_two_numbers_iterative(l1, l2);

    // Assert
    assert_eq!(result, expected);
}
