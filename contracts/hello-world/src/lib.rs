#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, String, Symbol, symbol_short, log};

#[contracttype]
#[derive(Clone)]
pub struct Task {
    pub task_id: u64,
    pub title: String,
    pub description: String,
    pub is_completed: bool,
    pub created_at: u64,
}

#[contracttype]
pub enum TaskBook {
    Task(u64)
}

const TASK_COUNTER: Symbol = symbol_short!("T_COUNT");

#[contract]
pub struct TaskManagerContract;

#[contractimpl]
impl TaskManagerContract {
    
    pub fn create_task(env: Env, title: String, description: String) -> u64 {
        let mut task_count: u64 = env.storage().instance().get(&TASK_COUNTER).unwrap_or(0);
        task_count += 1;
        
        let timestamp = env.ledger().timestamp();
        
        let new_task = Task {
            task_id: task_count,
            title,
            description,
            is_completed: false,
            created_at: timestamp,
        };
        
        env.storage().instance().set(&TaskBook::Task(task_count), &new_task);
        env.storage().instance().set(&TASK_COUNTER, &task_count);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Task Created with ID: {}", task_count);
        
        task_count
    }
    
    pub fn complete_task(env: Env, task_id: u64) {
        let mut task = Self::get_task(env.clone(), task_id);
        
        if task.task_id == 0 {
            log!(&env, "Task not found!");
            panic!("Task does not exist!");
        }
        
        if task.is_completed {
            log!(&env, "Task is already completed!");
            panic!("Task is already completed!");
        }
        
        task.is_completed = true;
        
        env.storage().instance().set(&TaskBook::Task(task_id), &task);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Task ID: {} marked as completed", task_id);
    }
    
    pub fn get_task(env: Env, task_id: u64) -> Task {
        let key = TaskBook::Task(task_id);
        
        env.storage().instance().get(&key).unwrap_or(Task {
            task_id: 0,
            title: String::from_str(&env, "Not Found"),
            description: String::from_str(&env, "Not Found"),
            is_completed: false,
            created_at: 0,
        })
    }
    
    pub fn get_task_count(env: Env) -> u64 {
        env.storage().instance().get(&TASK_COUNTER).unwrap_or(0)
    }
}