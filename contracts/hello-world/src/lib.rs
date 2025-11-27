#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, String, Vec};

#[contracttype]
#[derive(Clone)]
pub struct Watch {
    pub id: u64,
    pub owner: Address,
    pub path_hash: String,
}

#[contracttype]
#[derive(Clone)]
pub struct FileEvent {
    pub watch_id: u64,
    pub event_id: u64,
    pub event_type: String,
    pub filename_hash: String,
    pub timestamp: u64,
    pub reporter: Address,
}

#[contracttype]
pub enum WatchKey {
    Count,
    Watch(u64),
}

#[contracttype]
pub enum EventsKey {
    Events(u64),
}

#[contract]
pub struct FileWatchObserver;

#[contractimpl]
impl FileWatchObserver {
    pub fn register_watch(env: Env, owner: Address, path_hash: String) -> u64 {
        let mut count: u64 = env.storage().instance().get(&WatchKey::Count).unwrap_or(0);
        count = count.saturating_add(1);
        env.storage().instance().set(&WatchKey::Count, &count);

        let w = Watch { id: count, owner: owner.clone(), path_hash };
        env.storage().instance().set(&WatchKey::Watch(count), &w);
        env.storage().instance().set(&EventsKey::Events(count), &Vec::<FileEvent>::new(&env));
        count
    }

    pub fn report_event(env: Env, reporter: Address, watch_id: u64, event_type: String, filename_hash: String) -> u64 {
        let _w: Watch = env.storage().instance().get(&WatchKey::Watch(watch_id)).expect("watch not found");
        let mut events: Vec<FileEvent> = env.storage().instance().get(&EventsKey::Events(watch_id)).unwrap_or(Vec::new(&env));
        let event_id = (events.len() as u64).saturating_add(1);
        let ev = FileEvent {
            watch_id,
            event_id,
            event_type,
            filename_hash,
            timestamp: env.ledger().timestamp(),
            reporter: reporter.clone(),
        };
        events.push_back(ev);
        env.storage().instance().set(&EventsKey::Events(watch_id), &events);
        event_id
    }

    pub fn view_events(env: Env, watch_id: u64) -> Vec<FileEvent> {
        env.storage().instance().get(&EventsKey::Events(watch_id)).unwrap_or(Vec::new(&env))
    }
}
