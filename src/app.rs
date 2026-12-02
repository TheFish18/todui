use std::collections::HashMap;
use std::path::PathBuf;

use crate::{
    configuration::{get_cwd_db_file, get_db_file, Settings},
    task::Task,
    utils,
};

pub type Id = usize;

pub const CWD_GROUP_NAME: &str = "cwd";

pub struct App {
    pub tasks: HashMap<Id, Task>,
    pub settings: Settings,
    pub current_id: usize,
    pub cwd_db_file: Option<PathBuf>,
}

impl App {
    pub fn new(settings: Settings) -> App {
        let mut tasks: HashMap<Id, Task> = utils::load_tasks(get_db_file());
        let mut current_id = tasks.keys().max().copied().unwrap_or(0);

        let cwd_db_file = get_cwd_db_file();
        if let Some(path) = &cwd_db_file {
            if path.exists() {
                let cwd_tasks = utils::load_tasks(path.clone());
                for (_, mut task) in cwd_tasks {
                    current_id += 1;
                    task.id = Some(current_id);
                    task.group = Some(CWD_GROUP_NAME.to_string());
                    tasks.insert(current_id, task);
                }
            }
        }

        for task in tasks.values_mut() {
            task.normalize_priority();
        }

        App {
            tasks,
            settings,
            current_id,
            cwd_db_file,
        }
    }

    pub fn get_task(&self, id: Id) -> Option<&Task> {
        self.tasks.get(&id)
    }

    pub fn save_state(&mut self) {
        let Some(cwd_path) = self.cwd_db_file.clone() else {
            utils::save_tasks(get_db_file(), &self.tasks);
            return;
        };

        let mut main_tasks: HashMap<Id, &Task> = HashMap::new();
        let mut cwd_tasks: HashMap<Id, &Task> = HashMap::new();
        for (id, task) in &self.tasks {
            if task.group.as_deref() == Some(CWD_GROUP_NAME) {
                cwd_tasks.insert(*id, task);
            } else {
                main_tasks.insert(*id, task);
            }
        }

        utils::save_tasks(get_db_file(), &main_tasks);

        if !cwd_tasks.is_empty() || cwd_path.exists() {
            utils::save_tasks(cwd_path, &cwd_tasks);
        }
    }

    pub fn add_task(&mut self, mut t: Task) -> Id {
        let new_id = match t.id {
            Some(id) => {
                self.tasks.insert(id, t);
                self.save_state();
                id
            }
            None => {
                let new_id = self.get_next_id();
                t.id = Some(new_id);
                self.tasks.insert(new_id, t);
                new_id
            },
        };
        self.save_state();
        new_id
    }

    pub fn delete_task(&mut self, id: usize) -> Option<Id> {
        self.tasks.remove(&id)?;
        self.save_state();
        Some(id)
    }

    pub fn set_complete(&mut self, id: usize, complete: bool) -> Option<Id> {
        let new_task_id = if complete {
            let possible_new_task = self.tasks.get_mut(&id)?.set_complete();
            if let Some(possible_new_task) = possible_new_task {
                self.delete_task(id);
                self.add_task(possible_new_task)
            } else {
                id
            }
        } else {
            self.tasks.get_mut(&id)?.set_incomplete();
            id
        };

        self.save_state();
        Some(new_task_id)
    }

    pub fn set_priority(&mut self, id: usize, priority: Option<u8>) -> Option<Id> {
        self.tasks.get_mut(&id)?.set_priority(priority);
        self.save_state();
        Some(id)
    }

    pub fn toggle_complete_task(&mut self, id: usize) -> Option<Id> {
        let complete = self.tasks.get(&id)?.complete;
        self.set_complete(id, !complete)
    }

    fn get_next_id(&mut self) -> usize {
        self.current_id += 1;
        self.current_id
    }
}
