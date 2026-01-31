#[derive(Debug)]
enum SheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}
fn main() {
    let row = vec![
        SheetCell::Int(3),
        SheetCell::Float(3.14),
        SheetCell::Text(String::from("PI"))
    ];
    println!("{:#?}",row);
}
