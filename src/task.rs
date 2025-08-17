use crate::error::{AgendaError, TaskParseError};
use crate::json::{write_json_objects_to_file, Json};
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::fs::{File, OpenOptions};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq)]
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

#[derive(Debug, Clone, PartialEq)]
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
    pub fn change_status(&self, task_status: TaskStatus) -> Task {
        let now = rounded_now();
        Task {
            updated_at: now,
            status: task_status,
            ..self.clone()
        }
    }
    pub fn change_description(&self, new_description: String) -> Task {
        let now = rounded_now();
        Task {
            updated_at: now,
            description: new_description,
            ..self.clone()
        }
    }
}
fn rounded_now() -> SystemTime {
    let now = SystemTime::now();

    let seconds = now.duration_since(UNIX_EPOCH).unwrap().as_secs();
    let duration = Duration::from_secs(seconds);
    UNIX_EPOCH + duration
}
impl Default for Task {
    fn default() -> Self {
        let now_rounded_to_secs = rounded_now();

        Task {
            id: 0,
            description: "This is a default task.".to_string(),
            status: TaskStatus::ToDo,
            created_at: now_rounded_to_secs,
            updated_at: now_rounded_to_secs,
        }
    }
}
impl Display for Task {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "   Task (id {})   ", self.id());
        writeln!(f, "------------------");
        writeln!(f, "Description       : {}", self.description());
        writeln!(f, "Status            : {}", self.status());
        writeln!(f, "Created (SSE)     : {}", self.created_at_as_unix());
        writeln!(f, "Last Updated (SSE): {}", self.created_at_as_unix());

        Ok(())
    }
}

impl Display for TaskStatus {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskStatus::Done => write!(f, "done"),
            TaskStatus::ToDo => write!(f, "to-do"),
            TaskStatus::InProgress => write!(f, "in-progress"),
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
    let mut file: File = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open("tasks.json")?;

    let json_objects: Vec<String> = task_map
        .into_values()
        .map(Json::from)
        .map(Json::into)
        .collect();

    write_json_objects_to_file(&json_objects, file)?;

    Ok(())
}

pub(crate) fn read_task_map() -> Result<BTreeMap<u32, Task>, Box<dyn Error>> {
    let mut result = BTreeMap::new();

    use std::fs::File;

    let file = match File::open("tasks.json") {
        Ok(f) => f,
        Err(ref e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(BTreeMap::new());
        }
        Err(e) => return Err(Box::new(e)),
    };

    let stringified_json = crate::json::read_stringified_json_objects_from_file(&file)?;

    for object in stringified_json {
        let json = Json::try_from(object.as_str())?;

        let task = Task::try_from(json)?;

        result.insert(task.id(), task);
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
