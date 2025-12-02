use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[sea_orm::model]
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, DeriveEntityModel)]
#[sea_orm(table_name = "character_loadouts")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub character_id: u32,
    #[sea_orm(primary_key)]
    pub level: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub armour_id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub melee_id: Option<u32>,
    #[sea_orm(
        belongs_to,
        relation_enum = "Armour",
        from = "character_id",
        to = "id",
        on_update = "Cascade",
        on_delete = "Cascade"
    )]
    pub character: HasOne<super::character::Entity>,

    #[sea_orm(
    belongs_to,
    relation_enum = "Melee",
    from = "armour_id",
    to = "id",
    on_update = "Cascade",
    on_delete = "SetNull"
    )]
    pub armour: Option<super::item::Entity>,

    #[sea_orm(
    belongs_to,
    from = "melee_id",
    to = "id",
    on_update = "Cascade",
    on_delete = "SetNull"
    )]
    pub melee: Option<super::item::Entity>,

}

impl ActiveModelBehavior for ActiveModel {}

