#![allow(unused)]
mod agenda {
    use std::error::Error;

    pub fn run(args: Vec<String>) -> Result<(), Box<dyn Error>> {

        match args[1].as_str(){
            "add" => add(&args[2])?,
            "update" => update(&args[2], &args[3])?,
            "delete" => delete(&args[2])?,
            "mark-in-progress" => mark_in_progress(&args[2])?,
            "mark-done" => mark_done(&args[2])?,
            "list" => list(Option::from(&args[3]))?,
            _ => {
                println!("Error!");
                std::process::exit(1);
            }
        }

        Ok(())
    }

    fn list(argument: Option<&String>) ->Result<(), Box<dyn Error>>  {
        todo!()
    }

    fn mark_done(task_id: &String) -> Result<(), Box<dyn Error>> {
        todo!()
    }

    fn mark_in_progress(task_id: &String) -> Result<(), Box<dyn Error>> {
        todo!()
    }

    fn delete(task_id: &String) -> Result<(), Box<dyn Error>> {
        todo!()
    }

    fn update(task_id: &String, description_to_change: &String) -> Result<(), Box<dyn Error>> {
        todo!()
    }

    fn add(description: &String) -> Result<(), Box<dyn Error>> {
        todo!()
    }
}