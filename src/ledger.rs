pub mod ledger {
    use crate::transaction::transaction::{Transaction, TransactionKind};

    #[derive(Debug)]
    pub enum LedgerError {
        NegativeBalance,
        Overflow,
    }

    pub struct Ledger {
        transactions: Vec<Transaction>,
        balance: i64,
    }

    impl Ledger {
        pub fn new() -> Self {
            Self {
                transactions: Vec::new(),
                balance: 0,
            }
        }

        pub fn add_transaction(&mut self, transaction: Transaction) -> Result<(), LedgerError> {
            let next = self.balance.checked_add(transaction.delta()).ok_or(LedgerError::Overflow)?;

            if next < 0 {
                return Err(LedgerError::NegativeBalance);
            }

            self.balance = next;
            self.transactions.push(transaction);

            Ok(())
        }

        pub fn balance(&self) -> i64 {
            self.balance
        }

        pub fn list_transactions(&self) -> &Vec<Transaction> {
            &self.transactions
        }
    }
}
