# In-memory savings account

The [SavingsSession contract](../tool-protocol/CONDITIONS.md#savingssession) runs in tests/savings.rs::accounts.

- TestSavings::new enables counting with either display setting → tests/savings.rs::accounts
- Each new account starts with empty credit and answer histories → tests/savings.rs::accounts
- TestSavings::default starts with counting and display disabled → tests/savings.rs::request_history
- The request history includes empty batches and preserves repeated requests in order → tests/savings.rs::request_history
