

// fn main(){
//    let s1=String::from("hellow");
//    let r1=&s1;
//    let ref r2=s1;
  
//    println!("{:?}",get_address(r1));
  
//    println!("{:?}",get_address(r2));
// }
// fn  get_address(r:&String)->String{
//   format!("{:p}",r)
// }


// fn main(){
//   let x=5;
//   let y=&x;
//   assert_eq!(*y,5);
//    println!("{:?} 's address is {:p}:" ,x,y);
// }



// fn main(){
//   let x=33;
//   let address=&x;
//    println!("{:?} 's address is {:p}:",x, address);
// }




// = note: the only appropriate formatting traits are:
//           - ``, which uses the `Display` trait
//           - `?`, which uses the `Debug` trait
//           - `e`, which uses the `LowerExp` trait
//           - `E`, which uses the `UpperExp` trait
//           - `o`, which uses the `Octal` trait
//           - `p`, which uses the `Pointer` trait
//           - `b`, which uses the `Binary` trait
//           - `x`, which uses the `LowerHex` trait
//           - `X`, which uses the `UpperHex` trait





//  *******Rule 2 ::the refference must be valid:the reffernece must point to existing or present value
// fn main(){
//   let x=dangle()
// }
// fn dangle()->String{
//   let s=String::from("hello")
//   // &s   // this will return invalide refferece since s will erase after the this scope 
//      s   // but we can return  the value 
// }// s will erased here ,end of scope


// fn main(){
//   let s1=String::from("hellow");
//    let r1=&s1;
//    let r2=&s1;
//    let r3=&s1;
//    let r4=&s1;// any number of immutable refference but
//     let mut s2=String::from("world"); 
//    let r=&mut s2;//one muttable refference
//    println!("{:?} {:?}",r1,r2);
//     println!("{:?}",r);

// }


//  *******Rule 1 ::we can either have any number of immutable refference or one mutteble refference
//  *******Rule 2 ::the refference must be valid

// fn main(){
//   let s1=String::from("hellow");
//    let r1=&s1;
//    let r2=&s1;
//    let r3=&s1;
//    let r4=&s1;// any number of immutable refference but
//     let mut s2=String::from("world"); 
//    let r=&mut s2;//one muttable refference
//    println!("{:?} {:?}",r1,r2);
//     println!("{:?}",r);

// }


// fn main(){
//   let mut s2=String::from("hellow");
//   {
//     let r1=&mut s2;
//      println!("{:?}",r1);
//   }
//    let r2=&mut s2;
//     println!("{:?}",r2);  //this it posible do to scope
//     // let mut s1=String::from("hellow");
//   // let r1=&mut s1;
//   //  let r2=&mut s1;
//   //  println!("{:?} {:?}",r1,r2); //this valilet  the value only have one muttablr reffernce
// }


// fn main(){
//   let mut s1=String::from("hellow");
//  change(&mut s1);
//    println!("{:?}",s1);
// }
// fn change(some_string:&mut String){
// some_string.push_str(", world!");
// }


// fn main(){
//   let s1=String::from("hellow");
//  let len=get_length(&s1);
//    println!("{:?} has length : {:?}",s1,len);
// }
// fn get_length(s:&String)->usize{
// s.len()
// }



// fn main(){
//   let t:(String,String)=(String::from("hellow"),String::from("world"));
//   let (s1,s2)=t.clone();//cuase s1,s2 own the values t is empty,so t should clone from t

//    println!("{:?}",s1);// t only access the first element
//     println!("{:?}",s2);
//      println!("{:?}",t);
// }






// fn main(){
//     struct Person{
//         name:String,
//         age:Box<u8>
//     }
// let person1:Person=Person{
// name:String::from("yohannes"),
// age:Box::new(24)
// };
// let Person{ref name ,ref age}=person1;
//  println!("{:?}",name);
//   println!("{:?}",age);
//   println!("{:?}",person1.age);
//   println!("{:?}",person1.name);
// }




// fn main(){
//     let x :Box<i32>=Box::new(10);
//     let y:Box<i32>=Box::new(20);
//     println!("{:?} {:?}",*x,*y);
// }





// fn main (){
//      let s1="hello,".to_string();
//      let mut s3=s1;
//     s3.push_str("world");
     
//     let mut s2:String=String::from("hello,");
//     s2.push_str("yohannes");
//     println!("{:?} ",s3);
//     println!("{:?} ",s2);
// }


// use std::mem::size_of_val;
// fn main(){
//     // let strin:(i32,i32,String)=(4,5,"hello".to_string());
//     let s1:&str="yohannes";
//     let s2:String="yohannes".to_string();
//     let s3:String=String::from("yohannes");
// println!("{:?} {:?}",s1,size_of_val(&s1));
//  println!("{:?} {:?}",s2,size_of_val(&s2));
// println!("{:?} {:?}",s3,size_of_val(&s3));

// //     let _clone=strin.clone();
// //    let sr:(i32,i32,&str)=(1,2,"hi");
// //    let copy=sr;
// //    println!("{:?} {:?}",sr,size_of_val(&sr));
// // println!("{:?} {:?}",copy,size_of_val(&copy));
// //  println!("{:?} {:?}",strin,size_of_val(&strin));
// // println!("{:?} {:?}",_clone,size_of_val(&_clone));
// }


// fn main(){
//    let sr=give_ownership();
//    let bytec=ownership();
// println!("{:?}",sr);
// println!("{:?}",bytec);
// }
// fn give_ownership()->String{
//     let greet=String::from("hello,brother");
//     let _c=greet.as_bytes()  ;//this clone new byte data with out touching the greet
//         greet
    
// }
// fn ownership()->Vec<u8>{
//     let greet=String::from("hello,brother");
//     let _c=greet.into_bytes();  //into_bytes() consume the data from greet and own and change it to  new byte data 
//         _c    // here there is no greet only _c
// }




// fn main(){
//     let s1:String=String::from("how are you ?");
//     let s2:String=take_ownership(s1);
//    println!("{:?}",s2); 
// }
// fn take_ownership(s:String)->String{
//     s
// }



// fn main(){
// let first=greeting();
// let f=first;
// let second=String::from("how are you ?");
// let third=second.clone();
// println!("{:?}",f);
// println!("{:?}",second);
// println!("{:?}",third);

// }
// fn greeting()->String{
// let first_string=String::from("hellow,my brother");
// first_string
// }




// fn main() {
// let s=String::from("hello");

// let d =take_ownership(s);
// let x=10;
// take_copy(x);
// println!("{:?}",d);
// }
// fn take_ownership(some_string:String) ->String {
  
//     some_string
// }
// fn take_copy(some_copy:i32){
//     println!("{}",some_copy);
// }
