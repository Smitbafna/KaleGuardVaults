#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Address, Map, Symbol, String, token::TokenClient, Vec};

#[contract]
pub struct LendingPoolContract;

#[contractimpl]
impl LendingPoolContract {
    pub fn initialize(env: Env, admin: Address, token_address: Address) -> bool {
      
        let init_key = Symbol::new(&env, "initialized");
        if env.storage().persistent().has(&init_key) {
            panic!("Contract already initialized");
        }
       
        let admin_key = Symbol::new(&env, "admin");
        env.storage().persistent().set(&admin_key, &admin);
        
        let token_key = Symbol::new(&env, "token");
        env.storage().persistent().set(&token_key, &token_address);
        
       
        let base_rate_key = Symbol::new(&env, "base_rate");
        env.storage().persistent().set(&base_rate_key, &3_i128);
        
        let util_slope_key = Symbol::new(&env, "util_slope");
        env.storage().persistent().set(&util_slope_key, &5_i128); 
        
        let max_rate_key = Symbol::new(&env, "max_rate");
        env.storage().persistent().set(&max_rate_key, &15_i128); 
        
        
        let collateral_ratio_key = Symbol::new(&env, "collateral_ratio");
        env.storage().persistent().set(&collateral_ratio_key, &150_i128); 
        
       
        let allowed_borrowers_key = Symbol::new(&env, "allowed_borrowers");
        let allowed_borrowers = Vec::<Address>::new(&env);
        env.storage().persistent().set(&allowed_borrowers_key, &allowed_borrowers);
        
       
        env.storage().persistent().set(&init_key, &true);
        
        true
    }
    
  
    pub fn add_allowed_borrower(env: Env, admin: Address, borrower: Address) -> bool {
       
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
        
        let allowed_borrowers_key = Symbol::new(&env, "allowed_borrowers");
        let mut allowed_borrowers: Vec<Address> = env
            .storage()
            .persistent()
            .get(&allowed_borrowers_key)
            .unwrap_or_else(|| Vec::new(&env));
            
       
        for i in 0..allowed_borrowers.len() {
            if allowed_borrowers.get(i).unwrap() == borrower {
                return false;
            }
        }
        
       
        allowed_borrowers.push_back(borrower);
        env.storage().persistent().set(&allowed_borrowers_key, &allowed_borrowers);
        
        true
    }
    
