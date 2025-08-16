use crate::error::{AgendaError, TaskParseError};
use crate::json::Json;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::fs::File;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy)]
pub enum TaskStatus {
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

#[derive(Debug)]
pub struct Task {
    id: u32,
    description: String,
    status: TaskStatus,
    created_at: SystemTime,
    updated_at: SystemTime,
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

    pub fn new(id: u32, description: String) -> Self {
        Task {
            id,
            description,
            ..Task::default()
        }
    }

    pub fn id(&self) -> u32 {
        self.id
    }
    pub fn description(&self) -> &str {
        self.description.as_str()
    }

    pub fn status(&self) -> TaskStatus {
        self.status
    }
}

impl Default for Task {
    fn default() -> Self {
        let now = SystemTime::now();

        Task {
            id: 0,
            description: "This is a default task.".to_string(),
            status: TaskStatus::ToDo,
            created_at: now,
            updated_at: now,
        }
    }
}

impl TryFrom<Json> for Task {
    type Error = TaskParseError;

    fn try_from(value: Json) -> Result<Self, Self::Error> {
        let key: u32 = value
            .get("id")
            .ok_or(TaskParseError::MissingField("id"))?
            .parse()?;

        let description: String = value
            .get("description")
            .ok_or(TaskParseError::MissingField("description"))?
            .clone();

        let status_str = value
            .get("status")
            .ok_or(TaskParseError::MissingField("status"))?;

        let status = TaskStatus::from(status_str.as_str());

        let created_at = SystemTime::UNIX_EPOCH
            .checked_add(Duration::from_secs(
                value
                    .get("created_at")
                    .ok_or(TaskParseError::MissingField("created_at"))?
                    .parse()?,
            ))
            .ok_or(TaskParseError::InvalidStatus("created_at overflow".into()))?;

        let updated_at = SystemTime::UNIX_EPOCH
            .checked_add(Duration::from_secs(
                value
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

        Ok(task)
    }
}

pub(crate) fn write_task_map(task_map: BTreeMap<u32, Task>) -> Result<(), Box<dyn Error>> {
    fs::remove_file("tasks.json")?;

    let file: File = File::create("tasks.json")?;

    for task in task_map {}

    todo!();
    Ok(())
}

pub(crate) fn read_task_map() -> Result<BTreeMap<u32, Task>, Box<dyn Error>> {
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

pub(crate) fn find_valid_id_from(task_map: &BTreeMap<u32, Task>) -> Result<u32, AgendaError> {
    let mut result: u32 = 0;

    for i in 1..=u32::MAX {
        if (task_map.contains_key(&i)) {
            continue;
        }
        result = i;
        break;
    }

    match result {
        0 => Err(AgendaError::NoIdAvailable),
        _ => Ok(result),
    }
}
