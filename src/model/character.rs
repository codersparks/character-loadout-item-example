use sea_orm::entity::prelude::*;
use sea_orm::{ActiveValue, IntoActiveModel};
use serde::{Deserialize, Serialize};

#[sea_orm::model]
#[derive(Debug, Clone, Eq, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "characters")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = true)]
    pub id: u32,
    pub name: String,
    pub notes: Option<String>,

    #[sea_orm(has_many)]
    pub loadouts: HasMany<super::character_loadout::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct NewCharacter {
    pub name: String,
    pub notes: Option<String>,
}

impl IntoActiveModel<ActiveModel> for NewCharacter {
    fn into_active_model(self) -> ActiveModel {
        ActiveModel {
            id: ActiveValue::NotSet,
            name: ActiveValue::Set(self.name),
            notes: ActiveValue::Set(self.notes),
        }
    }
}
