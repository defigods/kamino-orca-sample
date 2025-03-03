import { AnchorProvider } from "@coral-xyz/anchor";
import { DecimalUtil } from "@orca-so/common-sdk";
import {
  buildWhirlpoolClient,
  PDAUtil,
  PriceMath,
  WhirlpoolContext,
} from "@orca-so/whirlpools-sdk";
import {
  createMint,
  getAccount,
  getMint,
  getOrCreateAssociatedTokenAccount,
  Mint,
  mintTo,
} from "@solana/spl-token";
import { PublicKey, Signer } from "@solana/web3.js";

export const createTokenMintAndAccounts = async (
  provider: AnchorProvider,
  payer: Signer
) => {
  let tokenA = await createMint(
    provider.connection,
    payer,
    payer.publicKey,
    null,
    9
  );
  let tokenB = await createMint(
    provider.connection,
    payer,
    payer.publicKey,
    null,
    6
  );

  const tempA =
    tokenA.toBuffer().compare(tokenB.toBuffer()) > 0 ? tokenB : tokenA;
  const tempB =
    tokenA.toBuffer().compare(tokenB.toBuffer()) > 0 ? tokenA : tokenB;

  const tokenMintA = await getMint(provider.connection, tempA);
  const tokenMintB = await getMint(provider.connection, tempB);

  let tokenOwnerA = await getOrCreateAssociatedTokenAccount(
    provider.connection,
    payer,
    tokenMintA.address,
    payer.publicKey
  );
  let tokenOwnerB = await getOrCreateAssociatedTokenAccount(
    provider.connection,
    payer,
    tokenMintB.address,
    payer.publicKey
  );

  await mintTo(
    provider.connection,
    payer,
    tokenMintA.address,
    tokenOwnerA.address,
    payer.publicKey,
    1000e18
  );
  await mintTo(
    provider.connection,
    payer,
    tokenMintB.address,
    tokenOwnerB.address,
    payer.publicKey,
    1000e6
  );

  tokenOwnerA = await getAccount(provider.connection, tokenOwnerA.address);
  tokenOwnerB = await getAccount(provider.connection, tokenOwnerB.address);

  return { tokenMintA, tokenMintB, tokenOwnerA, tokenOwnerB };
};

export const initializeWhirlpool = async (
  provider: AnchorProvider,
  payer: Signer,
  tokenMintA: Mint,
  tokenMintB: Mint
) => {
  const tickSpacing = 8;
  const whirlpoolConfig = new PublicKey(
    "2LecshUwdy9xi7meFgHtFJQNSKk4KdTrcpvaB56dP2NQ"
  );
  const whirlpoolProgramId = new PublicKey(
    "whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc"
  );
  const ctx = WhirlpoolContext.withProvider(provider, whirlpoolProgramId);
  const whirlpoolClient = await buildWhirlpoolClient(ctx);

  const whirlpool = await PDAUtil.getWhirlpool(
    whirlpoolProgramId,
    whirlpoolConfig,
    tokenMintA.address,
    tokenMintB.address,
    tickSpacing
  );

  const initialPrice = 100;
  const initialTick = PriceMath.priceToInitializableTickIndex(
    DecimalUtil.fromNumber(initialPrice),
    tokenMintA.decimals,
    tokenMintB.decimals,
    tickSpacing
  );

  const { tx } = await whirlpoolClient.createPool(
    whirlpoolConfig,
    tokenMintA.address,
    tokenMintB.address,
    tickSpacing,
    initialTick,
    provider.wallet.publicKey
  );
  await tx.buildAndExecute();

  return whirlpool.publicKey;
};

export const consoleTransactionLogs = async (
  provider: AnchorProvider,
  hash: string
) => {
  const transaction = await provider.connection.getTransaction(hash, {
    maxSupportedTransactionVersion: 0,
    commitment: "confirmed",
  });
  console.log(transaction.meta?.logMessages);
};
