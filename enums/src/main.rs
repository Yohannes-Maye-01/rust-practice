

// enum Option<i32>{      //this is built in it is present by defoult we dont need to write it but we have to know it
//     none,
//     some<i32>
// }
fn main(){
let five:Option<i32>=Option::Some(5);
let six:Option<i32>=plus_one(five); //Some(6)
let none:Option<i32>=plus_one(None); //None

if let Some(n)=six{
    println!("{:?}",n);
}else {
    panic!("not working")
}
}
fn plus_one(x :Option<i32>)->Option<i32>{
    match x{
        None=>None,
        Some(i)=>Some(i+1)
    }
}

// #[derive(Debug)]
// enum Message{
//     Quite,
//     Names{x:String,y:String,z:String},
//     Write(String),
//     Moves(i32,i32,i32),
//     Colors(i32,i32,i32)
// }
// fn main(){

//    let msgs:[Message;5]=[
//     Message::Quite ,
//    Message::Names{x:"yoni".to_string(),y:"bekele".to_string(),z:"selam".to_string()},
//    Message::Write("hand".to_string()),
//    Message::Moves(23,34,3),
//    Message::Colors(1,2,3),
//    ];
// for _msg in msgs{
//     msg_display(_msg);
// }
// }
// fn msg_display(msg : Message){
// println!{"{:?}",msg};
// }

// enum Message{
//     Quite,
//     Names{x:String,y:String,z:String},
//     Write(String),
//     Moves(i32,i32,i32),
//     Colors(i32,i32,i32)
// }
// fn main(){

//     let write:Message=Message::Write("hand writing".to_string());
//     let names:Message=Message::Names{x:"abebe".to_string(),y:"kebede".to_string(),z:"lema".to_string()};
//     let moves:Message=Message::Moves(32,4,3);
//     let colors:Message=Message::Colors(1,2,3);
//     println!{"{:?},{:?} ,{:?},{:?}",names,write,moves,colors};

// }
    


// enum E{
//     a,
//     b,
//     c=10,
//     d,
//     f,
    
// }

// fn main() {
//     println!{"{:?},{:?},{:?},{:?}",E::a as u8,E::b as u8,E::d as u8,E::f as u8};
// // 0,1,11,12
// }


// enum Ipadress{
//     IPv4(String),
//     IPv6(String)
// }

// fn main() {
//     let home=Ipadress::IPv4("127.34.56.0".to_string());
//     let school=Ipadress::IPv6("::127".to_string());
//     println!{"{:?},{:?}",home,school};
// }
