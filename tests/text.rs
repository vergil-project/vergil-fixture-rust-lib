//! Tests for the text functions.

use vergil_fixture_rust_lib::{
    first_word, initials, is_palindrome, last_word, letter_count, longest_word, nth_word,
    reverse_words, second_word, shortest_word, title_case, unique_word_count, word_count,
    word_lengths,
};

#[test]
fn word_count_counts_whitespace_separated_words() {
    assert_eq!(word_count("the quick  brown\tfox\n"), 4);
}

#[test]
fn word_count_of_blank_text_is_zero() {
    assert_eq!(word_count(""), 0);
    assert_eq!(word_count(" \n\t "), 0);
}

#[test]
fn initials_takes_the_first_letter_of_each_word() {
    assert_eq!(initials("Ada Lovelace"), "AL");
}

#[test]
fn initials_upper_cases_the_letters() {
    assert_eq!(initials("grace brewster murray hopper"), "GBMH");
}

#[test]
fn initials_handles_non_ascii_letters() {
    assert_eq!(initials("émilie du châtelet"), "ÉDC");
}

#[test]
fn initials_of_blank_text_is_empty() {
    assert_eq!(initials("   "), "");
}

#[test]
fn reverse_words_reverses_the_word_order() {
    assert_eq!(reverse_words("Ada Lovelace"), "Lovelace Ada");
}

#[test]
fn reverse_words_joins_with_single_spaces() {
    assert_eq!(
        reverse_words("  the quick\t\tbrown\nfox "),
        "fox brown quick the"
    );
}

#[test]
fn reverse_words_keeps_a_single_word() {
    assert_eq!(reverse_words("émilie"), "émilie");
}

#[test]
fn reverse_words_of_blank_text_is_empty() {
    assert_eq!(reverse_words(""), "");
    assert_eq!(reverse_words(" \n\t "), "");
}

#[test]
fn longest_word_finds_the_longest_word() {
    assert_eq!(longest_word("Ada Lovelace"), Some("Lovelace"));
}

#[test]
fn longest_word_keeps_the_first_of_equally_long_words() {
    assert_eq!(longest_word("the quick brown fox"), Some("quick"));
}

#[test]
fn longest_word_counts_characters_not_bytes() {
    assert_eq!(longest_word("émilie abcdef"), Some("émilie"));
    assert_eq!(longest_word("abcdef émilie"), Some("abcdef"));
}

#[test]
fn longest_word_splits_on_any_whitespace() {
    assert_eq!(longest_word("  a\tbb\nccc "), Some("ccc"));
}

#[test]
fn longest_word_of_blank_text_is_none() {
    assert_eq!(longest_word(""), None);
    assert_eq!(longest_word(" \n\t "), None);
}

#[test]
fn letter_count_skips_whitespace() {
    assert_eq!(letter_count("  the quick\tbrown\nfox "), 16);
}

#[test]
fn letter_count_counts_characters_not_bytes() {
    assert_eq!(letter_count("émilie"), 6);
}

#[test]
fn letter_count_of_blank_text_is_zero() {
    assert_eq!(letter_count(""), 0);
    assert_eq!(letter_count(" \n\t "), 0);
}

#[test]
fn title_case_capitalizes_each_word() {
    assert_eq!(title_case("ada lovelace"), "Ada Lovelace");
}

#[test]
fn title_case_lower_cases_the_rest_of_each_word() {
    assert_eq!(title_case("GRACE hOPPER"), "Grace Hopper");
}

#[test]
fn title_case_joins_with_single_spaces() {
    assert_eq!(
        title_case("  the quick\t\tbrown\nfox "),
        "The Quick Brown Fox"
    );
}

#[test]
fn title_case_handles_non_ascii_letters() {
    assert_eq!(title_case("émilie du CHÂTELET"), "Émilie Du Châtelet");
}

#[test]
fn title_case_of_blank_text_is_empty() {
    assert_eq!(title_case(""), "");
    assert_eq!(title_case(" \n\t "), "");
}

#[test]
fn is_palindrome_accepts_a_palindrome() {
    assert!(is_palindrome("racecar"));
}

#[test]
fn is_palindrome_rejects_a_non_palindrome() {
    assert!(!is_palindrome("Ada Lovelace"));
}

#[test]
fn is_palindrome_ignores_whitespace_and_case() {
    assert!(is_palindrome("Never odd\tor  EVEN\n"));
}

#[test]
fn is_palindrome_handles_non_ascii_letters() {
    assert!(is_palindrome("Été"));
    assert!(!is_palindrome("été e"));
}

#[test]
fn is_palindrome_of_blank_text_is_true() {
    assert!(is_palindrome(""));
    assert!(is_palindrome(" \n\t "));
}

#[test]
fn shortest_word_finds_the_shortest_word() {
    assert_eq!(shortest_word("Ada Lovelace"), Some("Ada"));
}

