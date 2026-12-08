//! One move of one line from one state to another, a saved AllowedMove. Created by T-08.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "item_moves")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub item_id: i64,
    pub from_status: String,
    pub to_status: String,
    pub permission: String,
    pub moved_by: i64,
    pub remark: Option<String>,
    pub moved_at_ms: i64,
    pub trace_id: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
