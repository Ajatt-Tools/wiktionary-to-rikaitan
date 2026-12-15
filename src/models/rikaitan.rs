//! Rikaitan data model.
//!
//! Most of the structs and enums have been simplified and trimmed of unused fields for performance.
//!
//! Ported from the typescript [rikaitan-dict-builder] library. See also the [spec].
//!
//! [rikaitan-dict-builder]: https://github.com/Ajatt-Tools/rikaitan-dict-builder/tree/fa896204cc81b9e8140ef86a9ce3e3a2dc9b4077/src/types/rikaitan
//! [spec]: https://github.com/Ajatt-Tools/rikaitan/tree/main/ext/data/schemas

use serde::ser::{SerializeStruct, SerializeTuple, Serializer};
use serde::{Deserialize, Serialize};

use crate::{Map, lang::Lang, models::kaikki::Tag, tags::ScriptTag};

/// A custom type for a rikaitan dictionary.
///
/// This does not properly match anything in the rikaitan schemas. It is just convenient
/// to store some information that gets erased at [`RikaitanEntry`] level.
///
/// For instance, `term_bank` and `term_bank_form` are virtually the same to rikaitan, but
/// we want to remember that the [`RikaitanEntry`] in `term_bank_form` represent forms.
/// This allows to separate them when we write the rikaitan dictionary, but also to
/// easily be able to discriminate them when it comes to other formats made from the
/// rikaitan data model.
pub struct RikaitanDict {
    pub term_bank: Vec<TermBankEntry>,
    pub term_bank_form: Vec<TermBankEntryForm>,
    pub term_meta_bank: Vec<TermMetaBankEntry>,
}

impl RikaitanDict {
    pub const fn new(
        term_bank: Vec<TermBankEntry>,
        term_bank_form: Vec<TermBankEntryForm>,
        term_meta_bank: Vec<TermMetaBankEntry>,
    ) -> Self {
        Self {
            term_bank,
            term_bank_form,
            term_meta_bank,
        }
    }

    /// Flat iterator over type-erased [`RikaitanEntry`].
    pub fn into_iter_flat(self) -> impl Iterator<Item = RikaitanEntry> {
        self.term_bank
            .into_iter()
            .map(RikaitanEntry::TermBankEntry)
            .chain(
                self.term_bank_form
                    .into_iter()
                    .map(RikaitanEntry::TermBankEntryForm),
            )
            .chain(
                self.term_meta_bank
                    .into_iter()
                    .map(RikaitanEntry::TermMetaBankEntry),
            )
    }

    /// Grouped iterator over type-erased [`RikaitanEntry`].
    ///
    /// The label string should only be used to print progress to the CLI.
    pub fn into_iter_grouped(self) -> Vec<EntryGroup> {
        vec![
            EntryGroup::new(
                "term",
                self.term_bank
                    .into_iter()
                    .map(RikaitanEntry::TermBankEntry)
                    .collect(),
            ),
            EntryGroup::new(
                "form",
                self.term_bank_form
                    .into_iter()
                    .map(RikaitanEntry::TermBankEntryForm)
                    .collect(),
            ),
            EntryGroup::new(
                "meta",
                self.term_meta_bank
                    .into_iter()
                    .map(RikaitanEntry::TermMetaBankEntry)
                    .collect(),
            ),
        ]
    }
}

pub struct EntryGroup {
    pub label: &'static str,
    pub entries: Vec<RikaitanEntry>,
}

impl EntryGroup {
    const fn new(label: &'static str, entries: Vec<RikaitanEntry>) -> Self {
        Self { label, entries }
    }
}

#[derive(Debug, Serialize, Clone)]
#[serde(untagged)]
pub enum RikaitanEntry {
    TermBankEntry(TermBankEntry),         // 120 (24 * 5)
    TermBankEntryForm(TermBankEntryForm), // 120 (24 * 5)
    TermMetaBankEntry(TermMetaBankEntry), // 104
}

impl RikaitanEntry {
    pub const fn file_prefix(&self) -> &'static str {
        match self {
            Self::TermBankEntry(_) | Self::TermBankEntryForm(_) => "term_bank",
            Self::TermMetaBankEntry(_) => "term_meta_bank",
        }
    }

    pub const fn term(&self) -> &str {
        match self {
            Self::TermBankEntry(t) => t.term.as_str(),
            Self::TermBankEntryForm(t) => t.term.as_str(),
            Self::TermMetaBankEntry(t) => {
                let TermMetaBankEntry::TermPhoneticTranscription(t) = t;
                t.term.as_str()
            }
        }
    }
}

