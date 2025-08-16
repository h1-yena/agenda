use crate::error::AgendaError;
use crate::task::{find_valid_id_from, read_task_map, write_task_map, Task};
use std::error::Error;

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
    let mut task_list = read_task_map().map_err(|_e| AgendaError::OperationFailed {
        operation: "delete",
        reason: format!("Could not read tasks from file due to {}", _e),
    })?;

    match task_list.remove(task_id) {
        Some(task) => {
            println!("Removed task: {task_id}");
            write_task_map(task_list)?;
            Ok(())
        }
        None => Err(AgendaError::OperationFailed {
            operation: "delete",
            reason: "Could not find task of that id on file.".to_string(),
        }
        .into()),
    }
}

pub(crate) fn update(task_id: &u32, description_to_change: &String) -> Result<(), Box<dyn Error>> {
    todo!("tried to update task {task_id} with the following description: {description_to_change}")
}

pub(crate) fn add(description: &String) -> Result<(), AgendaError> {
    let mut task_list = read_task_map().map_err(|_e| AgendaError::OperationFailed {
        operation: "add",
        reason: format!("Could not read tasks from file due to {}", _e),
    })?;

    let new_task: Task = Task::new(find_valid_id_from(&task_list)?, description.clone());

    println!("New task has been created! {:?}", new_task);

    task_list.insert(new_task.id(), new_task);

    match crate::task::write_task_map(task_list) {
        Ok(_) => Ok(()),
        Err(e) => Err(AgendaError::OperationFailed {
            operation: "add",
            reason: format!("Could not read tasks from file due to {}", e),
        }),
    }
}
