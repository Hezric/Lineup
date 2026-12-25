fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (output, code) = lineup::cli::execute(&args);
    println!("{output}");
    std::process::exit(code);
}
