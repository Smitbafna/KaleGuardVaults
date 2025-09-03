#![no_std]
use soroban_sdk::{
    contract,
    contractimpl, 
    Env, 
    Address, 
    Map,
    Symbol,
    Vec,
    String,
    token::TokenClient,
    IntoVal,
};



#[contract]
pub struct KaleVaultContract;

#[contractimpl]
impl KaleVaultContract {
    

    pub fn initialize(
        env: Env,
        admin: Address,
        token_address: Address,
        reflector_client: Address,
    ) -> bool {
        let init_key = Symbol::new(&env, "initialized");
        if env.storage().persistent().has(&init_key) {
            panic!("Contract already initialized");
        }
        env.storage().persistent().set(&Symbol::new(&env, "admin"), &admin);
        env.storage().persistent().set(&Symbol::new(&env, "token_address"), &token_address);
        env.storage().persistent().set(&Symbol::new(&env, "reflector_client"), &reflector_client);
        env.storage().persistent().set(&Symbol::new(&env, "token"), &token_address);
        env.storage().persistent().set(&Symbol::new(&env, "reflector_client"), &reflector_client);
        let wagers_key = Symbol::new(&env, "authorized_wagers");
        let wagers = Vec::<Address>::new(&env);
        env.storage().persistent().set(&wagers_key, &wagers);
        env.storage().persistent().set(&init_key, &true);
        true
    }
   

  pub fn timestamp_to_symbol(env: &Env, timestamp: u64) -> Symbol {
 
    if timestamp < 1000000000 {
        Symbol::new(env, "early_timestamp")
    } else if timestamp < 2000000000 {
        Symbol::new(env, "mid_timestamp")
    } else {
        Symbol::new(env, "recent_timestamp")
    }
  }

    
    
    pub fn add_authorized_wager(env: Env, admin: Address, wager_market: Address) -> bool {

        admin.require_auth();
        
        let admin_key = Symbol::new(&env, "admin");
        let authorized_admin = env
            .storage()
            .persistent()
            .get(&admin_key)
            .unwrap_or_else(|| 
                panic!("Admin not configured")
            );
            
        if admin != authorized_admin {
            panic!("Not authorized");
        }
        
       
        let wagers_key = Symbol::new(&env, "authorized_wagers");
        let mut wagers: Vec<Address> = env
            .storage()
            .persistent()
            .get(&wagers_key)
            .unwrap_or_else(|| Vec::new(&env));
            
     
        for i in 0..wagers.len() {
            if wagers.get(i).unwrap() == wager_market {
                return false;  
            }
        }
        
        
        wagers.push_back(wager_market);
        env.storage().persistent().set(&wagers_key, &wagers);
        
        true
    }
   
    pub fn deposit(env: Env, farmer: Address, amount: i128) -> i128 {
        farmer.require_auth();
        
        
        let token_key = Symbol::new(&env, "token");
        let token_address: Address = env
            .storage()
            .persistent()
            .get(&token_key)
            .unwrap_or_else(|| 
                
                panic!("Token address not configured")
            );
        
  
        let token_client = TokenClient::new(&env, &token_address);
        
 
        token_client.transfer(
            &farmer, 
            &env.current_contract_address(), 
            &amount
        );
        
    
        let shares = Self::mint_shares(&env, farmer.clone(), amount.clone());
        
        shares
    }
    
  
    fn mint_shares(env: &Env, farmer: Address, amount: i128) -> i128 {
        let total_supply_key = Symbol::new(env, "total_supply");
        let total_supply = env
            .storage()
            .persistent()
            .get(&total_supply_key)
            .unwrap_or_else(|| 0i128);

        let shares = if total_supply > 0i128 {
            let vault_value_key = Symbol::new(env, "vault_value");
            let vault_value = env
                .storage()
                .persistent()
                .get(&vault_value_key)
                .unwrap_or_else(|| 0i128);
           
            amount * total_supply / vault_value
        } else {
            amount
        };

        let new_supply = total_supply + shares;
        env.storage().persistent().set(&total_supply_key, &new_supply);

        let shares_key = Symbol::new(env, "shares");
        let mut balances: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&shares_key)
            .unwrap_or_else(|| Map::new(env));

        let farmer_shares = balances
            .get(farmer.clone())
            .unwrap_or_else(|| 0i128);

        balances.set(farmer, farmer_shares + shares);
        env.storage().persistent().set(&shares_key, &balances);

        let vault_value_key = Symbol::new(env, "vault_value");
        let vault_value = env
            .storage()
            .persistent()
            .get(&vault_value_key)
            .unwrap_or_else(|| 0i128);

        env.storage().persistent().set(&vault_value_key, &(vault_value + amount));

