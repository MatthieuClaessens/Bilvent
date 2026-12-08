use sea_orm::{DbErr, Set};
use crate::domain::useraccount::useraccount_dto::UserAccountDTO;
use crate::domain::useraccount::useraccount_entity::ActiveModel as UserAccountActiveModel;

pub trait UserAccountActiveModelExt {
    fn apply_dto(&mut self, dto:UserAccountDTO) -> Result<(), DbErr>;
}

impl UserAccountActiveModelExt for UserAccountActiveModel {
    fn apply_dto(&mut self, dto: UserAccountDTO) -> Result<(), DbErr> {
        self.useraccount_name = Set(dto.useraccount_name.trim().to_string());
        Ok(())
    }
}