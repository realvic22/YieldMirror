#![no_std]
use soroban_sdk::{contract, contractimpl, contracterror, symbol_short, Address, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    NotInitialized = 1,
    AlreadyInitialized = 2,
    Unauthorized = 3,
    InvalidAmount = 4,
    InsufficientMargin = 5,
    PositionNotFound = 6,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Position {
    pub id: u32,
    pub owner: Address,
    pub strategy_id: u32,
    pub collateral: i128,
    pub leverage: u32,
    pub entry_yield: i128,
}

#[contract]
pub struct SyntheticPoolContract;

#[contractimpl]
impl SyntheticPoolContract {
    pub fn initialize(env: Env, admin: Address) -> Result<(), Error> {
        if env.storage().instance().has(&symbol_short!("admin")) {
            return Err(Error::AlreadyInitialized);
        }
        admin.require_auth();
        env.storage().instance().set(&symbol_short!("admin"), &admin);
        env.storage().instance().set(&symbol_short!("count"), &0u32);
        env.events().publish((symbol_short!("init"),), admin);
        Ok(())
    }

    pub fn open_position(
        env: Env,
        owner: Address,
        strategy_id: u32,
        collateral: i128,
        leverage: u32,
    ) -> Result<u32, Error> {
        owner.require_auth();

        if collateral <= 0 {
            return Err(Error::InvalidAmount);
        }
        if leverage < 1 || leverage > 10 {
            return Err(Error::InvalidAmount);
        }

        let mut count: u32 = env.storage().instance().get(&symbol_short!("count")).unwrap_or(0);
        count += 1;

        let position = Position {
            id: count,
            owner: owner.clone(),
            strategy_id,
            collateral,
            leverage,
            entry_yield: 0,
        };

        env.storage().persistent().set(&count, &position);
        env.storage().instance().set(&symbol_short!("count"), &count);

        env.events().publish((symbol_short!("open"), owner), count);
        Ok(count)
    }

    pub fn close_position(env: Env, owner: Address, position_id: u32) -> Result<i128, Error> {
        owner.require_auth();

        let position: Position = env.storage().persistent().get(&position_id).ok_or(Error::PositionNotFound)?;

        if position.owner != owner {
            return Err(Error::Unauthorized);
        }

        let payout = position.collateral;
        env.storage().persistent().remove(&position_id);

        env.events().publish((symbol_short!("close"), owner), position_id);
        Ok(payout)
    }

    pub fn get_position(env: Env, position_id: u32) -> Result<Position, Error> {
        env.storage().persistent().get(&position_id).ok_or(Error::PositionNotFound)
    }
}

mod test;
