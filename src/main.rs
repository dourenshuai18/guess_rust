use std::{fs::File, io};

fn main() {
    
    let res = open_file();
    println!("{:?}",res)
}
fn open_file() -> Result<File, io::Error>{
    let f = File::open("./hello.txt")?; 
    Ok(f)
}