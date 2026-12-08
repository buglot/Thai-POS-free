//! One line on an order. Created by T-08.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "order_items")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub order_id: i64,
    pub menu_item_id: i64,
    pub name_th: String,
    pub name_en: String,
    pub unit_price_satang: i64,
    pub qty: i32,
    pub note: Option<String>,
    pub status: String,
    pub client_id: String,
    pub added_by: Option<i64>,
    pub added_at_ms: i64,
    pub trace_id: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