// Simplified version to avoid storing some fields. Those are written later on via serialize.
//
// The skipped fields are (at index): frequency (4), sequence (6), term_tags (7)
//
/// A term information (in the ts model). See [rikaitan-dict-builder] and the [spec].
///
/// [rikaitan-dict-builder]: https://github.com/Ajatt-Tools/rikaitan-dict-builder/blob/fa896204cc81b9e8140ef86a9ce3e3a2dc9b4077/src/types/rikaitan/termbank.ts#L159
/// [spec]: https://github.com/Ajatt-Tools/rikaitan/blob/main/ext/data/schemas/dictionary-term-bank-v3-schema.json
#[derive(Debug, Clone)]
pub struct TermBankEntry {
    pub term: String,
    pub reading: String,
    // While we could store just a String, and let Rikaitan deal with it, it is
    // preferable to keep the full information for other formats based on the
    // Rikaitan model, than can not defer this work.
    pub definition_tags: Vec<TagInfo>,
    pub rules: String, // space-separated rules
    pub definitions: Vec<DetailedDefinition>,
}

impl TermBankEntry {
    pub fn new(
        term: String,
        reading: String,
        definition_tags: Vec<TagInfo>,
        rules: String,
        definitions: Vec<DetailedDefinition>,
    ) -> Self {
        // INVARIANT: rikaitan discards the reading if it's equal to term,
        // but we don't want it to pollute other formats.
        debug_assert_ne!(term, reading);
        Self {
            term,
            reading,
            definition_tags,
            rules,
            definitions,
        }
    }
}

impl Serialize for TermBankEntry {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut tup = serializer.serialize_tuple(8)?;
        tup.serialize_element(&self.term)?;
        tup.serialize_element(&self.reading)?;
        // We only retain the short versions. Rikaitan will resolve them via tag_bank.
        let definition_tags_str = self
            .definition_tags
            .iter()
            .map(|tag_info| tag_info.short_tag.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        tup.serialize_element(&definition_tags_str)?;
        tup.serialize_element(&self.rules)?;
        tup.serialize_element(&0u8)?;
        tup.serialize_element(&self.definitions)?;
        tup.serialize_element(&0u8)?;
        tup.serialize_element(&"")?;
        tup.end()
    }
}

/// A [`TermBankEntry`] with hardcoded definition tags. Used in forms.
#[derive(Debug, Clone)]
pub struct TermBankEntryForm {
    pub term: String,
    pub reading: String,
    pub rules: String, // space-separated rules
    pub definitions: Vec<DetailedDefinition>,
}

impl TermBankEntryForm {
    pub fn new(
        term: String,
        reading: String,
        rules: String,
        definitions: Vec<DetailedDefinition>,
    ) -> Self {
        // INVARIANT: rikaitan discards the reading if it's equal to term,
        // but we don't want it to pollute other formats.
        debug_assert_ne!(term, reading);
        Self {
            term,
            reading,
            rules,
            definitions,
        }
    }
}

impl Serialize for TermBankEntryForm {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut tup = serializer.serialize_tuple(8)?;
        tup.serialize_element(&self.term)?;
        tup.serialize_element(&self.reading)?;
        tup.serialize_element(&"non-lemma")?;
        tup.serialize_element(&self.rules)?;
        tup.serialize_element(&0u8)?;
        tup.serialize_element(&self.definitions)?;
        tup.serialize_element(&0u8)?;
        tup.serialize_element(&"")?;
        tup.end()
    }
}

/// A term meta entry. See [rikaitan-dict-builder].
///
/// Trivial enum. There are other variants that we don't use.
///
/// [rikaitan-dict-builder]: https://github.com/Ajatt-Tools/rikaitan-dict-builder/blob/fa896204cc81b9e8140ef86a9ce3e3a2dc9b4077/src/types/rikaitan/termbankmeta.ts#L49
#[derive(Debug, Serialize, Clone)]
#[serde(untagged)]
pub enum TermMetaBankEntry {
    TermPhoneticTranscription(TermPhoneticTranscription),
}

// https://github.com/Ajatt-Tools/rikaitan/blob/f271fc0da3e55a98fa91c9834d75fccc96deae27/ext/data/schemas/dictionary-term-meta-bank-v3-schema.json
//
// https://github.com/Ajatt-Tools/rikaitan-dict-builder/blob/fa896204cc81b9e8140ef86a9ce3e3a2dc9b4077/src/types/rikaitan/termbankmeta.ts
#[derive(Debug, Clone)]
pub struct TermPhoneticTranscription {
    pub term: String,
    pub transcription: PhoneticTranscription,
}

