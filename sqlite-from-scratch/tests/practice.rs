//! A learning test. Predict the two counts before you run it.

#[test]
fn bytes_and_chars_can_differ() {
    let word = "café";
    assert_eq!(word.chars().count(), 4);
    assert_eq!(word.len(), 5);
}
