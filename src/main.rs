use crate::model::character::NewCharacter;
use crate::model::character_item::NewCharacterItem;
use crate::model::item::NewItem;
use crate::model::item_slot::ItemSlot;
use crate::mutation::save_character_item;
use log::info;
use sea_orm::{Database, DatabaseConnection};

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

    let character_melee_item_level_1 = NewCharacterItem {
        character_id: char.id,
        item_id: item1.id,
        slot: ItemSlot::Melee,
        level: 1,
    };
    let character_armour_item_level_1 = NewCharacterItem {
        character_id: char.id,
        item_id: item3.id,
        slot: ItemSlot::Armour,
        level: 1,
    };

    let character_melee_item_level_2 = NewCharacterItem {
        character_id: char.id,
        item_id: item2.id,
        slot: ItemSlot::Melee,
        level: 2,
    };

    let character_armour_item_level_2 = NewCharacterItem {
        character_id: char.id,
        item_id: item4.id,
        slot: ItemSlot::Armour,
        level: 2,
    };

    save_character_item(vec![character_melee_item_level_1, character_armour_item_level_1, character_melee_item_level_2, character_armour_item_level_2], &db).await?;

    let character_items = query::get_all_loadouts(&db).await?;

    println!("*********** Character Items **********");
    println!("{}", serde_json::to_string_pretty(&character_items)?);

    println!("*********** Character **********");
    let character = query::get_character_with_loadouts(char.id, &db).await?;
    println!("{}", serde_json::to_string_pretty(&character)?);

    Ok(())
}
