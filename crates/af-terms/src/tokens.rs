//! A pattern's parameters as its texts write them (pattern templates plan,
//! TP5 and TP6; R34 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! GSN v3 Table 1:3-2: in an uninstantiated element "the token to be
//! instantiated is contained within curly brackets". A token is `{`, then
//! one character or more that are not a bracket or a line break and not
//! all space, then `}`: `{command}`, `{software Y}`. Angle brackets
//! (Figure 2:8-1, informative) are not a token (TP6): §1:2.1.2 gives them to
//! "descriptive text which will be replaced in its entirety", which real
//! statements also use for other things.
//!
//! A token is matched as written, braces and all, so `{command}` and
//! `{ command }` are two. The braces are what keeps a parameter's term from
//! being found as a bare word (TP5, L3).

/// Each token in `text`, braces and all, in text order, repeats included.
pub fn tokens(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(open) = text[at..].find('{').map(|offset| at + offset) {
        let inner = &text[open + 1..];
        let close = inner.find(|character: char| matches!(character, '{' | '}' | '\n' | '\r'));
        match close {
            Some(end) if inner[end..].starts_with('}') && !inner[..end].trim().is_empty() => {
                let token_end = open + 1 + end + 1;
                found.push(&text[open..token_end]);
                at = token_end;
            }
            // An empty or broken token: the scan goes on after its brace,
            // so the `{x}` of `{{x}` is found.
            _ => at = open + 1,
        }
    }
    found
}

/// Whether `text` is one token and nothing else, as a parameter's term is
/// written (TP5).
pub fn is_token(text: &str) -> bool {
    tokens(text) == [text]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tp6_a_token_is_in_curly_brackets() {
        assert_eq!(
            tokens("{command} checks {software Y} for {command}."),
            ["{command}", "{software Y}", "{command}"]
        );
        assert_eq!(tokens("{command} は引数を検査する"), ["{command}"]);
        // Angle brackets, empty braces, a brace not closed, one over two lines.
        assert!(tokens("<software Y> {} { } {open {a\nb} close}").is_empty());
        // A broken token does not hide the one after it.
        assert_eq!(tokens("{{x}} {y"), ["{x}"]);
        assert_eq!(tokens(""), Vec::<&str>::new());
    }

    #[test]
    fn tp5_a_parameter_is_written_as_one_token() {
        assert!(is_token("{command}"));
        assert!(is_token("{ command }"));
        assert!(!is_token("command"));
        assert!(!is_token("{command} "));
        assert!(!is_token("{a}{b}"));
        assert!(!is_token("{}"));
    }
}