impl TermPhoneticTranscription {
    pub const fn new(term: String, transcription: PhoneticTranscription) -> Self {
        Self {
            term,
            transcription,
        }
    }
}

impl Serialize for TermPhoneticTranscription {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut tup = serializer.serialize_tuple(3)?;
        tup.serialize_element(&self.term)?;
        tup.serialize_element(&"ipa")?;
        tup.serialize_element(&self.transcription)?;
        tup.end()
    }
}

#[derive(Debug, Serialize, Clone, PartialEq, Eq, Hash, Default)]
pub struct PhoneticTranscription {
    pub reading: String,
    pub transcriptions: Vec<Ipa>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq, Eq, Hash)]
#[serde(default)]
pub struct Ipa {
    pub ipa: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Tag>,
}

/// A structured content node. See [rikaitan-dict-builder].
///
/// [rikaitan-dict-builder]: https://github.com/Ajatt-Tools/rikaitan-dict-builder/blob/fa896204cc81b9e8140ef86a9ce3e3a2dc9b4077/src/types/rikaitan/termbank.ts#L91
#[derive(Debug, Serialize, Clone)]
#[serde(untagged)]
pub enum Node {
    Text(String),              // 32
    Array(Vec<Self>),          // 32
    Generic(Box<GenericNode>), // 16
    Backlink(BacklinkContent), // 32
}

impl Node {
    /// Push a new node into the array variant.
    pub fn push(&mut self, node: Self) {
        match self {
            Self::Array(boxed_vec) => boxed_vec.push(node),
            _ => panic!("Error: called 'push' with a non Node::Array"),
        }
    }

    pub const fn new_array() -> Self {
        Self::Array(vec![])
    }

    #[must_use]
    pub fn into_array_node(self) -> Self {
        Self::Array(vec![self])
    }
}

#[derive(Debug, Serialize, Clone, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum NodeDataKey {
    Content,
    Category,
}

#[derive(Debug, Serialize, Clone)]
pub struct NodeData(pub Map<NodeDataKey, String>);

impl<V> FromIterator<(NodeDataKey, V)> for NodeData
where
    V: Into<String>,
{
    fn from_iter<I: IntoIterator<Item = (NodeDataKey, V)>>(iter: I) -> Self {
        let inner = iter.into_iter().map(|(k, v)| (k, v.into())).collect();
        Self(inner)
    }
}

/// A [`GenericNode`] tag.
#[derive(Debug, Serialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum NTag {
    Span,
    Div,
    Ol,
    Ul,
    Li,
    Details,
    Summary,
}

impl NTag {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Span => "span",
            Self::Div => "div",
            Self::Ol => "ol",
            Self::Ul => "ul",
            Self::Li => "li",
            Self::Details => "details",
            Self::Summary => "summary",
        }
    }
}

/// A `lang` attribute: the script of an example, or a language.
///
/// The rikaitan side of [`ScriptTag`], which is kaikki side: parsed from the tags of an example.
///
/// Written explicitly so the css `:lang` rules match the real language, and also work in formats
/// that cannot rely on Rikaitan adding the `lang` attributes (mdict, html).
#[derive(Debug, Clone, Copy)]
pub enum LangAttr {
    Script(ScriptTag),
    Lang(Lang),
}

impl LangAttr {
    /// Chinese lects get plain `zh`, the one the css selects on.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Script(script) => script.as_lang_attr(),
            Self::Lang(Lang::Cmn | Lang::Yue) => "zh",
            Self::Lang(lang) => lang.iso(),
        }
    }
}

impl From<ScriptTag> for LangAttr {
    fn from(script: ScriptTag) -> Self {
        Self::Script(script)
    }
}

impl From<Lang> for LangAttr {
    fn from(lang: Lang) -> Self {
        Self::Lang(lang)
    }
}

impl Serialize for LangAttr {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// One of the possible values of the [`Node`] enum.
///
/// Note that fields are ordered for visualization and may be different from rikaitan builder order.
#[derive(Debug, Serialize, Clone)]
pub struct GenericNode {
    pub tag: NTag,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<NodeData>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<LangAttr>,

    pub content: Node,
}

impl GenericNode {
    /// A node with a `data-sc-content` attribute, unless `content_ty` is empty.
    pub fn new(tag: NTag, content_ty: &str, content: Node) -> Self {
        Self {
            tag,
            title: None,
            data: match content_ty {
                "" => None,
                _ => Some(NodeData::from_iter([(NodeDataKey::Content, content_ty)])),
            },
            lang: None,
            content,
        }
    }

