"use client";

import { Client, networks } from "contract";
import {
  isConnected,
  isAllowed,
  requestAccess,
  getAddress,
  signTransaction,
} from "@stellar/freighter-api";
import {
  Server as RpcServer,
} from "@stellar/stellar-sdk/rpc";
import { TransactionBuilder } from "@stellar/stellar-sdk";

const RPC_URL = "https://soroban-testnet.stellar.org";
const NETWORK_PASSPHRASE = networks.testnet.networkPassphrase;
const CONTRACT_ADDRESS = networks.testnet.contractId;

const server = new RpcServer(RPC_URL, { allowHttp: true });

function getClient() {
  return new Client({
    contractId: CONTRACT_ADDRESS,
    networkPassphrase: NETWORK_PASSPHRASE,
    rpcUrl: RPC_URL,
  });
}

// --- Wallet ---

export async function connectWallet(): Promise<string | null> {
  try {
    const allowed = await isAllowed();
    if (!allowed) {
      await requestAccess();
    }
    const { address } = await getAddress();
    return address;
  } catch {
    console.error("Failed to connect wallet");
    return null;
  }
}

export async function getWalletAddress(): Promise<string | null> {
  try {
    const { address } = await getAddress();
    return address;
  } catch {
    return null;
  }
}

// --- Read-only calls ---

export async function getReserves(): Promise<[bigint, bigint]> {
  const client = getClient();
  const tx = await client.get_reserves();
  const result = await tx.simulate();
  return result.result as [bigint, bigint];
}

export async function getPrice(tokenIn: string): Promise<bigint> {
  const client = getClient();
  const tx = await client.get_price({ token_in: tokenIn });
  const result = await tx.simulate();
  return result.result as bigint;
}

export async function getLpBalance(user: string): Promise<bigint> {
  const client = getClient();
  const tx = await client.get_lp_balance({ user });
  const result = await tx.simulate();
  return result.result as bigint;
}

// --- State-changing calls (require signing) ---

// eslint-disable-next-line @typescript-eslint/no-explicit-any
async function signAndSend(assembledTx: any) {
  const builtTx = (assembledTx as { toXDR: () => string }).toXDR();
  const { signedTxXdr } = await signTransaction(builtTx, {
    networkPassphrase: NETWORK_PASSPHRASE,
  });

  const tx = TransactionBuilder.fromXDR(signedTxXdr, NETWORK_PASSPHRASE);
  const sendResult = await server.sendTransaction(tx);
  return sendResult;
}

export async function initialize(tokenA: string, tokenB: string) {
  const client = getClient();
  const tx = await client.initialize({
    token_a: tokenA,
    token_b: tokenB,
  });
  const assembled = await tx.simulate();
  return signAndSend(assembled);
}

export async function addLiquidity(user: string, amountA: bigint, amountB: bigint) {
  const client = getClient();
  const tx = await client.add_liquidity({
    user,
    amount_a: amountA,
    amount_b: amountB,
  });
  const assembled = await tx.simulate();
  return signAndSend(assembled);
}

export async function removeLiquidity(user: string, shares: bigint) {
  const client = getClient();
  const tx = await client.remove_liquidity({
    user,
    shares,
  });
  const assembled = await tx.simulate();
  return signAndSend(assembled);
}

export async function swapPool(user: string, tokenIn: string, amountIn: bigint) {
  const client = getClient();
  const tx = await client.swap({
    user,
    token_in: tokenIn,
    amount_in: amountIn,
  });
  const assembled = await tx.simulate();
  return signAndSend(assembled);
}
