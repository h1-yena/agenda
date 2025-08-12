#![allow(unused)]
pub mod agenda {
    use std::collections::HashMap;
    use std::error::Error;
    use std::fmt::Debug;
    use std::time::{SystemTime};

    enum AgendaCommand {
        Add {
         description: String
        },
        Update{
            task_id: u32,
            updated_description: String
        },
        Delete(u32),
        MarkInProgress(u32),
        MarkDone(u32),
        List(Option<String>),
    }
    enum TaskStatus{
        Done,
        Todo,
        InProgress
    }
    pub struct Task{
        id: u32,
        description: String,
        status: TaskStatus,
        created_at: SystemTime,
        updated_at: SystemTime,

    }
     // {"id":"1","description":"Hello, World!","status":"in-progress","created_at":"231231279","updated_at":"4029384"}
     // iterate over string, find ", from there save all characters as a string until next"


     fn filter_json_line(content: &String) -> Result<Vec<String>, Box<dyn Error>>{
         let mut result: Vec<String> = Vec::new();

         result = content.trim()
             .split(|p| p == '"')
             .filter(|sub:&&str| !(**sub).contains("\"") && (**sub).len() == 1)
             .filter(|sub:&&str| !(**sub).contains("{") && (**sub).len() == 1)
             .filter(|sub:&&str| !(**sub).contains("}") && (**sub).len() == 1)
             .filter(|sub:&&str| !(**sub).contains(":") && (**sub).len() == 1)
             .filter(|sub:&&str| !(**sub).contains(",") && (**sub).len() == 1)
             .map(String::from)
             .collect::<Vec<String>>();

         if result.len().is_multiple_of(2){
             Ok(result)
         } else {
             panic!("Something went wrong with the json!!!")
         }
     }
     pub enum JSONTokens{
         Whitespace,
         Quote,
         Colon,
         OpenBrace,
         CloseBrace,
         Comma,


     }
    impl AgendaCommand {
        fn call(&self) -> Result<(), Box<dyn Error>> {
            match self {
                AgendaCommand::Add{description}
                    => add(description),
                AgendaCommand::Update {task_id, updated_description}
                    => update(task_id, updated_description),
                AgendaCommand::Delete(task_id)
                    => delete(task_id),
                AgendaCommand::MarkInProgress(task_id)
                    => mark_in_progress(task_id),
                AgendaCommand::MarkDone(task_id)
                    => mark_done(task_id),
                AgendaCommand::List(argument)
                    => list(argument)
            }
        }
        pub fn build(args: Vec<String>) -> Result<Self, Box<dyn Error>>{

            match args[1].to_lowercase().as_str(){
                "add" => {
                    if args.len() > 2{
                       Ok(AgendaCommand::Add {
                           description: args[2].clone()
                       })
                    } else {
                        println!("Please specify a description for the task.");
                        std::process::exit(1);
                    }
                }
                "update" =>{
                    if args.len() == 4 {
                        let task_id: u32 =  args[2].parse()?;

                        Ok(AgendaCommand::Update {
                            task_id,
                            updated_description: args[3].clone()
                        })
                    } else {
                        println!("Please specify a description for the task update.");
                        std::process::exit(1);
                    }
                }


                "delete" => {

                    if args.len() == 3 {

                        let task_id: u32 =  args[2].parse()?;
                        Ok(AgendaCommand::Delete(task_id))
                    } else {

                        println!("Please specify a task id for this operation.");
                        std::process::exit(1);
                    }
                },
                "mark-in-progress" => {

                    if args.len() == 3 {

                        let task_id: u32 =  args[2].parse()?;
                        Ok(AgendaCommand::MarkInProgress(task_id))
                    } else {

                        println!("Please specify a task id for this operation.");
                        std::process::exit(1);
                    }
                },
                "mark-done" => {

                    if args.len() == 3 {

                        let task_id: u32 =  args[2].parse()?;
                        Ok(AgendaCommand::MarkDone(task_id))
                    } else {

                        println!("Please specify a task id for this operation.");
                        std::process::exit(1);
                    }
                },
                "list" =>{
                    if args.len() == 3{
                        Ok(AgendaCommand::List(Some(args[2].clone())))
                    } else {
                        Ok(AgendaCommand::List(None))
                    }
                },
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

    fn list(argument: &Option<String>) ->Result<(), Box<dyn Error>>  {
        match argument {
            Some(argument) => todo!("tried to list tasks with filter {argument}"),
            None => todo!("tried to list task without a filter")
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
        todo!("tried to update task {task_id} with the following description: {description_to_change}")
    }

    pub(crate) fn add(description: &String) -> Result<(), Box<dyn Error>> {
        // get list of tasks
        // create new task with a free id
        // add task to tasklist

        let task_map: HashMap<u32, Task> = get_tasks().unwrap();



        Task {
            id: assign_id(),
            description: description.clone(),
            status: TaskStatus::Todo,
            created_at: SystemTime::now(),
            updated_at: SystemTime::now()
        }
    }
}
#[cfg(test)]
 mod test{
    use std::error::Error;
    use crate::agenda::{add, Task};
    use super::*;

    #[test]
    fn test_add() -> Result<(), Box<dyn Error>>{
        let description: String = String::from("Let this be a test task!");

        add(&description)



    }
 }