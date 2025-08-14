#![allow(unused)]

pub mod json;

pub mod agenda {
    use std::collections::BTreeMap;
    use std::error::Error;
    use std::fmt::Debug;
    use std::fs::File;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    enum AgendaCommand {
        Add {
            description: String,
        },
        Update {
            task_id: u32,
            updated_description: String,
        },
        Delete(u32),
        MarkInProgress(u32),
        MarkDone(u32),
        List(Option<String>),
    }
    enum TaskStatus {
        Done,
        ToDo,
        InProgress,
    }

    impl TaskStatus {
        pub(crate) fn as_str(&self) -> &str {
            match self {
                TaskStatus::Done => "done",
                TaskStatus::ToDo => "todo",
                TaskStatus::InProgress => "in-progress",
            }
        }
    }

    impl From<&str> for TaskStatus {
        fn from(value: &str) -> Self {
            match value {
                "done" => TaskStatus::Done,
                "todo" => TaskStatus::ToDo,
                "in-progress" => TaskStatus::InProgress,
                _ => panic!("Error parsing status!"),
            }
        }
    }
    pub struct Task {
        pub id: u32,
        pub description: String,
        pub status: TaskStatus,
        pub created_at: SystemTime,
        pub updated_at: SystemTime,
    }

    impl Task {
        pub fn created_at_as_unix(&self) -> u64 {
            self.created_at
                .duration_since(UNIX_EPOCH)
                .expect("Time went backwards!!")
                .as_secs()
        }

        pub fn updated_at_as_unix(&self) -> u64 {
            self.updated_at
                .duration_since(UNIX_EPOCH)
                .expect("Time went backwards!!")
                .as_secs()
        }
    }

    #[derive(Debug)]
    pub enum TaskParseError {
        MissingField(&'static str),
        InvalidStatus(String),
        ParseIntError(std::num::ParseIntError),
    }