        shares
    }
    
     
    pub fn harvest(env: Env, harvester: Address) -> i128 {
        harvester.require_auth();

        let vault_value_key = Symbol::new(&env, "vault_value");
        let vault_value = env
            .storage()
            .persistent()
            .get(&vault_value_key)
            .unwrap_or_else(|| 0i128);
            
        let yield_amount = vault_value * 5i128 / 100i128;

        let reflector_client_id: Address = env
            .storage()
            .persistent()
            .get(&Symbol::new(&env, "reflector_client"))
            .unwrap_or_else(|| 
        
                panic!("ReflectorClient address not configured")
            );
            
   
        let price: Option<i128> = env.invoke_contract(
            &reflector_client_id,
            &Symbol::new(&env, "get_price"),
            Vec::from_array(&env, [Symbol::new(&env, "KALE").into_val(&env)])
        );
        
        
        Self::allocate_yield(&env, yield_amount, price.expect("No price found"))
    }
    
   
    fn allocate_yield(env: &Env, yield_amount: i128, _price: i128) -> i128 {
    
        let vault_value_key = Symbol::new(env, "vault_value");
        let vault_value = env
            .storage()
            .persistent()
            .get(&vault_value_key)
            .unwrap_or_else(|| 0i128);
            
        let new_value = vault_value + yield_amount.clone();
        env.storage().persistent().set(&vault_value_key, &new_value);
        

        let yield_stats_key = Symbol::new(env, "yield_stats");
        let mut yield_stats: Map<Symbol, i128> = env
            .storage()
            .persistent()
            .get(&yield_stats_key)
            .unwrap_or_else(|| Map::new(env));
            
      
        let timestamp = env.ledger().timestamp();
        let ts_key = Self::timestamp_to_symbol(env, timestamp);
        yield_stats.set(ts_key, yield_amount.clone());
        env.storage().persistent().set(&yield_stats_key, &yield_stats);
        
        yield_amount
    }
    
  
    pub fn check_price_spike(env: Env, token_symbol: Symbol) -> i128 {
        let reflector_client_id: Address = env
            .storage()
            .persistent()
            .get(&Symbol::new(&env, "reflector_client"))
            .unwrap_or_else(|| 
                panic!("ReflectorClient address not configured")
            );
            
     
        let result: i128 = env.invoke_contract(
            &reflector_client_id,
            &Symbol::new(&env, "check_price_spike"),
            Vec::from_array(&env, [token_symbol.into_val(&env)])
        );
        
        result
    }
    
    pub fn route_reserve(env: Env, pension_hoard: Address, yield_amount: i128) -> i128 {
    
        let reserve_amount = yield_amount * 10i128/ 100i128;
        
       
        let pension_history_key = Symbol::new(&env, "pension_history");
        let mut pension_history: Map<Symbol, i128> = env
            .storage()
            .persistent()
            .get(&pension_history_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let timestamp = env.ledger().timestamp();
        let ts_key = Self::timestamp_to_symbol(&env, timestamp);
        pension_history.set(ts_key, reserve_amount.clone());
        env.storage().persistent().set(&pension_history_key, &pension_history);
        
      
        let _result: i128 = env.invoke_contract(
            &pension_hoard,
            &Symbol::new(&env, "receive_deposit"),
            Vec::from_array(&env, [reserve_amount.into_val(&env)])
        );
        
    
        let shares_key = Symbol::new(&env, "shares");
        let balances: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&shares_key)
            .unwrap_or_else(|| Map::new(&env));

        let mut max_farmer: Option<Address> = None;
        let mut max_shares = 0i128;
        
        for (farmer, shares) in balances.iter() {
            if shares > max_shares {
                max_shares = shares;
                max_farmer = Some(farmer);
            }
        }
        
        let farmer = max_farmer.unwrap_or_else(|| env.current_contract_address());
            
        let result: i128 = env.invoke_contract(
            &pension_hoard,
            &Symbol::new(&env, "route_reserve"),
            Vec::from_array(&env, [
                env.current_contract_address().into_val(&env),
                farmer.into_val(&env),
                reserve_amount.into_val(&env)
            ])
        );
        
        result
    }

    pub fn adjust_yield(env: Env, farmer: Address, adjustment: i128) -> i128 {
  
        let caller = env.current_contract_address();
        let authorized_wagers_key = Symbol::new(&env, "authorized_wagers");
        let authorized_wagers: Vec<Address> = env
            .storage()
            .persistent()
            .get(&authorized_wagers_key)
            .unwrap_or_else(|| Vec::new(&env));
            
        let mut is_authorized = false;
        for i in 0..authorized_wagers.len() {
            if authorized_wagers.get(i).unwrap() == caller {
                is_authorized = true;
                break;
            }
        }
        
        if !is_authorized {
            panic!("Unauthorized wager contract");
        }
        
        
        Self::update_share_balance(&env, farmer, adjustment)
    }
    
    fn update_share_balance(env: &Env, farmer: Address, adjustment: i128) -> i128 {
        
        let yield_balances_key = Symbol::new(env, "yield_balances");
        let mut yield_balances: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&yield_balances_key)
            .unwrap_or_else(|| Map::new(env));
            
        let current_yield = yield_balances
            .get(farmer.clone())
            .unwrap_or_else(|| 0i128);
            
        let new_yield = current_yield + adjustment.clone();
        yield_balances.set(farmer.clone(), new_yield.clone());
        env.storage().persistent().set(&yield_balances_key, &yield_balances);
        
    
        let wager_history_key = Symbol::new(env, "wager_history");
        let mut wager_history: Map<Symbol, Map<Address, i128>> = env
            .storage()
            .persistent()
            .get(&wager_history_key)
            .unwrap_or_else(|| Map::new(env));
            
        let timestamp = env.ledger().timestamp();
        let time_key = Self::timestamp_to_symbol(env, timestamp);
        
        let mut time_entry: Map<Address, i128> = wager_history
            .get(time_key.clone())
            .unwrap_or_else(|| Map::new(env));
            
        time_entry.set(farmer, adjustment.clone());
        wager_history.set(time_key, time_entry);
        env.storage().persistent().set(&wager_history_key, &wager_history);
        
        new_yield
    }
    

    pub fn supply_liquidity(env: Env, lending_pool: Address, amount: i128) -> i128 {
        
        let admin = env
            .storage()
            .persistent()
            .get(&Symbol::new(&env, "admin"))
            .unwrap_or_else(|| panic!("Admin not configured"));
            
        if env.current_contract_address() != admin {
            panic!("Only admin can supply liquidity");
        }
        
   
        let token_key = Symbol::new(&env, "token");
        let token_address: Address = env
            .storage()
            .persistent()
            .get(&token_key)
            .unwrap_or_else(|| 
                panic!("Token address not configured")
            );
        
        let token_client = TokenClient::new(&env, &token_address);
        

        token_client.transfer(
            &env.current_contract_address(), 
            &lending_pool, 
            &amount
        );
        
        let interest: i128 = env.invoke_contract(
            &lending_pool,
            &Symbol::new(&env, "supply_liquidity"),
            Vec::from_array(&env, [
                env.current_contract_address().into_val(&env),
                amount.into_val(&env)
            ])
        );
        

        let lending_history_key = Symbol::new(&env, "lending_history");
        let mut lending_history: Map<Symbol, i128> = env
            .storage()
            .persistent()
            .get(&lending_history_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let timestamp = env.ledger().timestamp();
        let ts_key = Self::timestamp_to_symbol(&env, timestamp);
        lending_history.set(ts_key, amount.clone());
        env.storage().persistent().set(&lending_history_key, &lending_history);
        
        interest
    }
    
    pub fn compound_into_value(env: Env, _farmer: Address, interest: i128) -> i128 {

        let admin = env
            .storage()
            .persistent()
            .get(&Symbol::new(&env, "admin"))
            .unwrap_or_else(|| panic!("Admin not configured"));
            
        if env.current_contract_address() != admin {
            panic!("Only admin can compound interest");
        }
        
      
        let vault_value_key = Symbol::new(&env, "vault_value");
        let vault_value = env
            .storage()
            .persistent()
            .get(&vault_value_key)
            .unwrap_or_else(|| 0i128);
            
        let new_value = vault_value + interest.clone();
        env.storage().persistent().set(&vault_value_key, &new_value);
        
        interest
    }
    

    pub fn withdraw(env: Env, farmer: Address, shares: i128) -> i128 {
        farmer.require_auth();
        
   
        let shares_key = Symbol::new(&env, "shares");
        let balances: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&shares_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let farmer_shares = balances
            .get(farmer.clone())
            .unwrap_or_else(|| 0i128);
            
        if farmer_shares < shares {
            panic!("Insufficient shares");
        }
        
        let total_supply_key = Symbol::new(&env, "total_supply");
        let total_supply = env
            .storage()
            .persistent()
            .get(&total_supply_key)
            .unwrap_or_else(|| 0i128);
            
        let vault_value_key = Symbol::new(&env, "vault_value");
        let vault_value = env
            .storage()
            .persistent()
            .get(&vault_value_key)
            .unwrap_or_else(|| 0i128);
            
        
        let amount = shares.clone() * vault_value / total_supply;
        

        let yield_balances_key = Symbol::new(&env, "yield_balances");
        let mut yield_balances: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&yield_balances_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let yield_amount = yield_balances
            .get(farmer.clone())
            .unwrap_or_else(|| 0i128);
            
        yield_balances.set(farmer.clone(), 0i128);
        env.storage().persistent().set(&yield_balances_key, &yield_balances);
        
        let mut new_balances = balances.clone();
        new_balances.set(farmer.clone(), farmer_shares - shares.clone());
        env.storage().persistent().set(&shares_key, &new_balances);
        
        let new_supply = total_supply - shares.clone();
        env.storage().persistent().set(&total_supply_key, &new_supply);
        
        let new_value = vault_value - amount.clone();
        env.storage().persistent().set(&vault_value_key, &new_value);
        
        let total_amount = amount.clone() + yield_amount.clone();
        
        let token_key = Symbol::new(&env, "token");
        let token_address: Address = env
            .storage()
            .persistent()
            .get(&token_key)
            .unwrap_or_else(|| 
                panic!("Token address not configured")
            );
        
        let token_client = TokenClient::new(&env, &token_address);
        
        token_client.transfer(
            &env.current_contract_address(), 
            &farmer, 
            &total_amount
        );
        
        total_amount
    }
    

    pub fn ping(env: Env) -> String {
        String::from_str(&env, "KaleVault is alive!")
    }
}
