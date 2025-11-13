#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, String, symbol_short, Symbol};

// Structure to store membership details
#[contracttype]
#[derive(Clone)]
pub struct Membership {
    pub member_id: u64,
    pub member_address: Address,
    pub membership_type: String,
    pub issue_date: u64,
    pub expiry_date: u64,
    pub is_active: bool,
}

// Mapping member address to membership
#[contracttype]
pub enum MembershipBook {
    Member(Address)
}

// Counter for total memberships issued
const MEMBERSHIP_COUNT: Symbol = symbol_short!("M_COUNT");

// Admin address
const ADMIN: Symbol = symbol_short!("ADMIN");

#[contract]
pub struct VacationClubContract;

#[contractimpl]
impl VacationClubContract {

    // Initialize contract with admin address
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&ADMIN) {
            log!(&env, "Contract already initialized");
            panic!("Contract already initialized");
        }
        
        env.storage().instance().set(&ADMIN, &admin);
        env.storage().instance().set(&MEMBERSHIP_COUNT, &0u64);
        env.storage().instance().extend_ttl(10000, 10000);
        
        log!(&env, "Vacation Club Contract Initialized");
    }

    // Issue a new membership token to a member
    pub fn issue_membership(
        env: Env, 
        admin: Address,
        member: Address, 
        membership_type: String,
        validity_days: u64
    ) -> u64 {
        admin.require_auth();
        let stored_admin: Address = env.storage().instance().get(&ADMIN).unwrap();
        
        if admin != stored_admin {
            log!(&env, "Unauthorized: Only admin can issue memberships");
            panic!("Unauthorized access");
        }

        let existing = Self::view_membership(env.clone(), member.clone());
        if existing.is_active {
            log!(&env, "Member already has an active membership");
            panic!("Active membership already exists");
        }

        let mut count: u64 = env.storage().instance().get(&MEMBERSHIP_COUNT).unwrap_or(0);
        count += 1;

        let issue_time = env.ledger().timestamp();
        let expiry_time = issue_time + (validity_days * 86400);

        let new_membership = Membership {
            member_id: count,
            member_address: member.clone(),
            membership_type: membership_type.clone(),
            issue_date: issue_time,
            expiry_date: expiry_time,
            is_active: true,
        };

        env.storage().instance().set(&MembershipBook::Member(member.clone()), &new_membership);
        env.storage().instance().set(&MEMBERSHIP_COUNT, &count);
        env.storage().instance().extend_ttl(10000, 10000);

        log!(&env, "Membership issued - ID: {}, Type: {}", count, membership_type);
        
        count
    }

    // Revoke/deactivate a membership
    pub fn revoke_membership(env: Env, admin: Address, member: Address) {
        admin.require_auth();
        let stored_admin: Address = env.storage().instance().get(&ADMIN).unwrap();
        
        if admin != stored_admin {
            log!(&env, "Unauthorized: Only admin can revoke memberships");
            panic!("Unauthorized access");
        }

        let mut membership = Self::view_membership(env.clone(), member.clone());
        
        if !membership.is_active {
            log!(&env, "Membership is already inactive");
            panic!("Membership already inactive");
        }

        membership.is_active = false;

        env.storage().instance().set(&MembershipBook::Member(member.clone()), &membership);
        env.storage().instance().extend_ttl(10000, 10000);

        log!(&env, "Membership revoked for Member ID: {}", membership.member_id);
    }

    // View membership details for a specific member
    pub fn view_membership(env: Env, member: Address) -> Membership {
        let key = MembershipBook::Member(member.clone());
        
        env.storage().instance().get(&key).unwrap_or(Membership {
            member_id: 0,
            member_address: member.clone(),
            membership_type: String::from_str(&env, "None"),
            issue_date: 0,
            expiry_date: 0,
            is_active: false,
        })
    }

    // Get total count of memberships issued
    pub fn get_total_memberships(env: Env) -> u64 {
        env.storage().instance().get(&MEMBERSHIP_COUNT).unwrap_or(0)
    }
}