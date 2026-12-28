use scraper::Html;

pub fn html_to_text(content: &str) -> String {
    if content.contains(['<', '&']) {
        Html::parse_fragment(content)
            .root_element()
            .text()
            .flat_map(str::split_whitespace)
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        content.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::list_items("<li>Rust</li><li>Go</li>", "Rust Go")]
    #[case::symbols_html_encoded("C&#43;&#43; &amp; C#", "C++ & C#")]
    #[case::multiline_str(
        "plain text
            with some
            line breaks",
        "plain text with some line breaks"
    )]
    #[case::str_with_lt("gross < 50k", "gross < 50k")]
    #[case::empty_str("", "")]
    fn html_to_text_extracts_plain_text(#[case] input: &str, #[case] expected_output: &str) {
        let output = html_to_text(input);

        assert_eq!(output, expected_output);
    }
}
