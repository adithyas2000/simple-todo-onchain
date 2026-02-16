use anchor_lang::{AnchorDeserialize, AnchorSerialize};
use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct Task {
    pub description: String,
    pub done: bool,
}
