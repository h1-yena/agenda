use agenda::agenda::run;
fn main() {
    let args: Vec<String> = std::env::args().collect();


    if let Err(e) = run(args) {
        println!("Application error: {e}");
        std::process::exit(1);
    }


}