    pub fn supply_liquidity(env: Env, supplier: Address, amount: i128) -> i128 {
       
        supplier.require_auth();
        
       
        if amount <= 0 {
            panic!("Supply amount must be positive");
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
            &supplier,
            &env.current_contract_address(),
            &amount
        );
        
       
        let suppliers_key = Symbol::new(&env, "suppliers");
        let mut suppliers: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&suppliers_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let current_supply = suppliers
            .get(supplier.clone())
            .unwrap_or_else(|| 0i128);
            
        suppliers.set(supplier.clone(), current_supply + amount.clone());
        env.storage().persistent().set(&suppliers_key, &suppliers);
        
        
        let total_supply_key = Symbol::new(&env, "total_supply");
        let total_supply = env
            .storage()
            .persistent()
            .get(&total_supply_key)
            .unwrap_or_else(|| 0i128);
            
        env.storage().persistent().set(&total_supply_key, &(total_supply + amount.clone()));
        
       
        let history_key = Symbol::new(&env, "supply_history");
        let mut history: Map<Symbol, Map<Address, i128>> = env
            .storage()
            .persistent()
            .get(&history_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let counter_key = Symbol::new(&env, "transaction_counter");
        let counter: i128 = env.storage().persistent().get(&counter_key).unwrap_or_else(|| 0);
        let new_counter = counter + 1;
        env.storage().persistent().set(&counter_key, &new_counter);
        let time_symbol = Symbol::new(&env, "tx_id");
        
        let mut time_entry: Map<Address, i128> = history
            .get(time_symbol.clone())
            .unwrap_or_else(|| Map::new(&env));
            
        time_entry.set(supplier.clone(), amount.clone());
        history.set(time_symbol, time_entry);
        env.storage().persistent().set(&history_key, &history);
        
       
        Self::update_last_activity(&env, supplier.clone());
        
        
        let interest = Self::calculate_interest(&env, amount.clone());
        
    
        let interest_key = Symbol::new(&env, "accrued_interest");
        let mut interest_map: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&interest_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let current_interest = interest_map
            .get(supplier.clone())
            .unwrap_or_else(|| 0i128);
            
        interest_map.set(supplier, current_interest + interest.clone());
        env.storage().persistent().set(&interest_key, &interest_map);
        
        interest
    }
    
    fn calculate_interest(env: &Env, amount: i128) -> i128 {
     
        let total_supply_key = Symbol::new(&env, "total_supply");
        let total_supply = env
            .storage()
            .persistent()
            .get(&total_supply_key)
            .unwrap_or_else(|| 0i128);
            
        let total_borrowed_key = Symbol::new(&env, "total_borrowed");
        let total_borrowed = env
            .storage()
            .persistent()
            .get(&total_borrowed_key)
            .unwrap_or_else(|| 0i128);
            
    
        let utilization_rate = if total_supply > 0 {
            total_borrowed * 100 / total_supply
        } else {
            0i128
        };
        
      
        let base_rate_key = Symbol::new(&env, "base_rate");
        let base_rate = env
            .storage()
            .persistent()
            .get(&base_rate_key)
            .unwrap_or_else(|| 3i128); 
            
        let util_slope_key = Symbol::new(&env, "util_slope");
        let util_slope = env
            .storage()
            .persistent()
            .get(&util_slope_key)
            .unwrap_or_else(|| 5i128); 
            
        let max_rate_key = Symbol::new(&env, "max_rate");
        let max_rate = env
            .storage()
            .persistent()
            .get(&max_rate_key)
            .unwrap_or_else(|| 15i128);
        
        let mut interest_rate = base_rate + (utilization_rate * util_slope / 100);
        
        if interest_rate > max_rate {
            interest_rate = max_rate;
        }
        
     
        amount * interest_rate / 10000
    }
    
    pub fn withdraw_liquidity(env: Env, supplier: Address, amount: i128) -> i128 {
       
        supplier.require_auth();
        
     
        if amount <= 0 {
            panic!("Withdrawal amount must be positive");
        }
        
      
        let suppliers_key = Symbol::new(&env, "suppliers");
        let suppliers: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&suppliers_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let current_supply = suppliers
            .get(supplier.clone())
            .unwrap_or_else(|| 0i128);
            
        if current_supply < amount {
            panic!("Insufficient liquidity supplied");
        }
        
    
        let total_supply_key = Symbol::new(&env, "total_supply");
        let total_supply = env
            .storage()
            .persistent()
            .get(&total_supply_key)
            .unwrap_or_else(|| 0i128);
            
        let total_borrowed_key = Symbol::new(&env, "total_borrowed");
        let total_borrowed = env
            .storage()
            .persistent()
            .get(&total_borrowed_key)
            .unwrap_or_else(|| 0i128);
            
        let available_liquidity = total_supply - total_borrowed;
        
        if available_liquidity < amount {
            panic!("Insufficient liquidity available in pool");
        }
        

        let interest_key = Symbol::new(&env, "accrued_interest");
        let interest_map: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&interest_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let accrued_interest = interest_map
            .get(supplier.clone())
            .unwrap_or_else(|| 0i128);
            
        let mut new_suppliers = suppliers.clone();
        new_suppliers.set(supplier.clone(), current_supply - amount.clone());
        env.storage().persistent().set(&suppliers_key, &new_suppliers);
        
    
        env.storage().persistent().set(&total_supply_key, &(total_supply - amount.clone()));
    
        let mut new_interest_map = interest_map.clone();
        new_interest_map.set(supplier.clone(), 0i128);
        env.storage().persistent().set(&interest_key, &new_interest_map);
        
     
        let history_key = Symbol::new(&env, "withdrawal_history");
        let mut history: Map<Symbol, Map<Address, i128>> = env
            .storage()
            .persistent()
            .get(&history_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let counter_key = Symbol::new(&env, "transaction_counter");
        let counter: i128 = env.storage().persistent().get(&counter_key).unwrap_or_else(|| 0);
        let new_counter = counter + 1;
        env.storage().persistent().set(&counter_key, &new_counter);
        let time_symbol = Symbol::new(&env, "tx_id");
        
        let mut time_entry: Map<Address, i128> = history
            .get(time_symbol.clone())
            .unwrap_or_else(|| Map::new(&env));
            
        let total_amount = amount.clone() + accrued_interest.clone();
        time_entry.set(supplier.clone(), total_amount.clone());
        history.set(time_symbol, time_entry);
        env.storage().persistent().set(&history_key, &history);
        
        Self::update_last_activity(&env, supplier.clone());
        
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
            &supplier,
            &total_amount
        );
        
        total_amount
    }
    
    fn update_last_activity(env: &Env, user: Address) {
        let activity_key = Symbol::new(env, "last_activity");
        let mut activity_map: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&activity_key)
            .unwrap_or_else(|| Map::new(env));
            
        activity_map.set(user, env.ledger().timestamp() as i128);
        env.storage().persistent().set(&activity_key, &activity_map);
    }
    
   
    pub fn borrow(env: Env, borrower: Address, amount: i128) -> bool {
        borrower.require_auth();
        
       
        if amount <= 0 {
            panic!("Borrow amount must be positive");
        }
        
        
        let allowed_borrowers_key = Symbol::new(&env, "allowed_borrowers");
        let allowed_borrowers: Vec<Address> = env
            .storage()
            .persistent()
            .get(&allowed_borrowers_key)
            .unwrap_or_else(|| Vec::new(&env));
            
        let mut is_allowed = false;
        for i in 0..allowed_borrowers.len() {
            if allowed_borrowers.get(i).unwrap() == borrower {
                is_allowed = true;
                break;
            }
        }
        
        if !is_allowed {
            panic!("Borrower not authorized");
        }
        
        
        let total_supply_key = Symbol::new(&env, "total_supply");
        let total_supply = env
            .storage()
            .persistent()
            .get(&total_supply_key)
            .unwrap_or_else(|| 0i128);
            
        let total_borrowed_key = Symbol::new(&env, "total_borrowed");
        let total_borrowed = env
            .storage()
            .persistent()
            .get(&total_borrowed_key)
            .unwrap_or_else(|| 0i128);            
        let available_liquidity = total_supply - total_borrowed;
        
        if available_liquidity < amount {
            panic!("Insufficient liquidity in pool");
        }
        
       
        let collateral_key = Symbol::new(&env, "collateral");
        let collateral: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&collateral_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let borrower_collateral = collateral
            .get(borrower.clone())
            .unwrap_or_else(|| 0i128);            
        let borrowers_key = Symbol::new(&env, "borrowers");
        let borrowers: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&borrowers_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let existing_loan = borrowers
            .get(borrower.clone())
            .unwrap_or_else(|| 0i128);            
        
        let collateral_ratio_key = Symbol::new(&env, "collateral_ratio");
        let collateral_ratio = env
            .storage()
            .persistent()
            .get(&collateral_ratio_key)
            .unwrap_or_else(|| 150i128); 

        let total_loan = existing_loan + amount.clone();
        let required_collateral = total_loan * collateral_ratio / 100;
        
        if borrower_collateral < required_collateral {
            panic!("Insufficient collateral");
        }
        
        let mut new_borrowers = borrowers.clone();
        new_borrowers.set(borrower.clone(), total_loan);
        env.storage().persistent().set(&borrowers_key, &new_borrowers);
        
        
        env.storage().persistent().set(&total_borrowed_key, &(total_borrowed + amount.clone()));
        
       
        let history_key = Symbol::new(&env, "borrow_history");
        let mut history: Map<Symbol, Map<Address, i128>> = env
            .storage()
            .persistent()
            .get(&history_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let counter_key = Symbol::new(&env, "transaction_counter");
        let counter: i128 = env.storage().persistent().get(&counter_key).unwrap_or_else(|| 0);
        let new_counter = counter + 1;
        env.storage().persistent().set(&counter_key, &new_counter);
        let time_symbol = Symbol::new(&env, "tx_id");
        
        let mut time_entry: Map<Address, i128> = history
            .get(time_symbol.clone())
            .unwrap_or_else(|| Map::new(&env));
            
        time_entry.set(borrower.clone(), amount.clone());
        history.set(time_symbol, time_entry);
        env.storage().persistent().set(&history_key, &history);
        
        Self::update_last_activity(&env, borrower.clone());
        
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
            &borrower,
            &amount
        );
        
        true
    }
    

