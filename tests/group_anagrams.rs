use leet_code_rust::{problems::group_anagrams::Solution, vec_of_strings};

/// The solutions build their output from a `HashMap`, so the order of the
/// groups is not deterministic. Sort the outer `Vec` before comparing; the
/// order *within* each group is stable, since it follows the input order.
fn normalized(mut groups: Vec<Vec<String>>) -> Vec<Vec<String>> {
    groups.sort();
    groups
}

#[test]
fn case_1() {
    assert_eq!(
        normalized(Solution::group_anagrams_sorting(vec_of_strings![
            "eat", "tea", "tan", "ate", "nat", "bat"
        ])),
        normalized(vec![
            vec_of_strings!["bat"],
            vec_of_strings!["tan", "nat"],
            vec_of_strings!["eat", "tea", "ate"],
        ])
    );
}

#[test]
fn case_2() {
    assert_eq!(
        normalized(Solution::group_anagrams_hash_table(vec_of_strings![""])),
        normalized(vec![vec_of_strings![""]])
    );
}

#[test]
fn case_3() {
    assert_eq!(
        normalized(Solution::group_anagrams_sorting(vec_of_strings!["a"])),
        normalized(vec![vec_of_strings!["a"]])
    );
}

#[test]
fn groups_duplicate_strings() {
    assert_eq!(
        normalized(Solution::group_anagrams(vec_of_strings!["a", "a", "b"])),
        normalized(vec![vec_of_strings!["a", "a"], vec_of_strings!["b"]])
    );
}