    #[must_use]
    pub fn with_title(mut self, title: String) -> Self {
        self.title = Some(title);
        self
    }

    /// Adds a `data-sc-category` attribute.
    #[must_use]
    pub fn with_category(mut self, category: &str) -> Self {
        self.data
            .get_or_insert_with(|| NodeData(Map::default()))
            .0
            .insert(NodeDataKey::Category, category.to_string());
        self
    }

    #[must_use]
    pub fn with_lang(mut self, lang: impl Into<LangAttr>) -> Self {
        self.lang = Some(lang.into());
        self
    }

    pub fn into_node(self) -> Node {
        Node::Generic(Box::new(self))
    }
}

pub fn wrap(tag: NTag, content_ty: &str, content: Node) -> Node {
    GenericNode::new(tag, content_ty, content).into_node()
}

// In the general case, this should be a String. We use an enum to shrink the size of Node.
#[derive(Debug, Clone, Serialize)]
pub enum BacklinkContentKind {
    Wiktionary,
    Kaikki,
}

#[derive(Debug, Clone)]
pub struct BacklinkContent {
    pub href: String,
    pub content: BacklinkContentKind,
}

impl BacklinkContent {
    pub const fn new(href: String, content: BacklinkContentKind) -> Self {
        Self { href, content }
    }
}

// Custom Serialize to not have to store the constant 'a' tag
impl Serialize for BacklinkContent {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("BacklinkContent", 3)?;
        state.serialize_field("tag", "a")?;
        state.serialize_field("href", &self.href)?;
        state.serialize_field("content", &self.content)?;
        state.end()
    }
}

// https://github.com/Ajatt-Tools/rikaitan-dict-builder/blob/fa896204cc81b9e8140ef86a9ce3e3a2dc9b4077/src/types/rikaitan/termbank.ts
// @ DetailedDefinition
#[derive(Debug, Serialize, Clone)]
#[serde(untagged)]
pub enum DetailedDefinition {
    Text(String),
    StructuredContent(StructuredContent),
    Inflection((String, Vec<String>)),
}

impl DetailedDefinition {
    pub const fn structured(content: Node) -> Self {
        Self::StructuredContent(StructuredContent { content })
    }
}

#[derive(Debug, Clone)]
pub struct StructuredContent {
    pub content: Node,
}

// Custom Serialize to not have to store the constant 'structured-content' type
impl Serialize for StructuredContent {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("StructuredContent", 2)?;
        state.serialize_field("type", "structured-content")?;
        state.serialize_field("content", &self.content)?;
        state.end()
    }
}

/// A tag. See [rikaitan-dict-builder].
///
/// [rikaitan-dict-builder]: https://github.com/Ajatt-Tools/rikaitan-dict-builder/blob/fa896204cc81b9e8140ef86a9ce3e3a2dc9b4077/src/types/rikaitan/tagbank.ts
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagInfo {
    pub short_tag: String, // tagName
    pub category: String,  // category
    pub sort_order: i32,   // sortingOrder
    pub long_tag: String,  // notes (only this changes)
    pub popularity_score: i32,
}

impl TagInfo {
    pub fn new(entry: &(&str, &str, i32, &[&str], i32)) -> Self {
        // The short tag should not contain a space: rikaitan will split it then.
        debug_assert!(!entry.0.contains(' '));
        Self {
            short_tag: entry.0.into(),
            category: entry.1.into(),
            sort_order: entry.2,
            long_tag: entry.3[0].into(), // normalized
            popularity_score: entry.4,
        }
    }
}

impl Serialize for TagInfo {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut tup = serializer.serialize_tuple(5)?;
        tup.serialize_element(&self.short_tag)?;
        tup.serialize_element(&self.category)?;
        tup.serialize_element(&self.sort_order)?;
        tup.serialize_element(&self.long_tag)?;
        tup.serialize_element(&self.popularity_score)?;
        tup.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lang_attr_values() {
        assert_eq!(LangAttr::from(Lang::Ja).as_str(), "ja");
        assert_eq!(LangAttr::from(Lang::Simple).as_str(), "en");
        assert_eq!(LangAttr::from(Lang::Cmn).as_str(), "zh");
        assert_eq!(LangAttr::from(Lang::Yue).as_str(), "zh");
        assert_eq!(LangAttr::from(ScriptTag::ZhHant).as_str(), "zh-Hant");
    }
}
