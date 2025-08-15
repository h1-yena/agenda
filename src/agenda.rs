use crate::error::AgendaError;
use crate::task::{read_task_map, Task, TaskStatus};
use std::error::Error;
use std::time::SystemTime;

pub(crate) fn list(argument: &Option<String>) -> Result<(), Box<dyn Error>> {
    match argument {
        Some(argument) => todo!("tried to list tasks with filter {argument}"),
        None => todo!("tried to list task without a filter"),
    }
}

pub(crate) fn mark_done(task_id: &u32) -> Result<(), Box<dyn Error>> {
    todo!("tried to mark as done task {task_id}")
}

pub(crate) fn mark_in_progress(task_id: &u32) -> Result<(), Box<dyn Error>> {
    todo!("tried to mark in progress task {task_id}")
}

pub(crate) fn delete(task_id: &u32) -> Result<(), Box<dyn Error>> {
    todo!("tried to delete task {task_id}")
}

pub(crate) fn update(task_id: &u32, description_to_change: &String) -> Result<(), Box<dyn Error>> {
    todo!("tried to update task {task_id} with the following description: {description_to_change}")
}

pub(crate) fn add(description: &String) -> Result<(), AgendaError> {
    let mut task_list = read_task_map().map_err(|_e| AgendaError::OperationFailed {
        operation: "add",
        reason: "Could not read tasks from file.".to_string(),
    })?;

    let now = SystemTime::now();

    let new_task: Task = Task {
        id: crate::task::find_valid_id_from(&task_list),
        description: description.clone(),
        status: TaskStatus::ToDo,
        created_at: now,
        updated_at: now,
    };

    println!("New task has been created! {:?}", new_task);

    task_list.insert(new_task.id, new_task);

    match crate::task::write_task_map(task_list) {
        Ok(_) => Ok(()),
        Err(e) => Err(AgendaError::OperationFailed {
            operation: "add",
            reason: "Could not write tasks to file".to_string(),
        }),
    }
}
