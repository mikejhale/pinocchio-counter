import {
    Connection,
    Keypair,
    PublicKey,
    SystemProgram,
    Transaction,
    TransactionInstruction,
    sendAndConfirmTransaction,
    type AccountInfo,
  } from "@solana/web3.js";
  import * as fs from "fs";
  
  const PROGRAM_ID: PublicKey = new PublicKey(
    "PROGRAM_ID"
  );
  const COUNTER_SEED = "counter";
  const seedBuffer = Buffer.alloc(32);
  seedBuffer.write(COUNTER_SEED, 0, Math.min(COUNTER_SEED.length, 32));
  
  const COUNTER_KEYPAIR = Keypair.fromSeed(seedBuffer);
  
  /** Load a Keypair from a JSON secret-key file written by solana-keygen */
  function loadKeypairFromFile(filepath: string): Keypair {
    const secretKeyJson = fs.readFileSync(filepath, "utf-8");
    const secretKey = Uint8Array.from(JSON.parse(secretKeyJson) as number[]);
    return Keypair.fromSecretKey(secretKey);
  }
  
  /** Create the counter account (8 bytes) owned by PROGRAM_ID */
  async function initCounter(connection: Connection, payer: Keypair) {
    // Check if account already exists
    const existingAccount = await connection.getAccountInfo(COUNTER_KEYPAIR.publicKey);
    if (existingAccount) {
      console.log("Counter account already exists:", COUNTER_KEYPAIR.publicKey.toBase58());
      return;
    }
  
    const lamports = await connection.getMinimumBalanceForRentExemption(8);
    const tx = new Transaction().add(
      SystemProgram.createAccount({
        fromPubkey: payer.publicKey,
        newAccountPubkey: COUNTER_KEYPAIR.publicKey,
        space: 8,
        lamports,
        programId: PROGRAM_ID,
      })
    );
    const signature = await connection.sendTransaction(tx, [payer, COUNTER_KEYPAIR]);
    await connection.confirmTransaction(signature, "confirmed");
    console.log("Counter account created:", COUNTER_KEYPAIR.publicKey.toBase58());
  }
  
  /** Send an Increment instruction (discriminator 0) */
  async function incrementCounter(connection: Connection, payer: Keypair) {
    const ix = new TransactionInstruction({
      keys: [
        { pubkey: COUNTER_KEYPAIR.publicKey, isSigner: false, isWritable: true },
        { pubkey: payer.publicKey, isSigner: true, isWritable: false }
      ],
      programId: PROGRAM_ID,
      data: Buffer.from([0]), // discriminator for Increment
    });

    try {
      const tx = new Transaction().add(ix);
      const signature = await connection.sendTransaction(tx, [payer]);
      await connection.confirmTransaction(signature, 'confirmed');
      console.log("Counter incremented!");
    } catch (error) {
      console.error("Error incrementing counter:", error);
      throw error;
    }
  }
  
  
  /** Read the current u64 count from the counter account */
  async function getCount(connection: Connection) {
    try {
      const account = await connection.getAccountInfo(COUNTER_KEYPAIR.publicKey);
      if (!account) {
        console.log("Counter account not found");
        return;
      }
      const count = account.data.readBigUInt64LE(0);
      console.log("Current count:", count.toString());
    } catch (error) {
      console.error("Error reading counter:", error);
    }
  }
  
  
  // Example usage
  (async () => {
    try {
      const connection = new Connection("http://localhost:8899", "confirmed");
  
      const payer = loadKeypairFromFile(
        "/home/USERNAME/.config/solana/id.json"
      );
  
      await initCounter(connection, payer);
      
      try {
        await incrementCounter(connection, payer);
      } catch (error) {
        console.log("Increment failed, but continuing to get count...");
      }
      
      await getCount(connection);
    } catch (err) {
      console.error(err);
      process.exit(1);
    }
  })().catch((err) => {
    console.error(err);
    process.exit(1);
  });
  