    impl std::fmt::Display for TaskParseError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                TaskParseError::MissingField(field) => {
                    write!(f, "Missing required field '{}'", field)
                }
                TaskParseError::InvalidStatus(s) => write!(f, "Invalid status '{}'", s),
                TaskParseError::ParseIntError(e) => write!(f, "Parse error: {}", e),
            }
        }
    }

    impl Error for TaskParseError {}
    // {"id":"1","description":"Hello, World!","status":"in-progress","created_at":"231231279","updated_at":"4029384"}
    // iterate over string, find ", from there save all characters as a string until next"

    impl AgendaCommand {
        fn call(&self) -> Result<(), Box<dyn Error>> {
            match self {
                AgendaCommand::Add { description } => add(description),
                AgendaCommand::Update {
                    task_id,
                    updated_description,
                } => update(task_id, updated_description),
                AgendaCommand::Delete(task_id) => delete(task_id),
                AgendaCommand::MarkInProgress(task_id) => mark_in_progress(task_id),
                AgendaCommand::MarkDone(task_id) => mark_done(task_id),
                AgendaCommand::List(argument) => list(argument),
            }
        }
        pub fn build(args: Vec<String>) -> Result<Self, Box<dyn Error>> {
            match args[1].to_lowercase().as_str() {
                "add" => {
                    if args.len() > 2 {
                        Ok(AgendaCommand::Add {
                            description: args[2].clone(),
                        })
                    } else {
                        println!("Please specify a description for the task.");
                        std::process::exit(1);
                    }
                }
                "update" => {
                    if args.len() == 4 {
                        let task_id: u32 = args[2].parse()?;

                        Ok(AgendaCommand::Update {
                            task_id,
                            updated_description: args[3].clone(),
                        })
                    } else {
                        println!("Please specify a description for the task update.");
                        std::process::exit(1);
                    }
                }

                "delete" => {
                    if args.len() == 3 {
                        let task_id: u32 = args[2].parse()?;
                        Ok(AgendaCommand::Delete(task_id))
                    } else {
                        println!("Please specify a task id for this operation.");
                        std::process::exit(1);
                    }
                }
                "mark-in-progress" => {
                    if args.len() == 3 {
                        let task_id: u32 = args[2].parse()?;
                        Ok(AgendaCommand::MarkInProgress(task_id))
                    } else {
                        println!("Please specify a task id for this operation.");
                        std::process::exit(1);
                    }
                }
                "mark-done" => {
                    if args.len() == 3 {
                        let task_id: u32 = args[2].parse()?;
                        Ok(AgendaCommand::MarkDone(task_id))
                    } else {
                        println!("Please specify a task id for this operation.");
                        std::process::exit(1);
                    }
                }
                "list" => {
                    if args.len() == 3 {
                        Ok(AgendaCommand::List(Some(args[2].clone())))
                    } else {
                        Ok(AgendaCommand::List(None))
                    }
                }
                _ => {
                    println!("Error! No valid command.");
                    std::process::exit(1);
                }
            }
        }
    }
    pub fn run(args: Vec<String>) -> Result<(), Box<dyn Error>> {
        AgendaCommand::build(args)?.call()
    }

    fn list(argument: &Option<String>) -> Result<(), Box<dyn Error>> {
        match argument {
            Some(argument) => todo!("tried to list tasks with filter {argument}"),
            None => todo!("tried to list task without a filter"),
        }
    }

    fn mark_done(task_id: &u32) -> Result<(), Box<dyn Error>> {
        todo!("tried to mark as done task {task_id}")
    }

    fn mark_in_progress(task_id: &u32) -> Result<(), Box<dyn Error>> {
        todo!("tried to mark in progress task {task_id}")
    }

    fn delete(task_id: &u32) -> Result<(), Box<dyn Error>> {
        todo!("tried to delete task {task_id}")
    }

    fn update(task_id: &u32, description_to_change: &String) -> Result<(), Box<dyn Error>> {
        todo!(
            "tried to update task {task_id} with the following description: {description_to_change}"
        )
    }

    pub(crate) fn add(description: &String) -> Result<(), Box<dyn Error>> {
        // get list of tasks
        // create new task with a free id
        // add task to tasklist
        todo!()
    }

    fn get_task_map() -> Result<BTreeMap<u32, Task>, Box<dyn Error>> {
        let mut result = BTreeMap::new();

        let mut file: File =
            File::open("tasks.json").unwrap_or_else(|e| File::create("task.json").unwrap());

        let json = crate::json::read_stringified_json_objects_from_file(&file)?;

        for object in json {
            let key_values = crate::json::parse_simple_json_object(&object)?;

            let key: u32 = key_values
                .get("id")
                .ok_or(TaskParseError::MissingField("id"))?
                .parse()?;

            let description: String = key_values
                .get("description")
                .ok_or(TaskParseError::MissingField("description"))?
                .clone();

            let status_str = key_values
                .get("status")
                .ok_or(TaskParseError::MissingField("status"))?;

            let status = TaskStatus::from(status_str.as_str());

            let created_at = SystemTime::UNIX_EPOCH
                .checked_add(Duration::from_secs(
                    key_values
                        .get("created_at")
                        .ok_or(TaskParseError::MissingField("created_at"))?
                        .parse()?,
                ))
                .ok_or(TaskParseError::InvalidStatus("created_at overflow".into()))?;

            let updated_at = SystemTime::UNIX_EPOCH
                .checked_add(Duration::from_secs(
                    key_values
                        .get("updated_at")
                        .ok_or(TaskParseError::MissingField("updated_at"))?
                        .parse()?,
                ))
                .ok_or(TaskParseError::InvalidStatus("updated_at overflow".into()))?;

            let task = Task {
                id: key,
                description,
                status,
                created_at,
                updated_at,
            };

            result.insert(key, task);
        }

        Ok(result)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::agenda::add;
    use std::error::Error;

    #[test]
    fn test_add() -> Result<(), Box<dyn Error>> {
        let description: String = String::from("Let this be a test task!");

        add(&description)
    }
}
