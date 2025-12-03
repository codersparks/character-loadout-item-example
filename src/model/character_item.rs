use sea_orm::entity::prelude::*;
use sea_orm::DeriveEntityModel;
use crate::model::item_slot::ItemSlot;

#[sea_orm::model]
#[derive(Debug, Clone, PartialEq, DeriveEntityModel)]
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
}

impl ActiveModelBehavior for ActiveModel {}