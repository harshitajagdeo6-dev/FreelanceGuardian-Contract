#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, log, symbol_short, Address, Env, String, Symbol,
};

// Structure to store project agreement details
#[contracttype]
#[derive(Clone)]
pub struct Agreement {
    pub project_id: u64,
    pub client: Address,
    pub freelancer: Address,
    pub total_amount: i128,
    pub amount_paid: i128,
    pub description: String,
    pub is_completed: bool,
    pub created_at: u64,
}

// Structure to store milestone information
#[contracttype]
#[derive(Clone)]
pub struct Milestone {
    pub milestone_id: u64,
    pub project_id: u64,
    pub description: String,
    pub amount: i128,
    pub is_approved: bool,
    pub is_paid: bool,
    pub submitted_at: u64,
}

// Mapping project_id to Agreement
#[contracttype]
pub enum ProjectBook {
    Project(u64),
}

// Mapping milestone_id to Milestone
#[contracttype]
pub enum MilestoneBook {
    Milestone(u64),
}

// Counter for unique project IDs
const PROJECT_COUNT: Symbol = symbol_short!("PROJ_CNT");

// Counter for unique milestone IDs
const MILESTONE_COUNT: Symbol = symbol_short!("MILE_CNT");

#[contract]
pub struct FreelanceGuardianContract;

#[contractimpl]
impl FreelanceGuardianContract {
    // Function to create a new project agreement between client and freelancer
    pub fn create_agreement(
        env: Env,
        client: Address,
        freelancer: Address,
        total_amount: i128,
        description: String,
    ) -> u64 {
        // Verify client authorization
        client.require_auth();

        // Get and increment project counter
        let mut project_count: u64 = env.storage().instance().get(&PROJECT_COUNT).unwrap_or(0);
        project_count += 1;

        // Get current timestamp
        let time = env.ledger().timestamp();

        // Create new agreement
        let agreement = Agreement {
            project_id: project_count,
            client: client.clone(),
            freelancer: freelancer.clone(),
            total_amount,
            amount_paid: 0,
            description,
            is_completed: false,
            created_at: time,
        };

        // Store the agreement
        env.storage()
            .instance()
            .set(&ProjectBook::Project(project_count), &agreement);

        // Update project counter
        env.storage().instance().set(&PROJECT_COUNT, &project_count);

        env.storage().instance().extend_ttl(10000, 10000);

        log!(&env, "Agreement created with Project-ID: {}", project_count);

        return project_count;
    }

    // Function for freelancer to submit a milestone for approval
    pub fn submit_milestone(
        env: Env,
        freelancer: Address,
        project_id: u64,
        description: String,
        amount: i128,
    ) -> u64 {
        // Verify freelancer authorization
        freelancer.require_auth();

        // Get the agreement
        let agreement = Self::view_agreement(env.clone(), project_id);

        // Verify the caller is the freelancer for this project
        if agreement.freelancer != freelancer {
            log!(&env, "Only assigned freelancer can submit milestones");
            panic!("Unauthorized freelancer");
        }

        // Verify project is not completed
        if agreement.is_completed {
            log!(&env, "Project already completed");
            panic!("Project completed");
        }

        // Verify milestone amount doesn't exceed remaining balance
        let remaining = agreement.total_amount - agreement.amount_paid;
        if amount > remaining {
            log!(&env, "Milestone amount exceeds remaining project budget");
            panic!("Amount exceeds budget");
        }

        // Get and increment milestone counter
        let mut milestone_count: u64 = env.storage().instance().get(&MILESTONE_COUNT).unwrap_or(0);
        milestone_count += 1;

        // Get current timestamp
        let time = env.ledger().timestamp();

        // Create new milestone
        let milestone = Milestone {
            milestone_id: milestone_count,
            project_id,
            description,
            amount,
            is_approved: false,
            is_paid: false,
            submitted_at: time,
        };

        // Store the milestone
        env.storage()
            .instance()
            .set(&MilestoneBook::Milestone(milestone_count), &milestone);

        // Update milestone counter
        env.storage()
            .instance()
            .set(&MILESTONE_COUNT, &milestone_count);

        env.storage().instance().extend_ttl(10000, 10000);

        log!(&env, "Milestone submitted with ID: {}", milestone_count);

        return milestone_count;
    }

    // Function for client to approve and pay a milestone
    pub fn approve_and_pay_milestone(env: Env, client: Address, milestone_id: u64) {
        // Verify client authorization
        client.require_auth();

        // Get the milestone
        let mut milestone = Self::view_milestone(env.clone(), milestone_id);

        // Verify milestone exists
        if milestone.milestone_id == 0 {
            panic!("Milestone not found");
        }

        // Get the agreement
        let mut agreement = Self::view_agreement(env.clone(), milestone.project_id);

        // Verify the caller is the client for this project
        if agreement.client != client {
            log!(&env, "Only project client can approve milestones");
            panic!("Unauthorized client");
        }

        // Verify milestone is not already paid
        if milestone.is_paid {
            log!(&env, "Milestone already paid");
            panic!("Already paid");
        }

        // Approve and mark milestone as paid
        milestone.is_approved = true;
        milestone.is_paid = true;

        // Update agreement paid amount
        agreement.amount_paid += milestone.amount;

        // Check if project is fully paid
        if agreement.amount_paid >= agreement.total_amount {
            agreement.is_completed = true;
        }

        // Store updated milestone
        env.storage()
            .instance()
            .set(&MilestoneBook::Milestone(milestone_id), &milestone);

        // Store updated agreement
        env.storage()
            .instance()
            .set(&ProjectBook::Project(agreement.project_id), &agreement);

        env.storage().instance().extend_ttl(10000, 10000);

        log!(
            &env,
            "Milestone-ID: {} approved and paid. Amount: {}",
            milestone_id,
            milestone.amount
        );
    }

    // Function to view agreement details
    pub fn view_agreement(env: Env, project_id: u64) -> Agreement {
        let key = ProjectBook::Project(project_id);

        env.storage().instance().get(&key).unwrap_or(Agreement {
            project_id: 0,
            client: Address::from_string(&String::from_str(
                &env,
                "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
            )),
            freelancer: Address::from_string(&String::from_str(
                &env,
                "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
            )),
            total_amount: 0,
            amount_paid: 0,
            description: String::from_str(&env, "Not_Found"),
            is_completed: false,
            created_at: 0,
        })
    }

    // Function to view milestone details
    pub fn view_milestone(env: Env, milestone_id: u64) -> Milestone {
        let key = MilestoneBook::Milestone(milestone_id);

        env.storage().instance().get(&key).unwrap_or(Milestone {
            milestone_id: 0,
            project_id: 0,
            description: String::from_str(&env, "Not_Found"),
            amount: 0,
            is_approved: false,
            is_paid: false,
            submitted_at: 0,
        })
    }
}
