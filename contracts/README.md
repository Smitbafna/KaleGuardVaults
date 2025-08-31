# Stellar Soroban Contracts

This folder contains Soroban smart contracts that implement the xLP-Farm-Protocol architecture. The protocol consists of several interconnected contracts that work together to provide yield farming, pension reserve, wagering, and lending functionality.

## Contract Architecture

The contracts in this repository implement the following sequence diagram:

```mermaid
sequenceDiagram
    participant Farmer
    participant Vault
    participant Harvester
    participant ReflectorClient
    participant PensionHoard
    participant WagerMarket
    participant LendingPool

    Note over Farmer,Vault: Phase 1 - Deposit
    Farmer->>Vault: deposit(amount)
    Vault->>Farmer: mint_shares()

    Note over Vault,Harvester: Phase 2 - Auto Harvest
    Harvester->>Vault: harvest()
    Vault->>ReflectorClient: get_price(KALE)
    ReflectorClient-->>Vault: return price
    Vault->>Vault: allocate_yield()

    Note over Vault,PensionHoard: Phase 3 - Pension Reserve
    Vault->>ReflectorClient: check_price_spike(KALE)
    ReflectorClient-->>Vault: return TWAP
    Vault->>PensionHoard: route_reserve(% yield)
    PensionHoard->>Farmer: update_pension_balance()

    Note over Farmer,WagerMarket: Phase 4 - Wager
    Farmer->>WagerMarket: place_wager(event, stake)
    WagerMarket->>ReflectorClient: resolve_event()
    ReflectorClient-->>WagerMarket: event_result
    WagerMarket->>Vault: adjust_yield()
    Vault->>Farmer: update_share_balance()

    Note over Vault,LendingPool: Phase 5 - Lending
    Vault->>LendingPool: supply_liquidity(KALE)
    LendingPool-->>Vault: interest()
    Vault->>Farmer: compound_into_value()

    Note over Farmer,Vault: Phase 6 - Withdraw
    Farmer->>Vault: withdraw(shares)
    Vault->>Farmer: return(KALE + yields)
```

## Contracts

### KaleVaultContract

The central contract that manages deposits, shares, yield allocation, and withdrawals.

Key functions:
- `deposit(farmer, amount)` - Accepts deposits and mints shares
- `harvest(harvester)` - Harvests yield and allocates it
- `route_reserve(pension_hoard, yield_amount)` - Routes a portion of yield to pension reserve
- `supply_liquidity(lending_pool, amount)` - Supplies liquidity to lending pool
- `withdraw(farmer, shares)` - Allows farmers to withdraw their assets plus yield

### PensionHoardContract

Manages pension reserves for farmers.

Key functions:
- `route_reserve(from_vault, farmer, amount)` - Accepts reserve funds from the vault
- `update_pension_balance(farmer, amount)` - Updates a farmer's pension balance
- `get_pension_balance(farmer)` - Retrieves a farmer's pension balance

### WagerMarketContract

Provides a platform for farmers to place wagers on events.

Key functions:
- `place_wager(farmer, event_id, stake)` - Places a wager on an event
- `resolve_event(event_id)` - Resolves the outcome of an event
- `adjust_yield(farmer, result, stake)` - Adjusts yield based on wager outcome

### ReflectorClientContract

Acts as an oracle to provide price data and external event outcomes.

Key functions:
- `get_price(token_symbol)` - Retrieves price data for tokens
- `check_price_spike(token_symbol)` - Checks for price spikes using TWAP
- `resolve_event(event_id)` - Resolves external event outcomes

### LendingPoolContract

Provides lending and borrowing functionality for the protocol.

Key functions:
- `supply_liquidity(supplier, amount)` - Accepts liquidity and returns interest
- `calculate_interest(amount)` - Calculates interest on supplied liquidity
- `withdraw_liquidity(supplier, amount)` - Allows withdrawal of supplied liquidity plus interest

## Building and Testing

To build all contracts:

```bash
cargo build --target wasm32-unknown-unknown --release
```

Note that these contracts are currently simplified implementations. In a production environment, they would include additional features like:

1. Proper storage management
2. Cross-contract calls
3. Error handling
4. Input validation
5. Access controls
6. Events emission
