//! What Assurance Forge keeps of the `Artifact` a Solution cites as tagged
//! values, SACM 2.3 having no feature for it: its owner and its approval
//! status (V38 of `docs/standards/sacm-gsn-mapping.md`, #1416). Read by the
//! evidence register and by SCCG's pre-checks alike.

use sacm::model::{Document, MultiLangString, SacmElement};

/// The key of the `TaggedValue` of an `Artifact` that holds the person or
/// team responsible for it, as the C++ application wrote it (V38, #1416).
pub const OWNER_KEY: &str = "assuranceForge.evidence.owner";
/// The key of the one that holds its approval status (V38, #1416).
pub const STATUS_KEY: &str = "assuranceForge.evidence.status";

/// V38: the text of the first `TaggedValue` `key` of `element`, as written:
/// its first value with one, a term's value for an `ExpressionLangString`
/// (L8); `None` for none, or for spaces alone.
pub fn tag_text(document: &Document, element: SacmElement<'_>, key: &str) -> Option<String> {
    let content = element.tagged_value(key)?.content()?;
    let at = first_text(document, content)?;
    af_terms::text::value_text(document, &content.values()[at]).map(str::to_owned)
}

/// Where in `content` the first value with a text is.
pub fn first_text(document: &Document, content: &MultiLangString) -> Option<usize> {
    content.values().iter().position(|value| {
        af_terms::text::value_text(document, value).is_some_and(|text| !text.trim().is_empty())
    })
}

/// Every `TaggedValue` of `element` with the key `key`, matched as
/// `SacmElement::tagged_value` matches the first.
pub fn keyed<'d>(
    element: SacmElement<'d>,
    key: &'static str,
) -> impl Iterator<Item = SacmElement<'d>> {
    element.tagged_values().filter(move |tag| {
        tag.key().is_some_and(|held| {
            held.values()
                .iter()
                .any(|value| value.content() == Some(key))
        })
    })
}
