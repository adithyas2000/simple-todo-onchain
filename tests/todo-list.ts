import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { TodoList } from "../target/types/todo_list";
import { PublicKey, SystemProgram } from "@solana/web3.js";

describe("todo-list", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.todoList as Program<TodoList>;

  it("should create a todo account", async () => {
    const tx = await program.methods.initialize().rpc();
    console.log("Your transaction signature", tx);
  });

  const [todoAccountPDA] = PublicKey.findProgramAddressSync(
    [Buffer.from("todo"), anchor.AnchorProvider.env().wallet.publicKey.toBuffer()],
    program.programId
  );

  it("should add a task", async () => {
    const tx = await program.methods.addTask("Test task").accounts({
      todoAcc: todoAccountPDA,
    }).rpc();
    console.log("Your transaction signature", tx);
  });

  it("should mark a task as done", async () => {
    const tx = await program.methods.markDone(0).accounts({
      todoAcc: todoAccountPDA,
    }).rpc();
    console.log("Your transaction signature", tx);
  });

  it("should remove a task", async () => {
    const tx = await program.methods.removeTask(0).accounts({
      todoAcc: todoAccountPDA,
    }).rpc();
    console.log("Your transaction signature", tx);
  });
});
