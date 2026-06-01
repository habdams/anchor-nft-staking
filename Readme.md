# Anchor Core Staking

An NFT staking application built with Anchor and Metaplex Core that demonstrates how to create collections, mint assets, stake assets, and unstake assets on Solana.

## Features

- Create Metaplex Core collections
- Mint assets into collections
- Stake Core assets
- Unstake previously staked assets
- Store staking information on-chain
- Built with Anchor framework

## Prerequisites

Before getting started, ensure you have the following installed:

- Rust
- Solana CLI
- Anchor Framework
- Node.js and npm/yarn

Verify your installation:

```bash
solana --version
anchor --version
node --version
rustc --version
```

## Workflow

### Create a Collection

Create a Core collection that can be used to organize assets.

Typical process:

1. Create a collection account.
2. Set the collection authority.
3. Store collection metadata.

### Mint an Asset

Mint a new Core asset.

Typical process:

1. Provide asset metadata.
2. Optionally associate the asset with a collection.
3. Assign ownership to a wallet.

### Stake an Asset

Stake a Core asset into the staking program.

Typical process:

1. Verify ownership of the asset.
2. Transfer asset control to the staking program.
3. Create or update staking records.
4. Record staking information on-chain.

### Unstake an Asset

Remove a previously staked asset.

Typical process:

1. Verify staking ownership.
2. Return control of the asset to the owner.
3. Update staking records.
4. Mark the asset as unstaked.

## Development

Build the program:

```bash
anchor build
```

Run tests:

```bash
anchor test
```

Deploy to the configured cluster:

```bash
anchor deploy
```

Generate the IDL:

```bash
anchor build
```

## Technology Stack

- Solana
- Anchor
- Rust
- Metaplex Core
