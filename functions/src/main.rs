
fn main(){
    print!("yes")
}
fn get_option(tp:u8)->Option<i32>{
      match tp{
        1=>{
             //todo
        }
        2=>{
            //todo
        }
        _=>{
            //to do
        }


      };

      never_return_fun()
}
fn never_return_fun() ->!{
    todo!("never return")
}

// fn main() {
//     add(2,5);
//     println!("Hello, world!");
// }
// fn add(x :i32 ,y :i32)->!{
//     panic!("get are here") //to make the println! unreachable
  
// }
//  //diverging fundtiond never retutn value the due to panic or infint loop or program end ! panic!(),unimplemented!(),todo!()
// //function are a block of reusable code that perform spesfic task
// // they presse the input ans return out put 