
#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Symbol, Map, Address, String, Vec, IntoVal};

#[contract]
pub struct ReflectorClientContract;

#[contractimpl]
impl ReflectorClientContract {
   
    pub fn initialize(env: Env, admin: Address, oracle_addresses: Vec<Address>, reflector_oracle_address: Address) -> bool {
     
        let init_key = Symbol::new(&env, "initialized");
        if env.storage().persistent().has(&init_key) {
            panic!("Contract already initialized");
        }
        
       
        let admin_key = Symbol::new(&env, "admin");
        env.storage().persistent().set(&admin_key, &admin);
        
       
        let reflector_key = Symbol::new(&env, "reflector_oracle");
        env.storage().persistent().set(&reflector_key, &reflector_oracle_address);
        
       
        let oracle_key = Symbol::new(&env, "oracle_sources");
        env.storage().persistent().set(&oracle_key, &oracle_addresses);
        
      
        let interval_key = Symbol::new(&env, "update_interval");
        env.storage().persistent().set(&interval_key, &5i128); 
        
    
        let last_update_key = Symbol::new(&env, "last_update");
        let last_update: Map<Address, i128> = Map::new(&env);
        env.storage().persistent().set(&last_update_key, &last_update);
        
   
        env.storage().persistent().set(&init_key, &true);
        
        true
    }
  
    pub fn get_price(env: Env, token: Symbol) -> Option<i128> {
       
        Self::get_reflector_price(&env, token)
    }
   
    fn get_reflector_price(env: &Env, asset: Symbol) -> Option<i128> {
        let reflector_key = Symbol::new(env, "reflector_oracle");
        let reflector_oracle: Address = env
            .storage()
            .persistent()
            .get(&reflector_key)?;
            
       
        let result: Option<i128> = env.invoke_contract(
            &reflector_oracle,
            &Symbol::new(env, "lastprice"),
            Vec::from_array(env, [asset.into_val(env)])
        );
        
        result
    }    
    pub fn update_price(env: Env, admin: Address, token_symbol: Symbol, price: i128) -> i128 {
        
        admin.require_auth();
        
        let admin_key = Symbol::new(&env, "admin");
        let authorized_admin = env
            .storage()
            .persistent()
            .get(&admin_key)
            .unwrap_or_else(|| {
               
                let admin_string = String::from_str(&env, "admin");
                Address::from_string(&admin_string)
            });
            
        if admin != authorized_admin {
            panic!("Unauthorized admin");
        }
        
        let prices_key = Symbol::new(&env, "token_prices");
        let mut prices: Map<Symbol, i128> = env
            .storage()
            .persistent()
            .get(&prices_key)
            .unwrap_or_else(|| Map::new(&env));
            
        prices.set(token_symbol.clone(), price.clone());
        env.storage().persistent().set(&prices_key, &prices);
        
        let timestamp = env.ledger().timestamp();
        
        let token_history_key = Symbol::new(&env, "token_history");
        let mut token_history: Map<Symbol, Map<Symbol, i128>> = env
            .storage()
            .persistent()
            .get(&token_history_key)
            .unwrap_or_else(|| Map::new(&env));

        let mut price_entries = token_history
            .get(token_symbol.clone())
            .unwrap_or_else(|| Map::new(&env));
            
       
        let ts_key = Symbol::new(&env, "timestamp");
        
        price_entries.set(ts_key, timestamp as i128);
        price_entries.set(Symbol::new(&env, "price"), price);
        
      
        token_history.set(token_symbol.clone(), price_entries);
        env.storage().persistent().set(&token_history_key, &token_history);
        
        price
    }
    
 
    pub fn check_price_spike(env: Env, token_symbol: Symbol) -> i128 {
        
        let current_price = Self::get_reflector_price(&env, token_symbol.clone()).unwrap_or(0);
        
       
        let token_history_key = Symbol::new(&env, "token_history");
        let token_history: Map<Symbol, Map<Symbol, i128>> = env
            .storage()
            .persistent()
            .get(&token_history_key)
            .unwrap_or_else(|| Map::new(&env));
            
        if let Some(price_entries) = token_history.get(token_symbol.clone()) {
            let price_key = Symbol::new(&env, "price");
            if let Some(historical_price) = price_entries.get(price_key) {
              
                let price_diff = current_price - historical_price;
                let spike_percentage = if historical_price != 0 {
                    (price_diff * 100) / historical_price
                } else {
                    0
                };
                
              
                return spike_percentage;
            }
        }
        
        
        current_price
    }
    
