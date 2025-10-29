#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, log, Env, Address, Vec, symbol_short, Symbol};

// Structure to track airdrop statistics
#[contracttype]
#[derive(Clone)]
pub struct AirdropStats {
    pub total_airdrops: u64,stellar contract deploy `
  --wasm target/wasm32v1-none/release/hello_world.wasm `
  --source-account alice `
  --network testnet `
  --alias hello_world
    pub total_recipients: u64,
    pub total_amount_distributed: i128,
}

// Structure to store airdrop campaign details
#[contracttype]
#[derive(Clone)]
pub struct AirdropCampaign {
    pub campaign_id: u64,
    pub admin: Address,
    pub token_address: Address,
    pub total_amount: i128,
    pub recipient_count: u64,
    pub timestamp: u64,
}

// Storage keys
const STATS: Symbol = symbol_short!("STATS");
const CAMPAIGN_COUNT: Symbol = symbol_short!("CAMP_CNT");

#[contracttype]
pub enum CampaignBook {
    Campaign(u64)
}

#[contract]
pub struct TokenAirdropContract;

#[contractimpl]
impl TokenAirdropContract {
    
    /// Distribute tokens to multiple recipients in a single transaction
    /// admin: Address of the token distributor
    /// token: Address of the token contract
    /// recipients: Vector of recipient addresses
    /// amounts: Vector of amounts corresponding to each recipient
    pub fn airdrop_tokens(
        env: Env,
        admin: Address,
        token: Address,
        recipients: Vec<Address>,
        amounts: Vec<i128>,
    ) -> u64 {
        // Authenticate the admin
        admin.require_auth();
        
        // Validate that recipients and amounts have the same length
        if recipients.len() != amounts.len() {
            log!(&env, "Recipients and amounts length mismatch");
            panic!("Recipients and amounts must have the same length");
        }
        
        let recipient_count = recipients.len();
        if recipient_count == 0 {
            log!(&env, "No recipients provided");
            panic!("At least one recipient required");
        }
        
        // Calculate total amount to be distributed
        let mut total_amount: i128 = 0;
        for i in 0..amounts.len() {
            let amount = amounts.get(i).unwrap();
            if amount <= 0 {
                panic!("All amounts must be positive");
            }
            total_amount += amount;
        }
        
        // In a real implementation, you would transfer tokens here
        // Example: token_client.transfer(&admin, &recipient, &amount);
        log!(&env, "Airdropping {} tokens to {} recipients", total_amount, recipient_count);
        
        // Record the campaign
        let mut campaign_count: u64 = env.storage().instance().get(&CAMPAIGN_COUNT).unwrap_or(0);
        campaign_count += 1;
        
        let timestamp = env.ledger().timestamp();
        
        let campaign = AirdropCampaign {
            campaign_id: campaign_count,
            admin: admin.clone(),
            token_address: token,
            total_amount,
            recipient_count: recipient_count as u64,
            timestamp,
        };
        
        // Update statistics
        let mut stats = Self::get_stats(env.clone());
        stats.total_airdrops += 1;
        stats.total_recipients += recipient_count as u64;
        stats.total_amount_distributed += total_amount;
        
        // Store data
        env.storage().instance().set(&CampaignBook::Campaign(campaign_count), &campaign);
        env.storage().instance().set(&STATS, &stats);
        env.storage().instance().set(&CAMPAIGN_COUNT, &campaign_count);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Airdrop campaign {} completed successfully", campaign_count);
        campaign_count
    }
    
    /// Get overall airdrop statistics
    pub fn get_stats(env: Env) -> AirdropStats {
        env.storage().instance().get(&STATS).unwrap_or(AirdropStats {
            total_airdrops: 0,
            total_recipients: 0,
            total_amount_distributed: 0,
        })
    }
    
    /// Get details of a specific airdrop campaign
    pub fn get_campaign(env: Env, campaign_id: u64) -> AirdropCampaign {
        let key = CampaignBook::Campaign(campaign_id);
        
        env.storage().instance().get(&key).unwrap_or_else(|| {
            log!(&env, "Campaign {} not found", campaign_id);
            panic!("Campaign not found");
        })
    }
    
    /// Get the total number of airdrop campaigns
    pub fn get_campaign_count(env: Env) -> u64 {
        env.storage().instance().get(&CAMPAIGN_COUNT).unwrap_or(0)
    }
}
