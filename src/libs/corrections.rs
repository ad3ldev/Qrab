#[derive(Debug, PartialEq, Eq, Hash)]
pub enum ErrorCorrectionLevels {
    Low,      // Recovers 7% of data``
    Medium,   // Recovers 15% of data
    Quartile, // Recovers 25% of data
    High,     // Recovers 30% of data
}
