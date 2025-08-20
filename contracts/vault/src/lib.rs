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
   
}