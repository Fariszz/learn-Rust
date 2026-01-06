pub mod amount_transaction {
    /// Validate that an amount is a finite number and non-negative.
    pub fn validate_amount(amount: i64) -> bool {
        amount >= 0
    }
}
