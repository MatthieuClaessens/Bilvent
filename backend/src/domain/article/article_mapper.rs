use sea_orm::{DbErr, Set};

use crate::domain::article::article_dto::ArticleDTO;
use crate::domain::article::article_entity::ActiveModel as ArticleActiveModel;

pub trait ArticleActiveModelExt {
    fn apply_dto(&mut self, dto:ArticleDTO) -> Result<(), DbErr>;
}

impl ArticleActiveModelExt for ArticleActiveModel {
    fn apply_dto(&mut self, dto: ArticleDTO) -> Result<(), DbErr> {
        if let Some(article_name) = dto.article_name {
            self.article_name = Set(article_name);
        }
        if let Some(article_description) = dto.article_description {
            self.article_description = Set(Some(article_description));
        }
        if let Some(article_quantity) = dto.article_quantity {
            self.article_quantity = Set(article_quantity);
        }
        if let Some(article_unit_price) = dto.article_unit_price {
            self.article_unit_price = Set(Some(article_unit_price));
        }
        Ok(())
    }
}