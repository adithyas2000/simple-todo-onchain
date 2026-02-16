use crate::state::todo_account::TodoAccount;
use anchor_lang::prelude::*;

pub fn create_todo_account(ctx: Context<CreateTodoAccount>) -> Result<()> {
    let todo_acc = &mut ctx.accounts.todo_account;
    todo_acc.task_count = 0;
    todo_acc.tasks = Vec::new();
    Ok(())
}

#[derive(Accounts)]
pub struct CreateTodoAccount<'info> {
    #[account(init,payer=user,space=9000,seeds=[b"todo",user.key().as_ref()],bump)]
    pub todo_account: Account<'info, TodoAccount>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}
