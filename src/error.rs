use cosmwasm_std::StdError;
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    #[error("{0}")]
    Std(#[from] StdError),

    #[error("Unauthorized")]
    Unauthorized {},

    #[error("Insufficient balance")]
    InsufficientBalance {},

    #[error("Insufficient allowance")]
    InsufficientAllowance {},

    #[error("Exceeds maximum supply")]
    ExceedsMaxSupply {},

    #[error("Invalid amount")]
    InvalidAmount {},

    #[error("Invalid recipient")]
    InvalidRecipient {},

    #[error("Invalid spender")]
    InvalidSpender {},

    #[error("Invalid owner")]
    InvalidOwner {},

    #[error("Invalid minter")]
    InvalidMinter {},

    #[error("Invalid NFT contract")]
    InvalidNftContract {},

    #[error("Invalid NFT kind")]
    InvalidNftKind {},

    #[error("NFT not found")]
    NftNotFound {},

    #[error("NFT not owned by sender")]
    NftNotOwnedBySender {},

    #[error("Exchange rate not found")]
    ExchangeRateNotFound {},

    #[error("Only blind box contract can instantiate")]
    OnlyBlindBoxCanInstantiate {},

    #[error("Only minter can mint")]
    OnlyMinterCanMint {},

    #[error("Only owner can update")]
    OnlyOwnerCanUpdate {},

    #[error("Contract is paused")]
    ContractPaused {},

    #[error("Invalid expiration")]
    InvalidExpiration {},

    #[error("Allowance expired")]
    AllowanceExpired {},

    #[error("Duplicate token ID")]
    DuplicateTokenId {},

    #[error("Batch size too large")]
    BatchSizeTooLarge {},

    #[error("Invalid batch exchange")]
    InvalidBatchExchange {},

    // 推荐系统错误
    #[error("Referral system disabled")]
    ReferralSystemDisabled {},

    #[error("Self referral not allowed")]
    SelfReferral {},

    #[error("Already referred")]
    AlreadyReferred {},

    #[error("Insufficient balance for referral")]
    InsufficientBalanceForReferral {},

    #[error("Insufficient transaction history")]
    InsufficientTransactionHistory {},

    #[error("Suspicious transaction pattern")]
    SuspiciousPattern {},

    #[error("No transaction history")]
    NoTransactionHistory {},

    #[error("Max referrals exceeded")]
    MaxReferralsExceeded {},

    #[error("Too many transactions")]
    TooManyTransactions {},

    #[error("Circular referral detected")]
    CircularReferral {},

    #[error("Referral cooldown active")]
    ReferralCooldown {},

    #[error("Referee cooldown active")]
    RefereeCooldown {},

    #[error("Daily referral limit exceeded")]
    DailyReferralLimitExceeded {},
}

impl ContractError {
    pub fn unauthorized() -> Self {
        ContractError::Unauthorized {}
    }

    pub fn insufficient_balance() -> Self {
        ContractError::InsufficientBalance {}
    }

    pub fn insufficient_allowance() -> Self {
        ContractError::InsufficientAllowance {}
    }

    pub fn exceeds_max_supply() -> Self {
        ContractError::ExceedsMaxSupply {}
    }

    pub fn invalid_amount() -> Self {
        ContractError::InvalidAmount {}
    }

    pub fn invalid_recipient() -> Self {
        ContractError::InvalidRecipient {}
    }

    pub fn invalid_spender() -> Self {
        ContractError::InvalidSpender {}
    }

    pub fn invalid_owner() -> Self {
        ContractError::InvalidOwner {}
    }

    pub fn invalid_minter() -> Self {
        ContractError::InvalidMinter {}
    }

    pub fn invalid_nft_contract() -> Self {
        ContractError::InvalidNftContract {}
    }

    pub fn invalid_nft_kind() -> Self {
        ContractError::InvalidNftKind {}
    }

    pub fn nft_not_found() -> Self {
        ContractError::NftNotFound {}
    }

    pub fn nft_not_owned_by_sender() -> Self {
        ContractError::NftNotOwnedBySender {}
    }

    pub fn exchange_rate_not_found() -> Self {
        ContractError::ExchangeRateNotFound {}
    }

    pub fn only_blind_box_can_instantiate() -> Self {
        ContractError::OnlyBlindBoxCanInstantiate {}
    }

    pub fn only_minter_can_mint() -> Self {
        ContractError::OnlyMinterCanMint {}
    }

    pub fn only_owner_can_update() -> Self {
        ContractError::OnlyOwnerCanUpdate {}
    }

    pub fn contract_paused() -> Self {
        ContractError::ContractPaused {}
    }

    pub fn invalid_expiration() -> Self {
        ContractError::InvalidExpiration {}
    }

    pub fn allowance_expired() -> Self {
        ContractError::AllowanceExpired {}
    }

    pub fn duplicate_token_id() -> Self {
        ContractError::DuplicateTokenId {}
    }

    pub fn batch_size_too_large() -> Self {
        ContractError::BatchSizeTooLarge {}
    }

    pub fn invalid_batch_exchange() -> Self {
        ContractError::InvalidBatchExchange {}
    }

    // 推荐系统错误方法
    pub fn referral_system_disabled() -> Self {
        ContractError::ReferralSystemDisabled {}
    }

    pub fn self_referral() -> Self {
        ContractError::SelfReferral {}
    }

    pub fn already_referred() -> Self {
        ContractError::AlreadyReferred {}
    }

    pub fn insufficient_balance_for_referral() -> Self {
        ContractError::InsufficientBalanceForReferral {}
    }

    pub fn insufficient_transaction_history() -> Self {
        ContractError::InsufficientTransactionHistory {}
    }

    pub fn suspicious_pattern() -> Self {
        ContractError::SuspiciousPattern {}
    }

    pub fn no_transaction_history() -> Self {
        ContractError::NoTransactionHistory {}
    }

    pub fn max_referrals_exceeded() -> Self {
        ContractError::MaxReferralsExceeded {}
    }

    pub fn too_many_transactions() -> Self {
        ContractError::TooManyTransactions {}
    }

    pub fn circular_referral() -> Self {
        ContractError::CircularReferral {}
    }

    pub fn referral_cooldown() -> Self {
        ContractError::ReferralCooldown {}
    }

    pub fn referee_cooldown() -> Self {
        ContractError::RefereeCooldown {}
    }

    pub fn daily_referral_limit_exceeded() -> Self {
        ContractError::DailyReferralLimitExceeded {}
    }
}
