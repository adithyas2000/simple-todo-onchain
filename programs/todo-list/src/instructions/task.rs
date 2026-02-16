use anchor_lang::prelude::*;

use crate::state::{task::Task, todo_account::TodoAccount};

pub fn create_task(ctx: Context<CreateTask>, description: String) -> Result<()> {
    let task = Task {
        description: description,
        done: false,
    };
    ctx.accounts.todo_acc.tasks.push(task);
    ctx.accounts.todo_acc.task_count += 1;
    Ok(())
}

fn change_state_by_index(ctx: Context<ChangeState>, state: bool, index: u8) -> Result<()> {
    ctx.accounts.todo_acc.tasks[index as usize].done = state;
    Ok(())
}

pub fn remove_by_index(ctx: Context<RemoveTask>, index: u8) -> Result<()> {
    ctx.accounts.todo_acc.tasks.remove(index as usize);
    Ok(())
}

pub fn mark_as_done(ctx: Context<ChangeState>, index: u8) -> Result<()> {
    change_state_by_index(ctx, true, index)
}

#[derive(Accounts)]
pub struct CreateTask<'info> {
    #[account(mut)]
    pub todo_acc: Account<'info, TodoAccount>,
}

#[derive(Accounts)]
pub struct ChangeState<'info> {
    #[account(mut)]
    pub todo_acc: Account<'info, TodoAccount>,
}

#[derive(Accounts)]
pub struct RemoveTask<'info> {
    #[account(mut)]
    pub todo_acc: Account<'info, TodoAccount>,
}
