fn main() {
    let username = std::env::args().nth(1).expect("Must provide a GitHub username for correct functionality");
    println!("Username provided: @{}", username);
}