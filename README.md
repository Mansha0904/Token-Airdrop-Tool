# Token Airdrop Tool

## Project Title
**Token Airdrop Tool** - Efficient Multi-Recipient Token Distribution System

## Project Description
The Token Airdrop Tool is a Soroban-based smart contract designed to streamline the process of distributing tokens to multiple recipients simultaneously. Built on the Stellar blockchain, this tool enables project administrators to perform mass token distributions in a single, gas-efficient transaction. Whether you're launching a new token, rewarding community members, or distributing governance tokens, this smart contract provides a secure and efficient solution for batch token transfers.

The contract maintains comprehensive records of all airdrop campaigns, including recipient counts, total amounts distributed, and campaign timestamps, providing complete transparency and auditability for all token distribution activities.

## Project Vision
Our vision is to democratize token distribution on the Stellar network by providing an accessible, efficient, and transparent tool for projects of all sizes. We aim to:

- **Simplify Mass Distribution**: Eliminate the complexity and cost of sending individual transactions to hundreds or thousands of recipients
- **Enhance Transparency**: Provide complete visibility into all airdrop campaigns with immutable on-chain records
- **Reduce Costs**: Minimize transaction fees by batching multiple transfers into single operations
- **Promote Adoption**: Enable projects to easily engage with their communities through token distributions
- **Ensure Security**: Implement robust authentication and validation mechanisms to protect against unauthorized distributions

By making token airdrops simple and efficient, we hope to encourage more projects to engage with their communities and accelerate the adoption of blockchain technology.

## Key Features

### 1. **Batch Token Distribution**
   - Distribute tokens to multiple addresses in a single transaction
   - Support for variable amounts per recipient
   - Validates recipient and amount arrays for data integrity
   - Authenticated admin-only execution to prevent unauthorized distributions

### 2. **Campaign Management**
   - Automatic campaign ID generation for each airdrop
   - Stores comprehensive campaign details including admin, token address, and timestamp
   - Records total amount distributed and recipient count per campaign
   - Easy retrieval of historical campaign information

### 3. **Statistical Tracking**
   - Real-time tracking of total airdrops executed
   - Cumulative count of all recipients across campaigns
   - Total amount of tokens distributed across all campaigns
   - Provides valuable insights for project analytics and reporting

### 4. **Data Persistence**
   - Leverages Soroban's storage capabilities for permanent record-keeping
   - Extended TTL (Time To Live) settings ensure long-term data availability
   - Immutable campaign records for audit and compliance purposes

## Future Scope

### Short-term Enhancements
1. **Token Integration**: Direct integration with Stellar Asset Contract (SAC) for actual token transfers
2. **Eligibility Whitelist**: Implement whitelist functionality to restrict airdrops to verified addresses
3. **Time-locked Distributions**: Add vesting schedules for gradual token releases
4. **Claim-based Airdrops**: Allow recipients to claim tokens rather than push distribution

### Medium-term Features
1. **Multi-token Support**: Enable airdrops of multiple token types in a single campaign
2. **Proportional Distribution**: Calculate amounts based on percentages or token holdings
3. **CSV Import**: Support bulk upload of recipient addresses and amounts
4. **Event Emissions**: Implement detailed event logging for off-chain indexing
5. **Admin Roles**: Multi-signature support for enhanced security

### Long-term Vision
1. **Cross-chain Compatibility**: Expand to support airdrops across multiple blockchain networks
2. **Automated Campaigns**: Schedule recurring airdrops based on predefined criteria
3. **Governance Integration**: Connect with DAO systems for community-approved distributions
4. **Analytics Dashboard**: Develop comprehensive UI for campaign management and analytics
5. **Conditional Airdrops**: Smart distribution based on on-chain activity or token holdings
6. **Gas Optimization**: Advanced batching algorithms to minimize transaction costs further

---

## Technical Specifications

**Blockchain**: Stellar (Soroban)  
**Language**: Rust  
**SDK**: Soroban SDK  
**Storage**: Instance storage with extended TTL  

## Getting Started

### Prerequisites
- Rust toolchain
- Soroban CLI
- Stellar account with testnet/mainnet funds

### Installation
```bash
# Clone the repository
git clone <repository-url>

# Build the contract
soroban contract build

# Deploy to testnet
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/token_airdrop.wasm \
  --network testnet
```

### Usage Example
```bash
# Execute an airdrop
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- airdrop_tokens \
  --admin <ADMIN_ADDRESS> \
  --token <TOKEN_ADDRESS> \
  --recipients '[<RECIPIENT_1>, <RECIPIENT_2>]' \
  --amounts '[1000000, 2000000]'
```

## Contributing
We welcome contributions! Please feel free to submit issues, feature requests, or pull requests to help improve the Token Airdrop Tool.

## License
This project is licensed under the MIT License.

---

## Contract Details
