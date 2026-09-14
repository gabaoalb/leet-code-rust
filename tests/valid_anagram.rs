use leet_code_rust::problems::valid_anagram::Solution;

#[test]
fn case_1() {
    assert!(Solution::is_anagram_hash_table(
        String::from("anagram"),
        String::from("nagaram")
    ));
}

#[test]
fn case_2() {
    assert!(!Solution::is_anagram_hash_table(
        String::from("rat"),
        String::from("car")
    ));
}
