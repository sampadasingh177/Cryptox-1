# Swap Pool — Stellar Soroban DEX

A decentralized token exchange (AMM) built on Stellar Soroban with a Next.js frontend. This project implements a constant-product swap pool (x * y = k) with 0.3% trading fees, liquidity provision, and LP token tracking.

## Architecture

```
project/
├── contract/                          # Soroban smart contract (Rust)
│   ├── Cargo.toml
│   └── contracts/contract/
│       └── src/
│           ├── lib.rs                  # SwapPool contract implementation
│           └── test.rs                 # Comprehensive test suite
└── client/                            # Next.js frontend (TypeScript)
    ├── src/
    │   ├── app/
    │   │   ├── page.tsx               # Home page
    │   │   ├── layout.tsx             # Root layout
    │   │   └── globals.css            # Tailwind CSS styles
    │   ├── components/
    │   │   └── SwapPool.tsx           # Main DApp UI component
    │   └── hooks/
    │       └── contract.ts            # Contract interaction hooks
    └── packages/
        └── contract/                  # Auto-generated TypeScript bindings
```

## Smart Contract: SwapPool

**Contract Address:** `CBIQYAQZAMDCQKVBVL4OEA7NOHZNROURMZN3FXABAUHG7JGJ2L7FDG2N`  
**Network:** Stellar Testnet

### Methods

| Method | Parameters | Returns | Description |
|--------|-----------|---------|-------------|
| `initialize` | `token_a: Address, token_b: Address` | `void` | Set up pool with two SPL tokens |
| `add_liquidity` | `user: Address, amount_a: i128, amount_b: i128` | `i128` (shares) | Deposit both tokens, receive LP shares |
| `remove_liquidity` | `user: Address, shares: i128` | `(i128, i128)` | Burn LP shares, receive proportional tokens |
| `swap` | `user: Address, token_in: Address, amount_in: i128` | `i128` (amount_out) | Swap one token for another (0.3% fee) |
| `get_reserves` | — | `(i128, i128)` | Get current pool reserves |
| `get_price` | `token_in: Address` | `i128` | Get price (scaled by 1e9) |
| `get_lp_balance` | `user: Address` | `i128` | Get user's LP share balance |

### How It Works

- **Constant Product Formula:** `amount_out = (amount_in * 997 * reserve_out) / (reserve_in * 1000 + amount_in * 997)`
- **LP Shares:** First provider gets `min(amount_a, amount_b)`. Subsequent providers get proportional shares based on their deposit ratio.
- **Fee:** 0.3% on every swap, retained in the pool to reward LPs.

## Frontend DApp

The Next.js frontend provides a full-featured DEX interface:

- **Swap Tab** — Swap between Token A and Token B with reverse direction toggle
- **Liquidity Tab** — Add or remove liquidity from the pool
- **Pool Info Tab** — View current reserves, your LP balance, and refresh data
- **Freighter Wallet** — Connect via Freighter browser extension for transaction signing

### Tech Stack

- **Smart Contract:** Rust + Soroban SDK v25
- **Frontend:** Next.js 16 + React 19 + TypeScript
- **Styling:** Tailwind CSS v4
- **Blockchain SDK:** @stellar/stellar-sdk v16
- **Wallet:** @stellar/freighter-api v6
- **Contract Bindings:** Auto-generated TypeScript types via `stellar contract bindings`

## Getting Started

### Prerequisites

- [Stellar CLI](https://docs.stellar.org/docs/tools/smart-contracts/stellar-cli) (v27+)
- [Bun](https://bun.sh/) or Node.js 18+
- [Freighter](https://www.freighter.app/) browser extension

### Setup

```bash
# Clone and install client dependencies
cd client
bun install

# Run development server
bun run dev

# Build for production
bun run build
```

### Deploying the Contract (Reference)

The contract is already deployed on testnet. To redeploy:

```bash
cd contract

# Build the WASM
stellar contract build

# Generate a testnet key
stellar keys generate dev --network testnet --fund

# Deploy
stellar contract deploy \
  --wasm target/wasm32v1-none/release/contract.wasm \
  --source-account dev --network testnet

# Generate TypeScript bindings
cd ../client
stellar contract bindings typescript \
  --network testnet \
  --contract-id <CONTRACT_ADDRESS> \
  --output-dir packages/contract
```

### Running Tests

```bash
cd contract
cargo test
```

## Usage

1. Install the Freighter browser extension and create/import a Stellar testnet wallet
2. Fund your wallet with testnet XLM from the [Stellar Friendbot](https://friendbot.stellar.org/)
3. Run `bun run dev` in the `client/` directory
4. Open `http://localhost:3000`
5. Click "Connect Freighter Wallet" to connect
6. Use the Swap, Liquidity, and Pool Info tabs to interact with the contract

## License

MIT
