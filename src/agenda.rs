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
    todo!("tried to delete task {task_id}")
}

pub(crate) fn update(task_id: &u32, description_to_change: &String) -> Result<(), Box<dyn Error>> {
    todo!("tried to update task {task_id} with the following description: {description_to_change}")
}

pub(crate) fn add(description: &String) -> Result<(), Box<dyn Error>> {
    // get list of tasks
    // create new task with a free id
    // add task to tasklist
    todo!()
}
