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