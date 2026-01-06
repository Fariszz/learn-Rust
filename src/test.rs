
#[cfg(test)]
mod tests {

    use crate::transaction::transaction::Transaction;
    use crate::transaction::transaction::TransactionKind;
    
    use super::*;

    #[test]
    fn test_validate_amount() {
        let tx = Transaction::new(
            1,
            100,
            TransactionKind::Income,
            "Salary".into(),
        );

        assert!(tx.is_ok());
    }

    #[test]
    fn test_invalid_amount() {
        let tx = Transaction::new(
            2,  
            -250,
            TransactionKind::Expense,
            "Groceries".into(),
        );

        assert!(tx.is_err());
    }

    #[test]
    fn test_zero_amount() {
                let tx = Transaction::new(
            1,  
            0,
            TransactionKind::Expense,
            "Groceries".into(),
        );

        assert!(tx.is_ok());
    }

}