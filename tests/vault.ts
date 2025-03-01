import * as anchor from "@coral-xyz/anchor";
import { BN, Program } from "@coral-xyz/anchor";
import {
  Account,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  getAccount,
  getAssociatedTokenAddress,
  Mint,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import {
  Keypair,
  PublicKey,
  SystemProgram,
  SYSVAR_RENT_PUBKEY,
} from "@solana/web3.js";
import fs from "fs";
import assert from "assert";
import type { Vault } from "../target/types/vault";
import { createTokenMintAndAccounts, initializeWhirlpool } from "./utils";

describe("Vault", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const wallet = provider.wallet;
  const secretKey = JSON.parse(
    `${fs.readFileSync(require("os").homedir() + "/.config/solana/id.json")}`
  );
  const payer = Keypair.fromSecretKey(new Uint8Array(secretKey));

  const program = anchor.workspace.Vault as Program<Vault>;

  let vault: PublicKey;
  let vaultBump: number;
  let whirlpool: PublicKey;
  let tokenMintA: Mint;
  let tokenMintB: Mint;
  let tokenOwnerA: Account;
  let tokenOwnerB: Account;
  let shareMint: PublicKey;
  let tokenOwnerShare: PublicKey;

  const tokenVaultA = Keypair.generate();
  const tokenVaultB = Keypair.generate();

  before(async () => {
    ({ tokenMintA, tokenMintB, tokenOwnerA, tokenOwnerB } =
      await createTokenMintAndAccounts(provider, payer));

    [shareMint] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("share_mint"),
        tokenMintA.address.toBuffer(),
        tokenMintB.address.toBuffer(),
      ],
      program.programId
    );

    tokenOwnerShare = await getAssociatedTokenAddress(
      shareMint,
      wallet.publicKey
    );

    whirlpool = await initializeWhirlpool(
      provider,
      payer,
      tokenMintA,
      tokenMintB
    );

    [vault, vaultBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), whirlpool.toBuffer()],
      program.programId
    );
  });

  it("Create Vault", async () => {
    await program.methods
      .createVault({ vaultBump }, 10, 20, new BN(100), new BN(1))
      .accounts({
        payer: wallet.publicKey,
        vault: vault,
        whirlpool: whirlpool,
        tokenMintA: tokenMintA.address,
        tokenMintB: tokenMintB.address,
        tokenVaultA: tokenVaultA.publicKey,
        tokenVaultB: tokenVaultB.publicKey,
        shareMint: shareMint,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        rent: SYSVAR_RENT_PUBKEY,
      })
      .signers([tokenVaultA, tokenVaultB])
      .rpc()
      .catch((err) => {
        console.log("Vault Create Err >>>", err);
      });

    const vaultInfo = await program.account.vault.fetch(vault);
    assert(vaultInfo.lowerTick === 10);
    assert(vaultInfo.upperTick === 20);
    assert(vaultInfo.priceA.toString() === "100");
    assert(vaultInfo.priceB.toString() === "1");
  });

  it("Deposit", async () => {
    await program.methods
      .deposit(new BN(1e9), new BN(100e6))
      .accounts({
        payer: wallet.publicKey,
        vault: vault,
        whirlpool: whirlpool,
        tokenMintA: tokenMintA.address,
        tokenMintB: tokenMintB.address,
        tokenOwnerA: tokenOwnerA.address,
        tokenOwnerB: tokenOwnerB.address,
        tokenVaultA: tokenVaultA.publicKey,
        tokenVaultB: tokenVaultB.publicKey,
        shareMint: shareMint,
        tokenOwnerShare: tokenOwnerShare,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
      })
      .rpc()
      .catch((err) => {
        console.log("Deposit Err >>>", err);
      });

    const tokenOwnerShareInfo = await getAccount(
      provider.connection,
      tokenOwnerShare
    );
    const tokenVaultAInfo = await getAccount(
      provider.connection,
      tokenVaultA.publicKey
    );
    const tokenVaultBInfo = await getAccount(
      provider.connection,
      tokenVaultB.publicKey
    );
    assert(Number(tokenOwnerShareInfo.amount) === 1 * 100 * 1000 + 100 * 1);
    assert(Number(tokenVaultAInfo.amount) === 1e9);
    assert(Number(tokenVaultBInfo.amount) === 100e6);
  });

  it("Withdraw", async () => {
    // current share amount = 100100
    let tokenOwnerShareInfo = await getAccount(
      provider.connection,
      tokenOwnerShare
    );

    await program.methods
      .withdraw(new BN(tokenOwnerShareInfo.amount.toString()).div(new BN(4)))
      .accounts({
        payer: wallet.publicKey,
        vault: vault,
        whirlpool: whirlpool,
        tokenMintA: tokenMintA.address,
        tokenMintB: tokenMintB.address,
        tokenOwnerA: tokenOwnerA.address,
        tokenOwnerB: tokenOwnerB.address,
        tokenVaultA: tokenVaultA.publicKey,
        tokenVaultB: tokenVaultB.publicKey,
        shareMint: shareMint,
        tokenOwnerShare: tokenOwnerShare,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
      })
      .rpc()
      .catch((err) => {
        console.log("Withdraw Err >>>", err);
      });

    tokenOwnerShareInfo = await getAccount(
      provider.connection,
      tokenOwnerShare
    );
    const tokenVaultAInfo = await getAccount(
      provider.connection,
      tokenVaultA.publicKey
    );
    const tokenVaultBInfo = await getAccount(
      provider.connection,
      tokenVaultB.publicKey
    );
    assert(Number(tokenOwnerShareInfo.amount) === 100100 - 25025);
    assert(Number(tokenVaultAInfo.amount) === (1e9 * 3) / 4);
    assert(Number(tokenVaultBInfo.amount) === (100e6 * 3) / 4);
  });
});