    pub fn resolve_event(env: Env, event_id: Symbol) -> i128 {
        
        if event_id == Symbol::new(&env, "KALE_ABOVE_001") {
            let kale_price = Self::get_reflector_price(&env, Symbol::new(&env, "KALE")).unwrap_or(0);
            return if kale_price > 100 { 1 } else { -1 }; 
        }
        
        if event_id == Symbol::new(&env, "XLM_SPIKE_10PCT") {
            let spike = Self::check_price_spike(env.clone(), Symbol::new(&env, "XLM"));
            return if spike > 10 { 1 } else { -1 };
        }
        
       
        let events_key = Symbol::new(&env, "event_outcomes");
        let events: Map<Symbol, i128> = env
            .storage()
            .persistent()
            .get(&events_key)
            .unwrap_or_else(|| {
                let mut e = Map::new(&env);
                e.set(Symbol::new(&env, "CRYPTO_UP"), 1i128);
                e.set(Symbol::new(&env, "CRYPTO_DOWN"), -1i128);
                e.set(Symbol::new(&env, "PRICE_STABLE"), 0i128);
                e
            });
            
        events.get(event_id).unwrap_or_else(|| 1i128)
    }
    
    pub fn update_event(env: Env, admin: Address, event_id: Symbol, outcome: i128) -> i128 {
        
        admin.require_auth();
        
   
        let admin_key = Symbol::new(&env, "admin");
        let authorized_admin = env
            .storage()
            .persistent()
            .get(&admin_key)
            .unwrap_or_else(|| {
                
                let admin_string = String::from_str(&env, "admin");
                Address::from_string(&admin_string)
            });
            
        if admin != authorized_admin {
            panic!("Unauthorized admin");
        }
   
        let events_key = Symbol::new(&env, "event_outcomes");
        let mut events: Map<Symbol, i128> = env
            .storage()
            .persistent()
            .get(&events_key)
            .unwrap_or_else(|| Map::new(&env));
            
        events.set(event_id.clone(), outcome.clone());
        env.storage().persistent().set(&events_key, &events);
        
        outcome
    }
    
 
   
    
    
    fn recalculate_price(env: &Env, token_symbol: Symbol) -> i128 {
   
        let oracle_prices_key = Symbol::new(env, "oracle_prices");
        let oracle_prices: Map<Address, Map<Symbol, i128>> = env
            .storage()
            .persistent()
            .get(&oracle_prices_key)
            .unwrap_or_else(|| Map::new(env));
            
        let mut sum = 0i128;
        let mut count = 0i128;
        
       
        for (_, token_prices) in oracle_prices.iter() {
            if let Some(price) = token_prices.get(token_symbol.clone()) {
                sum = sum + price;
                count = count + 1i128;
            }
        }
        
        let aggregated_price = if count > 0i128 {
            sum / count
        } else {
           
            0i128
        };
        
 
        let oracle_price = Self::get_reflector_price(&env, token_symbol.clone()).unwrap_or(0);
        
       
        let prices_key = Symbol::new(env, "token_prices");
        let mut prices: Map<Symbol, i128> = env
            .storage()
            .persistent()
            .get(&prices_key)
            .unwrap_or_else(|| Map::new(env));
            
        prices.set(token_symbol.clone(), oracle_price.clone());
        env.storage().persistent().set(&prices_key, &prices);
        
        let token_history_key = Symbol::new(env, "token_history");
        let mut token_history: Map<Symbol, Map<Symbol, i128>> = env
            .storage()
            .persistent()
            .get(&token_history_key)
            .unwrap_or_else(|| Map::new(env));
            
       
        let mut price_entries = token_history
            .get(token_symbol.clone())
            .unwrap_or_else(|| Map::new(env));
            
        
        let ts_key = Symbol::new(env, "timestamp");
        let timestamp = env.ledger().timestamp();
        
      
        price_entries.set(ts_key, timestamp as i128);
        price_entries.set(Symbol::new(env, "price"), oracle_price.clone());
        
        token_history.set(token_symbol.clone(), price_entries);
        env.storage().persistent().set(&token_history_key, &token_history);
        
        oracle_price
    }

    pub fn ping(env: Env) -> String {
        String::from_str(&env, "ReflectorClient is alive!")
    }
}
