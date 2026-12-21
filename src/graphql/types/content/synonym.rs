use async_graphql::SimpleObject;

use crate::models::content::{DraftSynonym as DraftSynonymModel, Synonym as SynonymModel};

/// Represents an alternate title or common abbreviation for an entity.
///
/// For example, the anime Bakemonogatari has the synonym "Monstory".
#[derive(SimpleObject)]
pub struct Synonym {
    /// The primary key of the resource
    pub id: u64,
    /// The language of the synonym. It may be used for short synonyms
    pub language: Option<String>,
    /// The alternate title or common abbreviations
    pub text: String,
}

impl From<SynonymModel> for Synonym {
    fn from(model: SynonymModel) -> Self {
        Self {
            id: model.id,
            language: model.language,
            text: model.text,
        }
    }
}

#[derive(SimpleObject)]
pub struct DraftSynonym {
    pub id: u64,
    pub language: Option<String>,
    pub text: Option<String>,
}

impl From<DraftSynonymModel> for DraftSynonym {
    fn from(model: DraftSynonymModel) -> Self {
        Self {
            id: model.id,
            language: model.language,
            text: model.text,
        }
    }
}
