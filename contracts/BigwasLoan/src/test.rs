#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Env, Address};

fn setup() -> (Env, Address, Address) {
    let env = Env::default();
    let admin = Address::generate(&env);
    let borrower = Address::generate(&env);

    (env, admin, borrower)
}

#[test]
fn test_init() {
    let (env, admin, _) = setup();

    BigwasLoan::init(env.clone(), admin.clone());

    let stored_admin: Address = env
        .storage()
        .instance()
        .get(&DataKey::Admin)
        .unwrap();

    assert_eq!(stored_admin, admin);
}

#[test]
fn test_create_loan() {
    let (env, admin, borrower) = setup();

    BigwasLoan::init(env.clone(), admin.clone());

    BigwasLoan::create_loan(
        env.clone(),
        borrower.clone(),
        1000,
        env.ledger().timestamp() + 1000,
    );

    let loan = BigwasLoan::get_loan(env.clone(), borrower.clone());

    assert_eq!(loan.borrower, borrower);
    assert_eq!(loan.minimum_due, 1000);
    assert_eq!(loan.amount_paid, 0);
    assert_eq!(loan.is_paid, false);
}

#[test]
fn test_pay_due_partial_and_full() {
    let (env, admin, borrower) = setup();

    BigwasLoan::init(env.clone(), admin.clone());

    BigwasLoan::create_loan(
        env.clone(),
        borrower.clone(),
        1000,
        env.ledger().timestamp() + 1000,
    );

    // partial payment
    BigwasLoan::pay_due(env.clone(), borrower.clone(), 400);

    let loan = BigwasLoan::get_loan(env.clone(), borrower.clone());
    assert_eq!(loan.amount_paid, 400);
    assert_eq!(loan.is_paid, false);

    // full payment
    BigwasLoan::pay_due(env.clone(), borrower.clone(), 600);

    let loan = BigwasLoan::get_loan(env.clone(), borrower.clone());
    assert_eq!(loan.amount_paid, 1000);
    assert_eq!(loan.is_paid, true);

    let reminder = BigwasLoan::reminder_active(env.clone(), borrower.clone());
    assert_eq!(reminder, false);
}

#[test]
fn test_overdue_activation() {
    let (env, admin, borrower) = setup();

    BigwasLoan::init(env.clone(), admin.clone());

    let due_time = env.ledger().timestamp() + 10;

    BigwasLoan::create_loan(
        env.clone(),
        borrower.clone(),
        1000,
        due_time,
    );

    // simulate time passing
    env.ledger().with_mut(|l| {
        l.timestamp = due_time + 100;
    });

    let is_overdue = BigwasLoan::check_overdue(env.clone(), borrower.clone());

    assert_eq!(is_overdue, true);

    let reminder = BigwasLoan::reminder_active(env.clone(), borrower.clone());
    assert_eq!(reminder, true);
}

#[test]
fn test_reminder_turns_off_after_payment() {
    let (env, admin, borrower) = setup();

    BigwasLoan::init(env.clone(), admin.clone());

    let due_time = env.ledger().timestamp() + 10;

    BigwasLoan::create_loan(
        env.clone(),
        borrower.clone(),
        1000,
        due_time,
    );

    // trigger overdue
    env.ledger().with_mut(|l| {
        l.timestamp = due_time + 100;
    });

    BigwasLoan::check_overdue(env.clone(), borrower.clone());

    // pay full
    BigwasLoan::pay_due(env.clone(), borrower.clone(), 1000);

    let reminder = BigwasLoan::reminder_active(env.clone(), borrower.clone());
    assert_eq!(reminder, false);
}