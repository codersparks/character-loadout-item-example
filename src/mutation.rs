use crate::model::character::{Entity as CharacterEntity, Model as CharacterModel, NewCharacter};
use crate::model::character_item::{Entity as CharacterItemEntity, ActiveModel as CharacterItemActiveModel};
use sea_orm::{DatabaseConnection, EntityTrait, IntoActiveModel};
use crate::model::character_item::NewCharacterItem;
use crate::model::item::{Entity as ItemEntity, Model as ItemModel, NewItem};

pub async fn save_character(
    character: NewCharacter,
    db: &DatabaseConnection,
) -> anyhow::Result<CharacterModel> {
    let character_active_model = character.into_active_model();

    let model = CharacterEntity::insert(character_active_model)
        .exec_with_returning(db)
        .await?;

    Ok(model)
}

pub async fn save_item(item: NewItem, db: &DatabaseConnection) -> anyhow::Result<ItemModel> {
    let item_active_model = item.into_active_model();
    let model = ItemEntity::insert(item_active_model).exec_with_returning(db).await?;
    Ok(model)

}

// pub async fn save_character_loadout(loadout: CharacterLoadoutModel, db: &DatabaseConnection) -> anyhow::Result<CharacterLoadoutModel> {
//     let loadout_active_model = loadout.into_active_model();
//     CharacterLoadoutEntity::insert(loadout_active_model).exec_with_returning(db).await.map_err(anyhow::Error::new)
// }

pub async fn save_character_item(character_items: Vec<NewCharacterItem>, db: &DatabaseConnection) -> anyhow::Result<()> {

    let active_models: Vec<CharacterItemActiveModel> = character_items.iter().map(|ci| ci.clone().into_active_model()).collect();

    match CharacterItemEntity::insert_many(active_models).exec(db).await.map_err(anyhow::Error::new) {
        Ok(_) => Ok(()),
        Err(e) => Err(e)
    }


}

// pub async fn save_character_loadout(
//     loadout: ActiveCharacterLoadoutModel,
//     character: &CharacterModel,
//     db: &DatabaseConnection,
// ) -> anyhow::Result<()> {
//     info!("Attempting to save character loadout, starting transaction");
//     let transaction = db.begin().await?;
//
//     let loadout_level = loadout.clone().level.unwrap();
//
//     let loadout_insert_result = match LoadoutEntity::insert(loadout).exec(&transaction).await {
//         Ok(insert_result) => insert_result,
//         Err(e) => return perform_rollback(transaction, e).await,
//     };
//
//     let inserted_loadout_id = loadout_insert_result.last_insert_id;
//     info!("Loadout inserted: id {inserted_loadout_id}, attempting to insert character loadout");
//
//     let character_loadout_active_model = CharacterLoadoutActiveModel {
//         loadout_id: ActiveValue::Set(inserted_loadout_id),
//         character_id: ActiveValue::Set(character.id),
//         level: ActiveValue::Set(loadout_level),
//     };
//
//     let character_loadout_insert_result =
//         match CharacterLoadoutEntity::insert(character_loadout_active_model)
//             .exec(&transaction)
//             .await
//         {
//             Ok(insert_result) => insert_result,
//             Err(e) => return perform_rollback(transaction, e).await,
//         };
//
//     info!(
//         "Character loadout inserted: id {:?}",
//         character_loadout_insert_result.last_insert_id
//     );
//
//     transaction.commit().await?;
//     Ok(())
// }
//
// async fn perform_rollback(
//     transaction: DatabaseTransaction,
//     e: DbErr,
// ) -> anyhow::Result<()> {
//     match transaction.rollback().await {
//         Ok(_) => {
//             info!("Error whilst inserting loadout, rolling back transaction");
//             Err(anyhow::Error::new(e))
//         }
//         Err(_) => {
//             error!("Error whilst rolling back transaction, database could be in unknown state");
//             Err(anyhow::Error::new(e))
//         }
//     }
// }

