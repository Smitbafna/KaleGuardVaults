#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Address, Map, Symbol, String, token::TokenClient};

#[contract]
pub struct PensionHoardContract;

#[contractimpl]
impl PensionHoardContract {
   
    pub fn initialize(env: Env, admin: Address, vault: Address, token_address: Address) -> bool {
        
        let init_key = Symbol::new(&env, "initialized");
        if env.storage().persistent().has(&init_key) {
            panic!("Contract already initialized");
        }
        
        let admin_key = Symbol::new(&env, "admin");
        env.storage().persistent().set(&admin_key, &admin);
        
        let vault_key = Symbol::new(&env, "vault");
        env.storage().persistent().set(&vault_key, &vault);
        
        let token_key = Symbol::new(&env, "token");
        env.storage().persistent().set(&token_key, &token_address);
        
        env.storage().persistent().set(&init_key, &true);
        
        true
    }
    
    
    pub fn route_reserve(env: Env, from_vault: Address, farmer: Address, amount: i128) -> i128 {
        Self::receive_deposit(env.clone(), from_vault.clone(), amount, farmer.clone())
    }
    
    pub fn update_pension_balance(env: &Env, farmer: Address, amount: i128) -> i128 {
        let balances_key = Symbol::new(env, "balances");
        let mut balances: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&balances_key)
            .unwrap_or_else(|| Map::new(env));
            
        let current_balance = balances
            .get(farmer.clone())
            .unwrap_or_else(|| 0);
            
        let new_balance = current_balance + amount;
        balances.set(farmer, new_balance);
        env.storage().persistent().set(&balances_key, &balances);
        
        new_balance
    }
    
    
    pub fn receive_deposit(env: Env, from_vault: Address, amount: i128, farmer: Address) -> i128 {
       
        from_vault.require_auth();
        
       
        let vault_key = Symbol::new(&env, "vault");
        let authorized_vault = env
            .storage()
            .persistent()
            .get(&vault_key)
            .unwrap_or_else(|| 
                panic!("Vault address not configured")
            );
            
        if from_vault != authorized_vault {
            panic!("Unauthorized vault");
        }
        
       
        let token_key = Symbol::new(&env, "token");
        let token_address = env
            .storage()
            .persistent()
            .get(&token_key)
            .unwrap_or_else(|| 
                panic!("Token address not configured")
            );
            
        
        let token_client = TokenClient::new(&env, &token_address);
        
        token_client.transfer(
            &from_vault,
            &env.current_contract_address(),
            &amount
        );
        
       
        let updated_balance = Self::update_pension_balance(&env, farmer.clone(), amount);
        
      
        let total_balance_key = Symbol::new(&env, "total_tokens");
        let total_balance = env
            .storage()
            .persistent()
            .get(&total_balance_key)
            .unwrap_or_else(|| 0);
            
        let new_total = total_balance + amount;
        env.storage().persistent().set(&total_balance_key, &new_total);
        
     
        let deposit_history_key = Symbol::new(&env, "deposit_history");
        let mut deposit_history: Map<Address, Map<Symbol, i128>> = env
            .storage()
            .persistent()
            .get(&deposit_history_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let counter_key = Symbol::new(&env, "transaction_counter");
        let counter: i128 = env.storage().persistent().get(&counter_key).unwrap_or_else(|| 0);
        let new_counter = counter + 1;
        env.storage().persistent().set(&counter_key, &new_counter);
        let time_symbol = Symbol::new(&env, "tx_id");
        
        let mut farmer_history: Map<Symbol, i128> = deposit_history
            .get(farmer.clone())
            .unwrap_or_else(|| Map::new(&env));
            
        farmer_history.set(time_symbol, amount);
        deposit_history.set(farmer, farmer_history);
        env.storage().persistent().set(&deposit_history_key, &deposit_history);
        
       
        updated_balance
    }

    pub fn get_pension_balance(env: Env, farmer: Address) -> i128 {
        let balances_key = Symbol::new(&env, "balances");
        let balances: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&balances_key)
            .unwrap_or_else(|| Map::new(&env));
            
        balances
            .get(farmer)
            .unwrap_or_else(|| 0)
    }
    
   
    pub fn withdraw_pension(env: Env, farmer: Address, amount: i128) -> i128 {
       
        farmer.require_auth();
        
        let current_balance = Self::get_pension_balance(env.clone(), farmer.clone());
        
        if amount > current_balance {
            panic!("Insufficient pension balance");
        }
        
        let balances_key = Symbol::new(&env, "balances");
        let mut balances: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&balances_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let new_balance = current_balance - amount;
        balances.set(farmer.clone(), new_balance);
        env.storage().persistent().set(&balances_key, &balances);
       
        let token_key = Symbol::new(&env, "token");
        let token_address = env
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
            &amount
        );
        
       
        let total_balance_key = Symbol::new(&env, "total_tokens");
        let total_balance = env
            .storage()
            .persistent()
            .get(&total_balance_key)
            .unwrap_or_else(|| 0);
            
        let new_total = total_balance - amount;
        env.storage().persistent().set(&total_balance_key, &new_total);
        
       
        let history_key = Symbol::new(&env, "withdrawal_history");
        let mut history: Map<Address, Map<Symbol, i128>> = env
            .storage()
            .persistent()
            .get(&history_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let counter_key = Symbol::new(&env, "transaction_counter");
        let counter: i128 = env.storage().persistent().get(&counter_key).unwrap_or_else(|| 0);
        let new_counter = counter + 1;
        env.storage().persistent().set(&counter_key, &new_counter);
        let time_symbol = Symbol::new(&env, "tx_id");
        
        let mut farmer_history: Map<Symbol, i128> = history
            .get(farmer.clone())
            .unwrap_or_else(|| Map::new(&env));
            
        farmer_history.set(time_symbol, amount);
        history.set(farmer, farmer_history);
        env.storage().persistent().set(&history_key, &history);
        
        amount
    }
    
   
    pub fn get_total_balance(env: Env) -> i128 {
        
        let token_key = Symbol::new(&env, "token");
        let token_address = env
            .storage()
            .persistent()
            .get(&token_key)
            .unwrap_or_else(|| 
                panic!("Token address not configured")
            );
            
        let token_client = TokenClient::new(&env, &token_address);
        let actual_balance = token_client.balance(&env.current_contract_address());
        
        actual_balance
    }
    
    pub fn ping(env: Env) -> String {
        String::from_str(&env, "PensionHoard is alive!")
    }
}