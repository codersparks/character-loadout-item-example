use log::info;
use sea_orm::{Database, DatabaseConnection};
use crate::model::character::NewCharacter;
use crate::model::character_loadout::Model as CharacterLoadoutModel;
use crate::model::item::NewItem;
use crate::mutation::save_character_loadout;

mod model;
mod query;
mod mutation;

#[tokio::main]
async fn main() -> anyhow::Result<()> {

    let db_filename = "data.db";
    let db_path = std::path::Path::new(db_filename);

    if db_path.exists() {
        std::fs::remove_file(db_path)?;
    }

    let connection_string = format!("sqlite:{db_filename}?mode=rwc");
    info!("Connecting to database: {connection_string}");

    let db: DatabaseConnection = Database::connect(connection_string).await?;
    info!("Connected to database");
    db.get_schema_registry("character-loadout-item-example::model::*").sync(&db).await?;

    let new_item1 = NewItem {
        level: 1,
        item_type: model::item::ItemType::Armour,
        description: "Item 1 description".to_string(),
        name: "armour_1".to_string(),
    };

    let item1 = mutation::save_item(new_item1, &db).await?;

    let new_item2 = NewItem {
        level: 1,
        item_type: model::item::ItemType::Melee,
        description: "Melee Item 2 description".to_string(),
        name: "melee_1".to_string(),
    };

    let item2 = mutation::save_item(new_item2, &db).await?;

    let new_item3 = NewItem {
        level: 2,
        item_type: model::item::ItemType::Armour,
        description: "Item 3 description".to_string(),
        name: "armour_2".to_string(),
    };

    let item3 = mutation::save_item(new_item3, &db).await?;

    let new_item4 = NewItem {
        level: 2,
        item_type: model::item::ItemType::Melee,
        description: "Melee Item 4 description".to_string(),
        name: "melee_2".to_string(),
    };

    let item4 = mutation::save_item(new_item4, &db).await?;

    let character = NewCharacter {
        name: "Test Character".to_string(),
        notes: Some("This is a test character".to_string()),
    };

    let char = mutation::save_character(character, &db).await?;

    let new_loadout_level_1 = CharacterLoadoutModel {
        character_id: char.id,
        level: 1,
        armour_id: Some(item1.id),
        melee_id: Some(item2.id),
    };

    save_character_loadout(new_loadout_level_1, &db).await?;

    let new_loadout_level_2 = CharacterLoadoutModel {
        character_id: char.id,
        level: 2,
        armour_id: Some(item3.id),
        melee_id: Some(item4.id),
    };

    save_character_loadout(new_loadout_level_2, &db).await?;


    let character_with_loadouts = query::get_character_with_loadouts(1, &db).await?;

    println!("{}", serde_json::to_string_pretty(&character_with_loadouts.unwrap())?);



    Ok(())
}
