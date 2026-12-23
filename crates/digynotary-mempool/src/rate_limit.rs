//! Dynamic account and IP rate limiting.

use alloc::collections::BTreeMap;
use alloy_primitives::Address;
use core::net::IpAddr;

/// Dynamic rate-limit configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimitConfig {
    /// Base account limit before congestion adjustment.
    pub base_account_limit: u64,
    /// Base IP limit before congestion adjustment.
    pub base_ip_limit: u64,
    /// Minimum effective limit.
    pub minimum_limit: u64,
    /// Window length in milliseconds.
    pub window_ms: u64,
}

/// Rate-limit errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateLimitError {
    /// A configuration value cannot produce a valid limiter.
    InvalidConfig,
    /// Congestion is outside the 0..=10,000 basis-point range.
    InvalidCongestion,
    /// The account limit was reached.
    AccountLimitExceeded,
    /// The IP limit was reached.
    IpLimitExceeded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Counter {
    window_id: u64,
    count: u64,
}

/// Stateful dynamic limiter keyed by account and IP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicRateLimiter {
    config: RateLimitConfig,
    account_counters: BTreeMap<Address, Counter>,
    ip_counters: BTreeMap<IpAddr, Counter>,
}

impl DynamicRateLimiter {
    /// Creates a limiter from a validated configuration.
    pub fn new(config: RateLimitConfig) -> Result<Self, RateLimitError> {
        if config.base_account_limit == 0
            || config.base_ip_limit == 0
            || config.minimum_limit == 0
            || config.minimum_limit > config.base_account_limit
            || config.minimum_limit > config.base_ip_limit
            || config.window_ms == 0
        {
            return Err(RateLimitError::InvalidConfig);
        }

        Ok(Self {
            config,
            account_counters: BTreeMap::new(),
            ip_counters: BTreeMap::new(),
        })
    }

    /// Returns the effective limit for a base limit and congestion in basis points.
    pub fn effective_limit(
        &self,
        base_limit: u64,
        congestion_bps: u16,
    ) -> Result<u64, RateLimitError> {
        if congestion_bps > 10_000 {
            return Err(RateLimitError::InvalidCongestion);
        }

        let adjusted =
            u128::from(base_limit).saturating_mul(u128::from(10_000 - congestion_bps)) / 10_000;
        Ok(u64::try_from(adjusted)
            .unwrap_or(u64::MAX)
            .max(self.config.minimum_limit))
    }

    /// Checks account/IP limits and records one accepted transaction.
    pub fn check_and_record(
        &mut self,
        account: Address,
        ip: IpAddr,
        now_ms: u64,
        congestion_bps: u16,
    ) -> Result<(), RateLimitError> {
        let account_limit = self.effective_limit(self.config.base_account_limit, congestion_bps)?;
        let ip_limit = self.effective_limit(self.config.base_ip_limit, congestion_bps)?;
        let window_id = now_ms / self.config.window_ms;

        let account_count = current_counter(&mut self.account_counters, account, window_id).count;
        let ip_count = current_counter(&mut self.ip_counters, ip, window_id).count;

        if account_count >= account_limit {
            return Err(RateLimitError::AccountLimitExceeded);
        }
        if ip_count >= ip_limit {
            return Err(RateLimitError::IpLimitExceeded);
        }

        current_counter(&mut self.account_counters, account, window_id).count += 1;
        current_counter(&mut self.ip_counters, ip, window_id).count += 1;
        Ok(())
    }
}

fn current_counter<K: Ord + Copy>(
    counters: &mut BTreeMap<K, Counter>,
    key: K,
    window_id: u64,
) -> &mut Counter {
    let counter = counters.entry(key).or_insert(Counter {
        window_id,
        count: 0,
    });
    if counter.window_id != window_id {
        *counter = Counter {
            window_id,
            count: 0,
        };
    }
    counter
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy_primitives::Address;
    use core::net::{IpAddr, Ipv4Addr};

    fn limiter() -> DynamicRateLimiter {
        DynamicRateLimiter::new(RateLimitConfig {
            base_account_limit: 10,
            base_ip_limit: 10,
            minimum_limit: 1,
            window_ms: 1_000,
        })
        .unwrap()
    }

    #[test]
    fn congestion_dynamically_reduces_account_limit() {
        let mut limiter = limiter();
        let account = Address::repeat_byte(1);
        let ip = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1));

        for _ in 0..5 {
            limiter.check_and_record(account, ip, 0, 5_000).unwrap();
        }
        assert_eq!(
            limiter.check_and_record(account, ip, 1, 5_000),
            Err(RateLimitError::AccountLimitExceeded)
        );
    }

    #[test]
    fn ip_limit_and_window_reset_are_enforced() {
        let mut limiter = limiter();
        let ip = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1));

        for index in 0..10 {
            limiter
                .check_and_record(Address::repeat_byte(index as u8 + 1), ip, 0, 0)
                .unwrap();
        }
        assert_eq!(
            limiter.check_and_record(Address::repeat_byte(20), ip, 1, 0),
            Err(RateLimitError::IpLimitExceeded)
        );

        limiter
            .check_and_record(Address::repeat_byte(20), ip, 1_000, 0)
            .unwrap();
    }
}
