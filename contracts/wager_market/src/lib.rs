#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Address, Map, Symbol, String, contracterror, contracttype};

#[repr(u32)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[contracterror]
pub enum WagerError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    InvalidStake = 4,
    InvalidOutcome = 5,
    InvalidEventId = 6,
    StorageError = 7,
    Overflow = 8,
}

#[contracttype]
pub struct WagerPlacedEvent {
    pub farmer: Address,
    pub event_id: Symbol,
    pub stake: i128,
}

#[contracttype]
pub struct OutcomeSetEvent {
    pub event_id: Symbol,
    pub outcome: i128,
}

#[contracttype]
pub struct YieldAdjustedEvent {
    pub farmer: Address,
    pub adjustment: i128,
}

#[contract]
pub struct WagerMarketContract;

#[contractimpl]
impl WagerMarketContract {
   
    pub fn initialize(env: Env, admin: Address, reflector_client: Address, vault_contract: Address) -> Result<bool, WagerError> {
        let init_key = Symbol::new(&env, "initialized");
        if env.storage().persistent().has(&init_key) {
            return Err(WagerError::AlreadyInitialized);
        }
        env.storage().persistent().set(&Symbol::new(&env, "admin"), &admin);
        env.storage().persistent().set(&Symbol::new(&env, "reflector_client"), &reflector_client);
        env.storage().persistent().set(&Symbol::new(&env, "vault_contract"), &vault_contract);
        env.storage().persistent().set(&init_key, &true);
        Ok(true)
    }

   
    pub fn place_wager(
        env: Env,
        farmer: Address,
        event_id: Symbol,
        stake: i128
    ) -> Result<i128, WagerError> {
        farmer.require_auth();
        if stake <= 0 {
            return Err(WagerError::InvalidStake);
        }
        let wagers_key = Symbol::new(&env, "wagers");
        let mut wagers: Map<Address, Map<Symbol, i128>> = env.storage().persistent().get(&wagers_key).unwrap_or_else(|| Map::new(&env));
        let mut farmer_wagers: Map<Symbol, i128> = wagers.get(farmer.clone()).unwrap_or_else(|| Map::new(&env));
        farmer_wagers.set(event_id.clone(), stake);
        wagers.set(farmer.clone(), farmer_wagers);
        env.storage().persistent().set(&wagers_key, &wagers);
   
        let history_key = Symbol::new(&env, "wager_history");
        let mut history: Map<Symbol, Map<Address, i128>> = env.storage().persistent().get(&history_key).unwrap_or_else(|| Map::new(&env));
        let counter_key = Symbol::new(&env, "transaction_counter");
        let counter: i128 = env.storage().persistent().get(&counter_key).unwrap_or_else(|| 0);
        let new_counter = counter + 1;
        env.storage().persistent().set(&counter_key, &new_counter);
        let time_key = Symbol::new(&env, "tx_id");
        let mut time_entry: Map<Address, i128> = history.get(time_key.clone()).unwrap_or_else(|| Map::new(&env));
        time_entry.set(farmer.clone(), stake);
        history.set(time_key, time_entry);
        env.storage().persistent().set(&history_key, &history);
        
        let result = Self::resolve_event(&env, event_id.clone())?;
     
        let adjustment = Self::adjust_yield(&env, farmer.clone(), result, stake)?;
        Ok(adjustment)
    }

    fn resolve_event(env: &Env, event_id: Symbol) -> Result<i128, WagerError> {
        let events_key = Symbol::new(&env, "event_outcomes");
        let events: Map<Symbol, i128> = env.storage().persistent().get(&events_key).unwrap_or_else(|| Map::new(&env));
        events.get(event_id).ok_or(WagerError::InvalidEventId)
    }

    fn adjust_yield(env: &Env, farmer: Address, result: i128, stake: i128) -> Result<i128, WagerError> {
        if stake <= 0 {
            return Err(WagerError::InvalidStake);
        }
        let adjustment = if result > 0 {
            let bonus = stake.checked_mul(50).ok_or(WagerError::Overflow)?.checked_div(100).ok_or(WagerError::Overflow)?;
            bonus
        } else if result < 0 {
            -stake
        } else {
            0
        };
        let adjustments_key = Symbol::new(&env, "yield_adjustments");
        let mut adjustments: Map<Address, i128> = env.storage().persistent().get(&adjustments_key).unwrap_or_else(|| Map::new(&env));
        let previous_adj = adjustments.get(farmer.clone()).unwrap_or_else(|| 0);
        let new_adj = previous_adj.checked_add(adjustment).ok_or(WagerError::Overflow)?;
        adjustments.set(farmer.clone(), new_adj);
        env.storage().persistent().set(&adjustments_key, &adjustments);
        Ok(adjustment)
    }

   
    pub fn get_farmer_wagers(env: Env, farmer: Address) -> Map<Symbol, i128> {
        let wagers_key = Symbol::new(&env, "wagers");
        let wagers: Map<Address, Map<Symbol, i128>> = env.storage().persistent().get(&wagers_key).unwrap_or_else(|| Map::new(&env));
        wagers.get(farmer).unwrap_or_else(|| Map::new(&env))
    }

    
    pub fn get_yield_adjustments(env: Env, farmer: Address) -> i128 {
        let adjustments_key = Symbol::new(&env, "yield_adjustments");
        let adjustments: Map<Address, i128> = env.storage().persistent().get(&adjustments_key).unwrap_or_else(|| Map::new(&env));
        adjustments.get(farmer).unwrap_or_else(|| 0)
    }

    
    pub fn set_event_outcome(env: Env, admin: Address, event_id: Symbol, outcome: i128) -> Result<bool, WagerError> {
        admin.require_auth();
        let admin_key = Symbol::new(&env, "admin");
        let stored_admin: Address = env.storage().persistent().get(&admin_key).ok_or(WagerError::NotInitialized)?;
        if admin != stored_admin {
            return Err(WagerError::Unauthorized);
        }
        let events_key = Symbol::new(&env, "event_outcomes");
        let mut events: Map<Symbol, i128> = env.storage().persistent().get(&events_key).unwrap_or_else(|| Map::new(&env));
        events.set(event_id.clone(), outcome);
        env.storage().persistent().set(&events_key, &events);
        Ok(true)
    }

   
    pub fn ping(env: Env) -> String {
        String::from_str(&env, "WagerMarket is alive!")
    }
}