#[test]
fn shortest_word_keeps_the_first_of_equally_short_words() {
    assert_eq!(shortest_word("quick fox the brown"), Some("fox"));
}

#[test]
fn shortest_word_counts_characters_not_bytes() {
    assert_eq!(shortest_word("été abc"), Some("été"));
    assert_eq!(shortest_word("abc été"), Some("abc"));
}

#[test]
fn shortest_word_splits_on_any_whitespace() {
    assert_eq!(shortest_word("  ccc\tbb\na "), Some("a"));
}

#[test]
fn shortest_word_of_blank_text_is_none() {
    assert_eq!(shortest_word(""), None);
    assert_eq!(shortest_word(" \n\t "), None);
}

#[test]
fn unique_word_count_counts_each_word_once() {
    assert_eq!(unique_word_count("the cat and the hat"), 4);
}

#[test]
fn unique_word_count_of_distinct_words_is_word_count() {
    assert_eq!(unique_word_count("the quick brown fox"), 4);
}

#[test]
fn unique_word_count_is_case_sensitive() {
    assert_eq!(unique_word_count("The the THE"), 3);
}

#[test]
fn unique_word_count_handles_non_ascii_words() {
    assert_eq!(unique_word_count("été Été été"), 2);
}

#[test]
fn unique_word_count_splits_on_any_whitespace() {
    assert_eq!(unique_word_count("  a\tb\na  b "), 2);
}

#[test]
fn unique_word_count_of_blank_text_is_zero() {
    assert_eq!(unique_word_count(""), 0);
    assert_eq!(unique_word_count(" \n\t "), 0);
}

#[test]
fn word_lengths_lists_each_word_length_in_order() {
    assert_eq!(word_lengths("Ada Lovelace"), vec![3, 8]);
}

#[test]
fn word_lengths_counts_characters_not_bytes() {
    assert_eq!(word_lengths("émilie du châtelet"), vec![6, 2, 8]);
}

#[test]
fn word_lengths_splits_on_any_whitespace() {
    assert_eq!(word_lengths("  a\tbb\n\nccc "), vec![1, 2, 3]);
}

#[test]
fn word_lengths_of_blank_text_is_empty() {
    assert_eq!(word_lengths(""), Vec::<usize>::new());
    assert_eq!(word_lengths(" \n\t "), Vec::<usize>::new());
}

#[test]
fn last_word_finds_the_last_word() {
    assert_eq!(last_word("Ada Lovelace"), Some("Lovelace"));
}

#[test]
fn last_word_keeps_a_single_word() {
    assert_eq!(last_word("émilie"), Some("émilie"));
}

#[test]
fn last_word_splits_on_any_whitespace() {
    assert_eq!(last_word("  a\tbb\nccc \n\t"), Some("ccc"));
}

#[test]
fn last_word_of_blank_text_is_none() {
    assert_eq!(last_word(""), None);
    assert_eq!(last_word(" \n\t "), None);
}

#[test]
fn first_word_finds_the_first_word() {
    assert_eq!(first_word("Ada Lovelace"), Some("Ada"));
}

#[test]
fn first_word_keeps_a_single_word() {
    assert_eq!(first_word("émilie"), Some("émilie"));
}

#[test]
fn first_word_splits_on_any_whitespace() {
    assert_eq!(first_word(" \n\t  a\tbb\nccc "), Some("a"));
}

#[test]
fn first_word_of_blank_text_is_none() {
    assert_eq!(first_word(""), None);
    assert_eq!(first_word(" \n\t "), None);
}

#[test]
fn nth_word_finds_the_nth_word() {
    assert_eq!(nth_word("the quick  brown fox", 2), Some("brown"));
}

#[test]
fn nth_word_zero_is_the_first_word() {
    assert_eq!(nth_word("  the quick", 0), Some("the"));
}

#[test]
fn nth_word_out_of_range_is_none() {
    assert_eq!(nth_word("Ada Lovelace", 2), None);
    assert_eq!(nth_word("Ada Lovelace", 1), Some("Lovelace"));
}

#[test]
fn nth_word_splits_on_any_whitespace() {
    assert_eq!(nth_word(" \n\t  a\tbb\nccc ", 2), Some("ccc"));
}

#[test]
fn nth_word_of_blank_text_is_none() {
    assert_eq!(nth_word("", 0), None);
    assert_eq!(nth_word(" \n\t ", 0), None);
}

#[test]
fn second_word_finds_the_second_word() {
    assert_eq!(second_word("the quick  brown fox"), Some("quick"));
}

#[test]
fn second_word_of_one_word_is_none() {
    assert_eq!(second_word("Ada"), None);
}

#[test]
fn second_word_splits_on_any_whitespace() {
    assert_eq!(second_word(" \n\t  a\tbb\nccc "), Some("bb"));
}

#[test]
fn second_word_of_blank_text_is_none() {
    assert_eq!(second_word(""), None);
    assert_eq!(second_word(" \n\t "), None);
}