    pub fn repay_loan(env: Env, borrower: Address, amount: i128) -> i128 {
       
        borrower.require_auth();
        
        
        if amount <= 0 {
            panic!("Repayment amount must be positive");
        }
        
        
        let borrowers_key = Symbol::new(&env, "borrowers");
        let borrowers: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&borrowers_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let existing_loan = borrowers
            .get(borrower.clone())
            .unwrap_or_else(|| 0i128);
            
        if existing_loan == 0 {
            panic!("No outstanding loan");
        }
        
       
        let repayment_amount = if amount > existing_loan {
            existing_loan.clone()
        } else {
            amount.clone()
        };
        
      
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
            &borrower,
            &env.current_contract_address(),
            &repayment_amount
        );
        
    
        let new_loan_amount = existing_loan - repayment_amount.clone();
        let mut new_borrowers = borrowers.clone();
        new_borrowers.set(borrower.clone(), new_loan_amount.clone());
        env.storage().persistent().set(&borrowers_key, &new_borrowers);
        
      
        let total_borrowed_key = Symbol::new(&env, "total_borrowed");
        let total_borrowed = env
            .storage()
            .persistent()
            .get(&total_borrowed_key)
            .unwrap_or_else(|| 0i128);            
        env.storage().persistent().set(&total_borrowed_key, &(total_borrowed - repayment_amount.clone()));
        

