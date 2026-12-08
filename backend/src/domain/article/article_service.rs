use sea_orm::{ActiveModelTrait, DbErr, DeleteResult, EntityTrait, ConnectionTrait, IntoActiveModel};

use crate::domain::article::article_entity::{ActiveModel as ArticleActiveModel, Entity as Article, Model as ArticleModel};
use crate::domain::article::article_mapper::ArticleActiveModelExt;
use crate::domain::article::article_dto::ArticleDTO;



pub async fn ensure_article_exists<C: ConnectionTrait>(db: &C, article_id: i64) -> Result<ArticleModel, DbErr> {
    Article::find_by_id(article_id).one(db).await?.ok_or_else(|| DbErr::RecordNotFound("Article not found.".to_string()))
}

pub async fn create_article<C: ConnectionTrait>(db: &C, article_dto: ArticleDTO) -> Result<ArticleModel, DbErr> {
    let mut active = <ArticleActiveModel as Default>::default();
    let is_invalid = article_dto
        .article_name
        .as_deref()
        .map(|name| name.trim().is_empty())
        .unwrap_or(true);

    if is_invalid {
        return Err(DbErr::Custom("Article name cannot be empty".to_string()));
    }
    active.apply_dto(article_dto)?;
    active.insert(db).await
}

pub async fn get_all_articles<C: ConnectionTrait>(db: &C) -> Result<Vec<ArticleModel>, DbErr> {
    Article::find().all(db).await
}

pub async fn delete_article<C: ConnectionTrait>(db: &C, id: i64) -> Result<DeleteResult, DbErr> {
    Article::delete_by_id(id).exec(db).await
}

pub async fn edit_article<C: ConnectionTrait>(
    db: &C,
    id: i64,
    article_dto: ArticleDTO,
) -> Result<ArticleModel, DbErr> {
    let model = ensure_article_exists(db, id).await?;
    let mut active: ArticleActiveModel = model.into_active_model();

    active.apply_dto(article_dto)?;


    active.update(db).await
}