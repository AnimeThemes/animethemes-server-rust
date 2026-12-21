use laravel::search::Searchable;

use crate::models::content::Artist;

#[derive(Debug, Clone, laravel::search::Document)]
pub struct ArtistDocument {
    #[search(text, filterable, sortable, weight = 10)]
    pub name: String,

    #[search(text, weight = 8)]
    pub name_native: Option<String>,

    #[search(sortable)]
    pub created_at: i64,

    #[search(text, weight = 3)]
    pub r#as: String,

    #[search(text, weight = 6)]
    pub synonyms: String,

    #[search(text, weight = 1)]
    pub search_text: String,
}

impl From<&Artist> for ArtistDocument {
    fn from(model: &Artist) -> Self {
        let r#as = model
            .song_staff
            .iter()
            .filter_map(|p| p.r#as.clone())
            .chain(model.member_song_staff.iter().filter_map(|p| p.member_as.clone()))
            .collect::<Vec<String>>()
            .join("\n");

        let name_native = if model.name_native.as_ref() == Some(&model.name) {
            None
        } else {
            model.name_native.clone()
        };

        let mut search_text = vec![
            model.name.clone(),
            model.synonyms.iter().map(|s| s.text.clone()).collect(),
        ];

        if let Some(name_native) = name_native.clone() {
            search_text.push(name_native);
        }

        Self {
            name: model.name.clone(),
            name_native: name_native,
            created_at: model.created_at.as_second(),
            r#as: r#as,
            synonyms: model
                .synonyms
                .iter()
                .map(|s| s.text.clone())
                .collect::<Vec<_>>()
                .join("\n"),
            search_text: search_text.join(" "),
        }
    }
}

impl Searchable for Artist {
    fn indexed(query: laravel::db::Builder<Self>) -> laravel::db::Builder<Self> {
        query.with((Artist::synonyms, Artist::song_staff, Artist::member_song_staff))
    }
}
