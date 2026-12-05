use serde::Deserialize;

#[derive(Deserialize)]
pub struct ArticleDTO {
    pub article_name: Option<String>,
    pub article_description: Option<String>,
    pub article_quantity: Option<u32>,
    pub article_unit_price: Option<u64>
}