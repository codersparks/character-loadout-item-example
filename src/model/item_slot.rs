use std::fmt::{Display, Formatter};
use std::str::FromStr;
use sea_orm::{ColumnType, DeriveValueType, FromJsonQueryResult, Iden, IdenStatic, PrimaryKeyTrait, Value};
use sea_orm::sea_query::{ArrayType, ValueType, ValueTypeErr};
use serde::{Deserialize, Serialize};
use serde_json::Error;
use strum::EnumIter;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, FromJsonQueryResult)]
pub enum ItemSlot {
    Melee,
    Armour
}