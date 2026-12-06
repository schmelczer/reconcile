use thiserror::Error;

/// Error type for invalid diff operations
#[derive(Error, Debug, Clone, PartialEq)]
pub enum DiffError {
    /// The reconstructed text would exceed the configured UTF-8 byte limit.
    #[error("Diff output exceeds the limit of {limit} bytes")]
    OutputTooLarge {
        /// Maximum number of output bytes allowed by the caller.
        limit: usize,
    },

    /// The diff references a range that exceeds the original text length
    #[error(
        "Invalid diff: attempting to access {requested} characters starting at position \
         {position}, but original text only has {available} characters remaining"
    )]
    LengthExceedsOriginal {
        /// The position where the operation starts
        position: usize,
        /// The number of characters requested
        requested: usize,
        /// The number of characters available from the position
        available: usize,
    },

    /// A diff character count was too large to represent as usize
    #[error("Invalid diff: character count {value} cannot be represented as usize")]
    LengthOverflow {
        /// The absolute character count from the diff
        value: u64,
    },

    /// A character count was too large to represent as i64
    #[error("Integer overflow: value {value} cannot be represented as i64")]
    IntegerOverflow {
        /// The value that caused the overflow
        value: usize,
    },
}
