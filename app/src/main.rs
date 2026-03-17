use serialize_macros::ToJson;
use serialize_macro_traits::ToJson;

#[derive(ToJson)]
struct User {
    id: String,
    age: i32,
}

fn main() {
    let user = User {
        id: String::from("Hey there"),
        age: 10,
    };

    // we should be able to serialize this in the json
    // println!("Hello, world!");

    let s = user.to_json();
    println!("{}", s);
}
