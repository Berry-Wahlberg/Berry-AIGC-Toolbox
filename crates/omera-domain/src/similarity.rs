use serde::{Deserialize, Serialize};

/// A similarity search match result associating an image file ID with its similarity score.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimilarityMatch {
    /// Database row ID of the matched image file.
    pub file_id: i64,
    /// Cosine similarity score.
    pub score: f32,
}

/// One bounded page of semantic matches plus the size of the ranked result set.
///
/// `total` counts candidates inside the active scope that have an embedding for
/// the model, not the size of the whole library. `offset` echoes the requested
/// start, and `has_more` reports whether another page exists.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimilarFilePage<T> {
    pub items: Vec<T>,
    pub total: usize,
    pub offset: usize,
    pub has_more: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn similarity_match_serde_roundtrip() {
        let original = SimilarityMatch {
            file_id: 42,
            score: 0.85,
        };
        let serialized = serde_json::to_string(&original).unwrap();
        let deserialized: SimilarityMatch = serde_json::from_str(&serialized).unwrap();
        assert_eq!(original, deserialized);
    }

    #[test]
    fn similar_file_page_serde_roundtrip() {
        let page = SimilarFilePage {
            items: vec![SimilarityMatch {
                file_id: 7,
                score: 0.5,
            }],
            total: 12,
            offset: 4,
            has_more: true,
        };
        let serialized = serde_json::to_string(&page).unwrap();
        let deserialized: SimilarFilePage<SimilarityMatch> =
            serde_json::from_str(&serialized).unwrap();
        assert_eq!(page, deserialized);
    }
}
