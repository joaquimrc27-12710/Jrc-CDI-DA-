# BigwasLoan Smart Contract (Soroban)

A simple loan management smart contract built using the **Soroban SDK (Rust, no_std)**.  
It supports loan creation, repayments, overdue detection, and reminder tracking for borrowers.

---

## 📌 Overview

The `BigwasLoan` contract allows an admin to:

- Create loan records for borrowers
- Set minimum due amounts and due dates
- Track payments made by borrowers
- Automatically mark loans as paid
- Activate reminders when loans are overdue

Borrowers can:

- Pay their due amount
- Check loan status indirectly through stored state

---

## ⚙️ Features

### 🧑‍💼 Admin Functions
- Initialize contract (`init`)
- Create loan records (`create_loan`)

### 👤 Borrower Functions
- Pay loan due (`pay_due`)
- Check loan details (`get_loan`)

### ⏰ Automation Logic
- Detect overdue loans (`check_overdue`)
- Activate reminder system
- Disable reminders once fully paid

---

## 📦 Data Model

### `LoanAccount`
```rust
pub struct LoanAccount {
    pub borrower: Address,
    pub minimum_due: i128,
    pub amount_paid: i128,
    pub due_timestamp: u64,
    pub is_paid: bool,
}


Contract Id:

✅ Transaction submitted successfully!
🔗 https://stellar.expert/explorer/testnet/tx/371baf7dbabf0175a8caa24e37a7ba50983784cde5dc9204dde07a33441046c2
🔗 https://lab.stellar.org/r/testnet/contract/CDBXCODVAHX7ZZPDH2VUCC5IZSFHCZUPQELK5GGX7FG2Y5ZRPLEJWFUJ
✅ Deployed!
CDBXCODVAHX7ZZPDH2VUCC5IZSFHCZUPQELK5GGX7FG2Y5ZRPLEJWFUJ