        let history_key = Symbol::new(&env, "repayment_history");
        let mut history: Map<Symbol, Map<Address, i128>> = env
            .storage()
            .persistent()
            .get(&history_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let counter_key = Symbol::new(&env, "transaction_counter");
        let counter: i128 = env.storage().persistent().get(&counter_key).unwrap_or_else(|| 0);
        let new_counter = counter + 1;
        env.storage().persistent().set(&counter_key, &new_counter);
        let time_symbol = Symbol::new(&env, "tx_id");
        
        let mut time_entry: Map<Address, i128> = history
            .get(time_symbol.clone())
            .unwrap_or_else(|| Map::new(&env));
            
        time_entry.set(borrower.clone(), repayment_amount.clone());
        history.set(time_symbol, time_entry);
        env.storage().persistent().set(&history_key, &history);
        
       
        Self::update_last_activity(&env, borrower.clone());
        
       
        new_loan_amount
    }
    
    pub fn add_collateral(env: Env, borrower: Address, amount: i128) -> i128 {
       
        borrower.require_auth();
        
       
        if amount <= 0 {
            panic!("Collateral amount must be positive");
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
            &borrower,
            &env.current_contract_address(),
            &amount
        );
        
        let collateral_key = Symbol::new(&env, "collateral");
        let mut collateral: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&collateral_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let existing_collateral = collateral
            .get(borrower.clone())
            .unwrap_or_else(|| 0i128);
            
        let new_collateral = existing_collateral + amount.clone();
        collateral.set(borrower.clone(), new_collateral.clone());
        env.storage().persistent().set(&collateral_key, &collateral);
        

        let history_key = Symbol::new(&env, "collateral_history");
        let mut history: Map<Symbol, Map<Address, i128>> = env
            .storage()
            .persistent()
            .get(&history_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let counter_key = Symbol::new(&env, "transaction_counter");
        let counter: i128 = env.storage().persistent().get(&counter_key).unwrap_or_else(|| 0);
        let new_counter = counter + 1;
        env.storage().persistent().set(&counter_key, &new_counter);
        let time_symbol = Symbol::new(&env, "tx_id");
        
        let mut time_entry: Map<Address, i128> = history
            .get(time_symbol.clone())
            .unwrap_or_else(|| Map::new(&env));
            
        time_entry.set(borrower.clone(), amount.clone());
        history.set(time_symbol, time_entry);
        env.storage().persistent().set(&history_key, &history);
        
      
        Self::update_last_activity(&env, borrower.clone());
        
   
        new_collateral
    }
    

    pub fn withdraw_collateral(env: Env, borrower: Address, amount: i128) -> i128 {
    
        borrower.require_auth();
        

        if amount <= 0 {
            panic!("Withdrawal amount must be positive");
        }
        

        let collateral_key = Symbol::new(&env, "collateral");
        let collateral: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&collateral_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let existing_collateral = collateral
            .get(borrower.clone())
            .unwrap_or_else(|| 0i128);            
        if existing_collateral < amount {
            panic!("Insufficient collateral");
        }
        
   
        let borrowers_key = Symbol::new(&env, "borrowers");
        let borrowers: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&borrowers_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let existing_loan = borrowers
            .get(borrower.clone())
            .unwrap_or_else(|| 0i128);            
        if existing_loan > 0 {

            let new_collateral = existing_collateral - amount.clone();

            let collateral_ratio_key = Symbol::new(&env, "collateral_ratio");
            let collateral_ratio = env
                .storage()
                .persistent()
                .get(&collateral_ratio_key)
                .unwrap_or_else(|| 150i128);
                
            let required_collateral = existing_loan * collateral_ratio / 100;
            
            if new_collateral < required_collateral {
                panic!("Withdrawal would violate collateral ratio");
            }
        }
        

        let mut new_collateral_map = collateral.clone();
        let remaining_collateral = existing_collateral - amount.clone();
        new_collateral_map.set(borrower.clone(), remaining_collateral.clone());
        env.storage().persistent().set(&collateral_key, &new_collateral_map);
        
   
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
            &borrower,
            &amount
        );
        
  
        let history_key = Symbol::new(&env, "collateral_withdrawal_history");
        let mut history: Map<Symbol, Map<Address, i128>> = env
            .storage()
            .persistent()
            .get(&history_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let counter_key = Symbol::new(&env, "transaction_counter");
        let counter: i128 = env.storage().persistent().get(&counter_key).unwrap_or_else(|| 0);
        let new_counter = counter + 1;
        env.storage().persistent().set(&counter_key, &new_counter);
        let time_symbol = Symbol::new(&env, "tx_id");
        
        let mut time_entry: Map<Address, i128> = history
            .get(time_symbol.clone())
            .unwrap_or_else(|| Map::new(&env));
            
        time_entry.set(borrower.clone(), amount.clone());
        history.set(time_symbol, time_entry);
        env.storage().persistent().set(&history_key, &history);
        
     
        Self::update_last_activity(&env, borrower.clone());
        
       
        remaining_collateral
    }
    
   
    pub fn get_user_position(env: Env, user: Address) -> Map<Symbol, i128> {
        
        let mut result = Map::new(&env);
        
        
        let suppliers_key = Symbol::new(&env, "suppliers");
        let suppliers: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&suppliers_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let supplied = suppliers
            .get(user.clone())
            .unwrap_or_else(|| 0i128);
            
        result.set(Symbol::new(&env, "supplied"), supplied);
        
        
        let borrowers_key = Symbol::new(&env, "borrowers");
        let borrowers: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&borrowers_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let borrowed = borrowers
            .get(user.clone())
            .unwrap_or_else(|| 0i128);
            
        result.set(Symbol::new(&env, "borrowed"), borrowed);
        
    
        let collateral_key = Symbol::new(&env, "collateral");
        let collateral: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&collateral_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let user_collateral = collateral
            .get(user.clone())
            .unwrap_or_else(|| 0i128);
            
        result.set(Symbol::new(&env, "collateral"), user_collateral);
  
        let interest_key = Symbol::new(&env, "accrued_interest");
        let interest_map: Map<Address, i128> = env
            .storage()
            .persistent()
            .get(&interest_key)
            .unwrap_or_else(|| Map::new(&env));
            
        let interest = interest_map
            .get(user.clone())
            .unwrap_or_else(|| 0i128);
            
        result.set(Symbol::new(&env, "interest"), interest);
        
        result
    }
    
   
    pub fn ping(env: Env) -> String {
        String::from_str(&env, "LendingPool is alive!")
    }
}
