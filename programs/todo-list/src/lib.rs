use anchor_lang::prelude::*;
pub mod instructions;
pub mod state;
pub use instructions::*;
declare_id!("44TeHzr9rkMoNYFNYGUrjkMpm6M7eEZrTHoFa5yyUWrW");

#[program]
pub mod todo_list {

    use super::*;
    pub fn initialize(ctx: Context<CreateTodoAccount>) -> Result<()> {
        create_todo_account(ctx)
    }
    pub fn add_task(ctx: Context<CreateTask>, description: String) -> Result<()> {
        create_task(ctx, description)
    }
    pub fn mark_done(ctx: Context<ChangeState>, index: u8) -> Result<()> {
        instructions::mark_as_done(ctx, index)
    }
    pub fn remove_task(ctx: Context<RemoveTask>, index: u8) -> Result<()> {
        remove_by_index(ctx, index)
    }
}

#[derive(Accounts)]
pub struct Initialize {}
