use super::*;

fn check_stop(text: &str) -> Stop {
    let parser = Parser::probe(text);
    assert!(parser.read_check().is_none(), "{text:?} reads");
    parser.stop()
}

fn words(expected: &[&str]) -> Vec<String> {
    expected.iter().map(|word| word.to_string()).collect()
}

#[test]
fn a_check_stops_at_the_word_no_reading_takes_and_lists_the_words_it_could_take() {
    assert_eq!(
        check_stop("approved_by is a non empty string"),
        Stop {
            column: 18,
            expected: words(&["boolean", "list", "non-empty", "number", "object", "string"]),
        }
    );
}
