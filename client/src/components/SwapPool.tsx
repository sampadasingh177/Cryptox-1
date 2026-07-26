"use client";

import { useState, useEffect, useCallback } from "react";
import {
  connectWallet,
  getWalletAddress,
  getReserves,
  getLpBalance,
  addLiquidity,
  removeLiquidity,
  swapPool,
} from "@/hooks/contract";
import { networks } from "contract";

const CONTRACT_ADDRESS = networks.testnet.contractId;

type Tab = "swap" | "liquidity" | "info";

const PLACEHOLDER_A = "CCWVJQZ7ZKXH5JY5NMH7X3LH5L6BZQJNQXZV6JY6X6X6X6X6X6";
const PLACEHOLDER_B = "CDK6E5Q3KXHQFH5JY5NMH7X3LH5L6BZQJNQXZV6JY6X6X6X6X6";

export default function SwapPool() {
  const [tab, setTab] = useState<Tab>("swap");
  const [wallet, setWallet] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [message, setMessage] = useState("");

  // Pool state
  const [reserves, setReserves] = useState<[bigint, bigint]>([0n, 0n]);
  const [lpBalance, setLpBalance] = useState<bigint>(0n);

  // Swap form
  const [swapAmountIn, setSwapAmountIn] = useState("");
  const [swapDirection, setSwapDirection] = useState<"a_to_b" | "b_to_a">("a_to_b");

  // Liquidity form
  const [liqAmountA, setLiqAmountA] = useState("");
  const [liqAmountB, setLiqAmountB] = useState("");
  const [removeShares, setRemoveShares] = useState("");

  // Init form
  const [tokenA, setTokenA] = useState("");
  const [tokenB, setTokenB] = useState("");

  const fetchPoolData = useCallback(async () => {
    try {
      const r = await getReserves();
      setReserves(r);
      if (wallet) {
        const lb = await getLpBalance(wallet);
        setLpBalance(lb);
      }
    } catch {
      console.error("Failed to fetch pool data");
    }
  }, [wallet]);

  useEffect(() => {
    getWalletAddress().then((addr) => {
      if (addr) setWallet(addr);
    });
  }, []);

  useEffect(() => {
    fetchPoolData();
  }, [fetchPoolData]);

  const handleConnect = async () => {
    setLoading(true);
    setMessage("Connecting wallet...");
    const addr = await connectWallet();
    if (addr) {
      setWallet(addr);
      setMessage("Wallet connected!");
    } else {
      setMessage("Failed to connect wallet");
    }
    setLoading(false);
    setTimeout(() => setMessage(""), 3000);
  };

  const handleSwap = async () => {
    if (!wallet || !swapAmountIn) return;
    setLoading(true);
    try {
      const tokenIn = swapDirection === "a_to_b" ? PLACEHOLDER_A : PLACEHOLDER_B;
      await swapPool(wallet, tokenIn, BigInt(swapAmountIn));
      setMessage("Swap successful!");
      setSwapAmountIn("");
      await fetchPoolData();
    } catch (e: unknown) {
      setMessage(`Swap failed: ${e instanceof Error ? e.message : "Unknown error"}`);
    }
    setLoading(false);
    setTimeout(() => setMessage(""), 4000);
  };

  const handleAddLiquidity = async () => {
    if (!wallet || !liqAmountA || !liqAmountB) return;
    setLoading(true);
    try {
      await addLiquidity(wallet, BigInt(liqAmountA), BigInt(liqAmountB));
      setMessage("Liquidity added successfully!");
      setLiqAmountA("");
      setLiqAmountB("");
      await fetchPoolData();
    } catch (e: unknown) {
      setMessage(`Failed: ${e instanceof Error ? e.message : "Unknown error"}`);
    }
    setLoading(false);
    setTimeout(() => setMessage(""), 4000);
  };

  const handleRemoveLiquidity = async () => {
    if (!wallet || !removeShares) return;
    setLoading(true);
    try {
      await removeLiquidity(wallet, BigInt(removeShares));
      setMessage("Liquidity removed successfully!");
      setRemoveShares("");
      await fetchPoolData();
    } catch (e: unknown) {
      setMessage(`Failed: ${e instanceof Error ? e.message : "Unknown error"}`);
    }
    setLoading(false);
    setTimeout(() => setMessage(""), 4000);
  };

  const tabs: { key: Tab; label: string }[] = [
    { key: "swap", label: "Swap" },
    { key: "liquidity", label: "Liquidity" },
    { key: "info", label: "Pool Info" },
  ];

  return (
    <div className="w-full max-w-md mx-auto">
      {/* Header */}
      <div className="text-center mb-8">
        <h1 className="text-3xl font-bold text-white mb-2">Swap Pool</h1>
        <p className="text-zinc-400">Decentralized token exchange on Stellar</p>
      </div>

      {/* Wallet */}
      <div className="mb-6">
        {wallet ? (
          <div className="bg-zinc-800/50 border border-zinc-700 rounded-xl p-4">
            <p className="text-xs text-zinc-400 mb-1">Connected Wallet</p>
            <p className="text-sm text-white font-mono break-all">
              {wallet.slice(0, 8)}...{wallet.slice(-6)}
            </p>
          </div>
        ) : (
          <button
            onClick={handleConnect}
            disabled={loading}
            className="w-full bg-gradient-to-r from-blue-600 to-purple-600 hover:from-blue-500 hover:to-purple-500 text-white font-semibold py-3 px-6 rounded-xl transition-all disabled:opacity-50"
          >
            Connect Freighter Wallet
          </button>
        )}
      </div>

      {/* Message */}
      {message && (
        <div className="mb-4 p-3 rounded-lg bg-zinc-800 border border-zinc-700 text-sm text-center text-zinc-200">
          {message}
        </div>
      )}

      {/* Tabs */}
      <div className="flex bg-zinc-800/50 rounded-xl p-1 mb-6">
        {tabs.map((t) => (
          <button
            key={t.key}
            onClick={() => setTab(t.key)}
            className={`flex-1 py-2.5 px-4 rounded-lg text-sm font-medium transition-all ${
              tab === t.key
                ? "bg-zinc-700 text-white shadow"
                : "text-zinc-400 hover:text-zinc-200"
            }`}
          >
            {t.label}
          </button>
        ))}
      </div>

      {/* Swap Tab */}
      {tab === "swap" && (
        <div className="bg-zinc-800/50 border border-zinc-700 rounded-xl p-6 space-y-4">
          <div className="flex items-center justify-between">
            <h2 className="text-lg font-semibold text-white">Swap Tokens</h2>
            <button
              onClick={() =>
                setSwapDirection((d) => (d === "a_to_b" ? "b_to_a" : "a_to_b"))
              }
              className="text-zinc-400 hover:text-white transition-colors text-sm"
            >
              Reverse ↕
            </button>
          </div>

          <div>
            <label className="block text-xs text-zinc-400 mb-1.5">
              {swapDirection === "a_to_b" ? "Token A" : "Token B"} Amount
            </label>
            <input
              type="number"
              value={swapAmountIn}
              onChange={(e) => setSwapAmountIn(e.target.value)}
              placeholder="0"
              className="w-full bg-zinc-900 border border-zinc-700 rounded-lg px-4 py-3 text-white text-lg focus:outline-none focus:border-blue-500 transition-colors"
            />
          </div>

          <div className="text-xs text-zinc-500 text-center">
            {swapDirection === "a_to_b" ? "A → B" : "B → A"} · 0.3% fee
          </div>

          <button
            onClick={handleSwap}
            disabled={!wallet || loading || !swapAmountIn}
            className="w-full bg-gradient-to-r from-green-600 to-emerald-600 hover:from-green-500 hover:to-emerald-500 text-white font-semibold py-3 px-6 rounded-xl transition-all disabled:opacity-50 disabled:cursor-not-allowed"
          >
            {loading ? "Processing..." : "Swap"}
          </button>
        </div>
      )}

      {/* Liquidity Tab */}
      {tab === "liquidity" && (
        <div className="space-y-4">
          {/* Add Liquidity */}
          <div className="bg-zinc-800/50 border border-zinc-700 rounded-xl p-6 space-y-4">
            <h2 className="text-lg font-semibold text-white">Add Liquidity</h2>

            <div>
              <label className="block text-xs text-zinc-400 mb-1.5">Token A Amount</label>
              <input
                type="number"
                value={liqAmountA}
                onChange={(e) => setLiqAmountA(e.target.value)}
                placeholder="0"
                className="w-full bg-zinc-900 border border-zinc-700 rounded-lg px-4 py-3 text-white text-lg focus:outline-none focus:border-blue-500 transition-colors"
              />
            </div>

            <div>
              <label className="block text-xs text-zinc-400 mb-1.5">Token B Amount</label>
              <input
                type="number"
                value={liqAmountB}
                onChange={(e) => setLiqAmountB(e.target.value)}
                placeholder="0"
                className="w-full bg-zinc-900 border border-zinc-700 rounded-lg px-4 py-3 text-white text-lg focus:outline-none focus:border-blue-500 transition-colors"
              />
            </div>

            <button
              onClick={handleAddLiquidity}
              disabled={!wallet || loading || !liqAmountA || !liqAmountB}
              className="w-full bg-gradient-to-r from-blue-600 to-indigo-600 hover:from-blue-500 hover:to-indigo-500 text-white font-semibold py-3 px-6 rounded-xl transition-all disabled:opacity-50 disabled:cursor-not-allowed"
            >
              {loading ? "Processing..." : "Add Liquidity"}
            </button>
          </div>

          {/* Remove Liquidity */}
          <div className="bg-zinc-800/50 border border-zinc-700 rounded-xl p-6 space-y-4">
            <h2 className="text-lg font-semibold text-white">Remove Liquidity</h2>

            <div>
              <label className="block text-xs text-zinc-400 mb-1.5">
                LP Shares to Burn
              </label>
              <input
                type="number"
                value={removeShares}
                onChange={(e) => setRemoveShares(e.target.value)}
                placeholder="0"
                className="w-full bg-zinc-900 border border-zinc-700 rounded-lg px-4 py-3 text-white text-lg focus:outline-none focus:border-blue-500 transition-colors"
              />
              <p className="text-xs text-zinc-500 mt-1">
                Your LP balance: {lpBalance.toString()}
              </p>
            </div>

            <button
              onClick={handleRemoveLiquidity}
              disabled={!wallet || loading || !removeShares}
              className="w-full bg-gradient-to-r from-red-600 to-rose-600 hover:from-red-500 hover:to-rose-500 text-white font-semibold py-3 px-6 rounded-xl transition-all disabled:opacity-50 disabled:cursor-not-allowed"
            >
              {loading ? "Processing..." : "Remove Liquidity"}
            </button>
          </div>
        </div>
      )}

      {/* Info Tab */}
      {tab === "info" && (
        <div className="bg-zinc-800/50 border border-zinc-700 rounded-xl p-6 space-y-4">
          <h2 className="text-lg font-semibold text-white">Pool Reserves</h2>

          <div className="grid grid-cols-2 gap-4">
            <div className="bg-zinc-900 rounded-lg p-4">
              <p className="text-xs text-zinc-400 mb-1">Reserve A</p>
              <p className="text-xl font-bold text-white">
                {reserves[0].toString()}
              </p>
            </div>
            <div className="bg-zinc-900 rounded-lg p-4">
              <p className="text-xs text-zinc-400 mb-1">Reserve B</p>
              <p className="text-xl font-bold text-white">
                {reserves[1].toString()}
              </p>
            </div>
          </div>

          {wallet && (
            <div className="bg-zinc-900 rounded-lg p-4">
              <p className="text-xs text-zinc-400 mb-1">Your LP Balance</p>
              <p className="text-xl font-bold text-white">{lpBalance.toString()}</p>
            </div>
          )}

          <button
            onClick={fetchPoolData}
            className="w-full bg-zinc-700 hover:bg-zinc-600 text-white font-medium py-2.5 px-6 rounded-xl transition-all text-sm"
          >
            Refresh
          </button>
        </div>
      )}

      {/* Footer */}
      <div className="mt-8 text-center">
        <p className="text-xs text-zinc-600">
          Contract: {CONTRACT_ADDRESS.slice(0, 12)}...{CONTRACT_ADDRESS.slice(-6)}
        </p>
      </div>
    </div>
  );
}
