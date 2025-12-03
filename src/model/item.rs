use sea_orm::entity::prelude::*;
use sea_orm::{DeriveEntityModel, FromJsonQueryResult};
use serde::{Deserialize, Serialize};
use sea_orm::{ActiveValue, IntoActiveModel};

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq, FromJsonQueryResult)]
pub enum ItemType {
    Armour,
    Melee,
}
#[sea_orm::model]
#[derive(Debug, Clone, Serialize, Deserialize, DeriveEntityModel, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
#[sea_orm(table_name = "items")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: u32,
    pub level: u8,
    pub item_type: ItemType,
    pub description: String,
    pub name: String,
    
    #[sea_orm(has_many)]
    pub character: HasMany<super::character_item::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NewItem {
    pub level: u8,
    pub item_type: ItemType,
    pub description: String,
    pub name: String,
}

impl IntoActiveModel<ActiveModel> for NewItem {
    fn into_active_model(self) -> ActiveModel {
        ActiveModel {
            id: ActiveValue::NotSet,
            level: ActiveValue::Set(self.level),
            item_type: ActiveValue::Set(self.item_type),
            description: ActiveValue::Set(self.description),
            name: ActiveValue::Set(self.name),
            
        }
    }
}
