use crate::model::item_slot::ItemSlot;
use sea_orm::entity::prelude::*;
use sea_orm::{ActiveValue, DeriveEntityModel, IntoActiveModel};
use serde::{Deserialize, Serialize};

#[sea_orm::model]
#[derive(Debug, Clone, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "character_items")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: u32,
    pub character_id: u32,
    pub item_id: u32,
    #[sea_orm(unique_key = "level_slot")]
    pub slot: ItemSlot,
    #[sea_orm(unique_key = "level_slot")]
    pub level: u8,
    
    #[sea_orm(belongs_to, from ="item_id", to="id")]
    pub item: HasOne<super::item::Entity>,
    
    #[sea_orm(belongs_to, from ="character_id", to="id")]
    pub character: HasOne<super::character::Entity>,
    
    
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub struct NewCharacterItem {
    pub character_id: u32,
    pub item_id: u32,
    pub slot: ItemSlot,
    pub level: u8,
}

impl IntoActiveModel<ActiveModel> for NewCharacterItem {
    fn into_active_model(self) -> ActiveModel {
        ActiveModel {
            id: ActiveValue::NotSet,
            character_id: ActiveValue::Set(self.character_id),
            item_id: ActiveValue::Set(self.item_id),
            slot: ActiveValue::Set(self.slot),
            level: ActiveValue::Set(self.level),
        }
    }
}