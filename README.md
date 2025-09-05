# KaleGuard Vaults

**KaleGuard Vaults** is a composable yield and insurance protocol built on top of **KALE** and **Reflector**. Farmers deposit KALE into the Vault, which auto-harvests mining rewards and allocates them across strategies like **pension reserves, lending pools, and gamified wagers**. Reflector’s trusted price oracles secure the system by guiding rebalancing, validating events, and triggering safety nets. A built-in **rugpull insurance layer** protects farmers during extreme KALE price crashes. The **Pension Hoard** ensures long-term savings by diversifying KALE profits into safer assets at price spikes. Gamified modules like **wager markets** and **weather prediction boosts** increase engagement while compounding yields. Through composability, KaleGuard transforms KALE farming into a **secure, fun, and sustainable DeFi experience** on Stellar.

---
## Contracts Overview

1. **Vault Contract**: `CC5X3B2WGIN7MNPDQVEZPKQZSITM2RO7U4M4Z6LSELXV4AEQTAG2BUBR`
   - [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CC5X3B2WGIN7MNPDQVEZPKQZSITM2RO7U4M4Z6LSELXV4AEQTAG2BUBR)

2. **Pension Hoard Contract**: `CCJ3P2JU4DLNOH5RD2JHAUI74YQOYCVHZTMDXP4ZAUA6SQRJT736QUQ7`
   - [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CCJ3P2JU4DLNOH5RD2JHAUI74YQOYCVHZTMDXP4ZAUA6SQRJT736QUQ7)

3. **Wager Market Contract**: `CBOCGJLXPP3AOARKQ6ODJQUO2VQRUD5LGO7BENAZIAJSJCFCJHCYNDZV`
   - [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CBOCGJLXPP3AOARKQ6ODJQUO2VQRUD5LGO7BENAZIAJSJCFCJHCYNDZV)

4. **Reflector Client Contract**: `CC3E74KR4BY7RGOKTZOQJUMCAI5I3HNK4BZ7VA73EFGHE2DFLAJUVNDE`
   - [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CC3E74KR4BY7RGOKTZOQJUMCAI5I3HNK4BZ7VA73EFGHE2DFLAJUVNDE)

5. **Lending Pool Contract**: `CCVAVSPN5TUSB3UP24SWVGT4X55PUXGA4UDSOJ5OKWYL7X3U7357OS3G`
   - [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CCVAVSPN5TUSB3UP24SWVGT4X55PUXGA4UDSOJ5OKWYL7X3U7357OS3G)

---
## Contract Details

### Vault Contract
- **What it does:**  
  The Vault is the main contract where users deposit tokens to earn yield. It tracks user shares, manages deposits/withdrawals, and distributes yield.
- **Key features:**  
  - Accepts deposits and mints shares for users  
  - Harvests yield and distributes it (including sending a portion to the pension contract)  
  - Integrates with prediction markets and lending pools for extra yield  
  - Handles withdrawals, ensuring users get their share plus earned yield

---

### ReflectorClient Contract
- **What it does:**  
  This contract acts as a bridge to the Reflector Oracle, providing real-time price data to other contracts in your system.
- **Key features:**  
  - Queries the Reflector Oracle for token prices  
  - Detects price spikes by comparing current and historical prices  
  - Resolves price-based events (e.g., “KALE above $0.01?”) for prediction markets  
  - No internal price fallback—always uses external oracle data

---

### WagerMarket Contract
- **What it does:**  
  Enables users to place bets on crypto price events and outcomes, with their yield adjusted based on results.
- **Key features:**  
  - Lets users wager on price movements or other events  
  - Uses ReflectorClient to resolve event outcomes  
  - Winners get yield bonuses, losers get penalties  
  - Tracks wager history and performance

---

### PensionHoard Contract
- **What it does:**  
  Manages long-term savings by collecting a portion of vault yield and distributing it to users as pension reserves.
- **Key features:**  
  - Receives a fixed percentage of vault yield  
  - Tracks pension deposits and history  
  - Allocates pension funds to users, supporting retirement planning  
  - Allows users to withdraw their pension reserves

---

### LendingPool Contract
- **What it does:**  
  Provides a lending and borrowing marketplace for vault liquidity, generating additional yield for users.
- **Key features:**  
  - Accepts liquidity from the vault  
  - Lends out tokens and collects interest  
  - Returns interest to the vault for compounding  
  - Manages lending operations and risk

---

## Entire Flow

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

---






