#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Punct,
    Tag,
    Attr,
    Value,
    Text,
}

impl Kind {
    pub fn key(self) -> &'static str {
        match self {
            Kind::Punct => "punct",
            Kind::Tag => "tag",
            Kind::Attr => "attr",
            Kind::Value => "value",
            Kind::Text => "text",
        }
    }
}

fn is_name(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, '_' | '.' | '-')
}

/// Splits an XML text into the pieces a viewer colors; joined back, they give the same text.
pub fn highlight(xml: &str) -> Vec<(Kind, String)> {
    let mut tokens: Vec<(Kind, String)> = Vec::new();
    let mut push = |kind: Kind, text: &str| match tokens.last_mut() {
        Some((Kind::Text, last)) if kind == Kind::Text => last.push_str(text),
        _ => tokens.push((kind, text.to_string())),
    };
    let mut rest = xml;
    let mut after_open = false;
    while let Some(first) = rest.chars().next() {
        let (kind, length) = if rest.starts_with("</") || rest.starts_with("/>") {
            (Kind::Punct, 2)
        } else if first == '<' || first == '>' {
            (Kind::Punct, 1)
        } else if first == '"' {
            (Kind::Value, rest[1..].find('"').map_or(rest.len(), |end| end + 2))
        } else if is_name(first) {
            let length = rest.find(|character| !is_name(character)).unwrap_or(rest.len());
            let kind = if after_open {
                Kind::Tag
            } else if rest[length..].starts_with('=') {
                Kind::Attr
            } else {
                Kind::Text
            };
            (kind, length)
        } else {
            (Kind::Text, first.len_utf8())
        };
        after_open = kind == Kind::Punct && rest.starts_with('<');
        push(kind, &rest[..length]);
        rest = &rest[length..];
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIGURATION: &str =
        "<Configuration>\n  <Add OfficeClientEdition=\"64\" Channel=\"PerpetualVL2024\">\n    <Language ID=\"es-es\" />\n  </Add>\n</Configuration>";

    #[test]
    fn the_pieces_join_back_into_the_same_text() {
        assert_eq!(highlight(CONFIGURATION).into_iter().map(|(_, text)| text).collect::<String>(), CONFIGURATION);
    }

    #[test]
    fn tags_attributes_values_and_punctuation_get_their_own_kind() {
        let found = highlight("<Add OfficeClientEdition=\"64\"><Language ID=\"es-es\" /></Add>");
        let expected = [
            (Kind::Punct, "<"),
            (Kind::Tag, "Add"),
            (Kind::Text, " "),
            (Kind::Attr, "OfficeClientEdition"),
            (Kind::Text, "="),
            (Kind::Value, "\"64\""),
            (Kind::Punct, ">"),
            (Kind::Punct, "<"),
            (Kind::Tag, "Language"),
            (Kind::Text, " "),
            (Kind::Attr, "ID"),
            (Kind::Text, "="),
            (Kind::Value, "\"es-es\""),
            (Kind::Text, " "),
            (Kind::Punct, "/>"),
            (Kind::Punct, "</"),
            (Kind::Tag, "Add"),
            (Kind::Punct, ">"),
        ];
        assert_eq!(found, expected.map(|(kind, text)| (kind, text.to_string())));
    }
}
