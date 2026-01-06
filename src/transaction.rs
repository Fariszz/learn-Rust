pub mod transaction {

    
pub struct Transaction {
    id: u8,
    amount: i64,
    kind: TransactionKind,
    note: String,
}

#[derive(Debug)]
pub enum TransactionKind {
    Income,
    Expense,
}

#[derive(Debug)]
pub enum TransactionError {
    NegativeAmount(i64),
}

impl Transaction {
    pub fn new(id: u8, amount: i64, kind: TransactionKind, note: String) -> Result<Self, TransactionError> {
        if amount < 0 {
            return Err(TransactionError::NegativeAmount(amount));
        }

        Ok(Self { id, amount, kind, note })
    }

    pub fn amount(&self) -> i64 {
        self.amount
    }

    pub fn kind(&self) -> &TransactionKind {
        &self.kind
    }

    pub fn delta(&self) -> i64 {
        match self.kind {
            TransactionKind::Income => self.amount,
            TransactionKind::Expense => -self.amount,
        }
    }
    
    pub fn transaction_info(&self) -> String {
        format!("ID: {}, Amount: {}, Kind: {:?}, Note: {}", self.id, self.amount, self.kind, self.note)
    }

}

}