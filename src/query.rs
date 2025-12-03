use sea_orm::{DatabaseConnection, EntityLoaderTrait};
use crate::model::character::{ModelEx as CharacterModelEx, Entity as CharacterEntity};
// use crate::model::character_loadout::Relation::Item;
use crate::model::item::Entity as ItemEntity;
use crate::model::character_item::{ModelEx as CharacterItemModelEx, Entity as CharacterItemEntity};

pub async fn get_all_loadouts(db: &DatabaseConnection) -> anyhow::Result<Vec<CharacterItemModelEx>> {
    
    CharacterItemEntity::load()
        .with(CharacterEntity)
        .with(ItemEntity)
        .all(db)
        .await
    .map_err(anyhow::Error::new)
    
}

// This function works but it only contains the item ids in the loadouts and not the actual items
pub async fn get_character_with_loadouts(id: u32, db: &DatabaseConnection) -> anyhow::Result<Option<CharacterModelEx>> {
    CharacterEntity::load()
        .filter_by_id(id)
        .with((CharacterItemEntity, ItemEntity))
        .one(db)
        .await
        .map_err(anyhow::Error::new)
}

// Looking at the docs, (https://www.sea-ql.org/blog/2025-10-20-sea-orm-2.0/#gist) I thought that this would be the way to do it, but the with is shown as an error
// pub async fn get_character_with_loadouts(id: u32, db: &DatabaseConnection) -> anyhow::Result<Option<CharacterModelEx>> {
//     CharacterEntity::load()
//         .filter_by_id(id)
//         .with((LoadoutEntity, ItemEntity))
//         .one(db)
//         .await
//         .map_err(anyhow::Error::new)
// }