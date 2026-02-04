pub trait Summary {
    fn summarize(&self) -> String;
}

pub struct NewArticle {
    pub title: String,
    pub content: String,
    pub author: String,
}

impl NewArticle {
    pub fn new() -> Self {
        NewArticle {
            title: String::from("1"),
            content: String::from("1"),
            author: String::from("1"),
        }
    }
}
impl Summary for NewArticle {
    fn summarize(&self) -> String {
        format!("{},{},{}", self.title, self.author, self.content)
    }
}
pub struct Report {
    pub title: String,
    pub content: String,
    pub author: String,
}

impl Summary for Report {
    fn summarize(&self) -> String {
        format!("{},{},{}", self.title, self.author, self.content)
    }
}

pub fn notify<T>(item: T)
where
    T: Summary,
{
    println!("{}", item.summarize())
}
