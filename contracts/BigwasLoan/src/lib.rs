#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol,
};

#[contract]
pub struct BigwasLoan;

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Admin,
    Loan(Address),       // borrower => LoanAccount
    Reminder(Address),   // borrower => bool active
}

#[derive(Clone)]
#[contracttype]
pub struct LoanAccount {
    pub borrower: Address,
    pub minimum_due: i128,
    pub amount_paid: i128,
    pub due_timestamp: u64,
    pub is_paid: bool,
}

#[contractimpl]
impl BigwasLoan {
    /// Initialize contract admin
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }

        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// Create a new loan record
    pub fn create_loan(
        env: Env,
        borrower: Address,
        minimum_due: i128,
        due_timestamp: u64,
    ) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .unwrap();

        admin.require_auth();

        let key = DataKey::Loan(borrower.clone());

        if env.storage().persistent().has(&key) {
            panic!("loan already exists");
        }

        let loan = LoanAccount {
            borrower: borrower.clone(),
            minimum_due,
            amount_paid: 0,
            due_timestamp,
            is_paid: false,
        };

        env.storage().persistent().set(&key, &loan);
        env.storage().persistent().set(&DataKey::Reminder(borrower), &false);
    }

    /// Borrower pays minimum due
    pub fn pay_due(env: Env, borrower: Address, amount: i128) {
        borrower.require_auth();

        let key = DataKey::Loan(borrower.clone());

        let mut loan: LoanAccount = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap();

        if loan.is_paid {
            panic!("already paid");
        }

        loan.amount_paid += amount;

        if loan.amount_paid >= loan.minimum_due {
            loan.is_paid = true;

            // stop reminders
            env.storage()
                .persistent()
                .set(&DataKey::Reminder(borrower.clone()), &false);

            env.events().publish(
                (symbol_short!("PAID"), borrower.clone()),
                loan.amount_paid,
            );
        }

        env.storage().persistent().set(&key, &loan);
    }

    /// Check overdue and activate reminders
    pub fn check_overdue(env: Env, borrower: Address) -> bool {
        let key = DataKey::Loan(borrower.clone());

        let loan: LoanAccount = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap();

        let now = env.ledger().timestamp();

        if now > loan.due_timestamp && !loan.is_paid {
            env.storage()
                .persistent()
                .set(&DataKey::Reminder(borrower.clone()), &true);

            env.events().publish(
                (symbol_short!("LATE"), borrower),
                now,
            );

            return true;
        }

        false
    }

    /// Read reminder status
    pub fn reminder_active(env: Env, borrower: Address) -> bool {
        env.storage()
            .persistent()
            .get(&DataKey::Reminder(borrower))
            .unwrap_or(false)
    }

    /// Get loan details
    pub fn get_loan(env: Env, borrower: Address) -> LoanAccount {
        env.storage()
            .persistent()
            .get(&DataKey::Loan(borrower))
            .unwrap()
    }
}