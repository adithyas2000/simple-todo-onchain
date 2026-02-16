use anchor_lang::account;
use anchor_lang::prelude::*;
use crate::state::task::Task;

#[account]
pub struct TodoAccount {
    pub tasks: Vec<Task>,
    pub task_count: u8,
}
