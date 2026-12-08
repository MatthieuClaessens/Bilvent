use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use crate::domain::useraccount::useraccount_role::UserAccountRole;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "useraccount")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub useraccount_id: i64,
    pub useraccount_name: String,
    pub useraccount_email: String,
    pub useraccount_password: String,
    #[sea_orm(default_value = "USER")]
    pub useraccount_role: UserAccountRole
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}