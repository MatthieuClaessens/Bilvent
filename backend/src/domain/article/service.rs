use sea_orm::{DatabaseConnection, DbErr, Delete, DeleteResult, EntityTrait};
use tokio::task::id;
use crate::domain::article::entity::{Entity as Article, Model as ArticleModel};

pub async fn get_all_articles(db : &DatabaseConnection) -> Result<Vec<ArticleModel>, DbErr> {
    Article::find().all(db).await
}

pub async fn delete_article(db : &DatabaseConnection, id: u64) -> Result<DeleteResult, DbErr> {
    Article::delete_by_id(id).exec(db).await
}