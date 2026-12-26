use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Item {
    /// Whether the tag has synonyms or not.
    #[expect(dead_code)]
    pub has_synonyms: bool,
    // pub is_moderator_only: bool, // TODO // Delete this if irrelevant
    // pub is_required: bool, // TODO // Delete this if irrelevant
    /// Amount of questions for this tag. AKA popularity.
    pub count: usize,
    /// The name of the tag.
    #[expect(dead_code)]
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct ItemSynonym {
    // pub creation_date: i64, // TODO // Delete this if irrelevant
    // pub last_applied_date: Option<i64>, // TODO // Delete this if irrelevant
    /// Amount of times the synonym was applied.
    #[expect(dead_code)]
    pub applied_count: usize,
    /// Original tag name.
    #[expect(dead_code)]
    pub to_tag: String,
    /// Synonym of `to_tag` field.
    pub from_tag: String,
}

#[derive(Debug, Deserialize)]
pub struct StackExchangeResponse<I> {
    pub items: Vec<I>,
    pub has_more: bool,
    pub backoff: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct StackExchangeError {
    pub error_id: usize,
    pub error_name: String,
    pub error_message: String,
}
