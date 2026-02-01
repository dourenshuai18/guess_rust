use std::collections::HashMap;

fn main() {
    let mut dict = HashMap::new();
    let mut dict1: HashMap<&str, i32> = HashMap::new();

    
    dict1.insert("张三", 13);
    dict1.insert("李四", 90);

    dict.insert("name", dict1);
    for (k,v) in &dict {
        println!("{}:",k);
        for (k1,v1) in v {
            println!("  {{{}:{}}}",k1,v1);

        }
    }

}
