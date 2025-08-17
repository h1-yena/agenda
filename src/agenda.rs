use crate::error::AgendaError;
use crate::task::{find_valid_id_from, read_task_map, write_task_map, Task, TaskStatus};
use std::collections::BTreeMap;

pub(crate) fn list(argument: &Option<String>) -> Result<(), AgendaError> {
    let task_list = read_task_map_with_domain_error("list")?;

    match argument {
        Some(argument) => {
            let filter_status = TaskStatus::from(argument.as_str());
            let filtered_values: Vec<&Task> = task_list
                .values()
                .filter(|&task| task.status() == filter_status)
                .collect();

            println!();
            println!(
                "There are {} tasks with that status on file.",
                filtered_values.len()
            );
            println!();

            for task in filtered_values {
                println!("{}", task);
            }

            Ok(())
        }
        None => {
            println!();
            println!("There are {} tasks on file.", task_list.len());
            println!();
            for task in task_list.values() {
                println!("{}", task);
            }

            Ok(())
        }
    }
}

pub(crate) fn mark_done(task_id: &u32) -> Result<(), AgendaError> {
    mark(task_id, TaskStatus::Done, "mark-done")?
}

pub(crate) fn mark_in_progress(task_id: &u32) -> Result<(), AgendaError> {
    mark(task_id, TaskStatus::InProgress, "mark-in-progress")?
}

pub(crate) fn delete(task_id: &u32) -> Result<(), AgendaError> {
    let mut task_list = read_task_map_with_domain_error("delete")?;

    match task_list.remove(task_id) {
        Some(task) => {
            println!("Successfully removed the following task");
            println!("{}", task);
            write_task_map(task_list).map_err(|e| AgendaError::OperationFailed {
                operation: "delete",
                reason: format!("Could not write tasks to file due to {}", e),
            })?;
            Ok(())
        }
        None => Err(AgendaError::OperationFailed {
            operation: "delete",
            reason: "Could not find task of that id on file.".to_string(),
        }
        .into()),
    }
}

pub(crate) fn update(task_id: &u32, description_to_change: &String) -> Result<(), AgendaError> {
    let mut task_list = read_task_map_with_domain_error("update")?;

    let task = task_list
        .remove(task_id)
        .ok_or(AgendaError::OperationFailed {
            operation: "update",
            reason: "Could not find task with provided id on file!".to_string(),
        })?;

    let updated_task = task.change_description(description_to_change.to_string());

    task_list.insert(updated_task.id(), updated_task.clone());

    Ok(match task_list.contains_key(&updated_task.id()) {
        true => {
            println!("The following task has been updated:");
            println!("{}", updated_task);
            write_task_map(task_list).map_err(|e| AgendaError::OperationFailed {
                operation: "update",
                reason: format!("Could not write tasks to file due to {}", e),
            })?;
        }
        false => {
            return Err(AgendaError::OperationFailed {
                operation: "update",
                reason: "Could not mark task as done.".to_string(),
            }
            .into());
        }
    })
}

pub(crate) fn add(description: &String) -> Result<(), AgendaError> {
    let mut task_list = read_task_map_with_domain_error("add")?;

    let new_task: Task = Task::new(find_valid_id_from(&task_list)?, description.clone());

    task_list.insert(new_task.id(), new_task.clone());

    match write_task_map(task_list) {
        Ok(_) => {
            println!("New task has been created!");
            println!("{}", new_task.clone());
            Ok(())
        }
        Err(e) => Err(AgendaError::OperationFailed {
            operation: "add",
            reason: format!("Could not write tasks to file due to {}", e),
        }),
    }
}
fn read_task_map_with_domain_error(
    operation_name: &'static str,
) -> Result<BTreeMap<u32, Task>, AgendaError> {
    read_task_map().map_err(|_e| AgendaError::OperationFailed {
        operation: operation_name,
        reason: format!("Could not read tasks from file due to {}", _e),
    })
}
fn mark(
    task_id: &u32,
    task_status: TaskStatus,
    operation: &'static str,
) -> Result<Result<(), AgendaError>, AgendaError> {
    let mut task_list = read_task_map_with_domain_error(operation)?;

    let task = task_list
        .remove(task_id)
        .ok_or(AgendaError::OperationFailed {
            operation,
            reason: "Could not find task with provided id on file!".to_string(),
        })?;

    let updated_task = task.change_status(task_status);

    task_list.insert(updated_task.id(), updated_task.clone());

    Ok(match task_list.contains_key(&updated_task.id()) {
        true => {
            println!("The following task has been updated:");
            println!("{}", updated_task);
            write_task_map(task_list).map_err(|e| AgendaError::OperationFailed {
                operation,
                reason: format!("Could not write tasks to file due to {}", e),
            })?;
            Ok(())
        }
        false => Err(AgendaError::OperationFailed {
            operation,
            reason: "Could not mark task as done.".to_string(),
        }
        .into()),
    })
}
