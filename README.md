# Pinocchio Counter

A simple Solana program built with the Pinocchio framework that implements a basic counter with increment and read functionality.

## Overview

This project demonstrates how to build a Solana program using the Pinocchio framework. The program implements a simple counter that can be incremented by authorized users and read by anyone.

## Features

- **Increment Counter**: Increment the counter value (requires signature)
- **Get Count**: Read the current counter value (public)
- **Account Validation**: Proper ownership and permission checks
- **TypeScript Client**: Example client implementation using `@solana/web3.js`

## Prerequisites

- [Rust](https://rustup.rs/) (latest stable version)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools)
- [Node.js](https://nodejs.org/) (v16 or later)
- [Yarn](https://yarnpkg.com/) or npm

## Installation

### 1. Clone the repository

```bash
git clone https://github.com/mikejhale/pinocchio-counter.git
cd pinocchio-counter
```

### 2. Build the Solana program

```bash
cargo build-bpf
```

### 3. Install client dependencies

```bash
cd client
yarn install
```

## Usage

### Deploy the Program

1. Start a local Solana validator:
```bash
solana-test-validator
```

2. Deploy the program:
```bash
solana program deploy target/deploy/pinocchio_counter.so
```

3. Update the Program ID in `client/client.ts` with your deployed program ID.

### Run the Client

1. Ensure you have a Solana keypair file (default: `~/.config/solana/id.json`)
2. Run the client:
```bash
cd client
ts-node client.ts
```

## How It Works

### Program Instructions

The program supports two main instructions:

1. **Increment** (Discriminator: 0)
   - Increments the counter by 1
   - Requires a signed transaction from an authority
   - Updates the counter account data

2. **Get Count** (Discriminator: 1)
   - Reads the current counter value
   - No signature required
   - Logs the count to the program log

### Account Structure

- **Counter Account**: 8-byte account owned by the program storing the u64 counter value
- **Authority Account**: Signer account that can increment the counter


## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

