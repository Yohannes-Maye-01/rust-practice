

// fn main(){
// println!("the sum is {:?}",sum(4,6)); //10
// println!("the sum is {:?}",pro(4,6));// ()
// }
// fn sum(x:i32,y:i32)->i32{
// x+y
// }
// fn pro(x:i32,y:i32){
// x*y;// the ; block this the function from returning,b/se we didt asign the return type it take the the values defaolt which it unit/0/()
// }


// // expression return value size
// fn main(){
// let x=5;
// let y={
//     let squere=x*x;
//     let cube=squere*x;
//     squere+cube // this return this value to y and asign to y 
// };
// let z={
//     let a=4*x ;
//     a; // this does't return nothing so z will have unit size or o or ()
// };
// println!("the value of x is {:?}",x); // 5
// println!("the value of y is {:?}",y); //150
// println!("the value of z is {:?}",z);  // () or 0 or unit size
// }




// use std::mem::size_of_val;
// fn main(){
// let v:()=();
// assert_eq!(v,implicitly_unit_type());
// println!("the size of v is {}",size_of_val(&v));
// println!("the size of iplicitly_unit_type()  is {}",size_of_val(&implicitly_unit_type()));
// }

// fn implicitly_unit_type(){
//     println!(" from implicitly_unit_type");
// }
// use std::ops::{Range,RangeInclusive};
// fn main(){
// assert_eq!((1..5),Range{start:1, end:5});
// assert_eq!((1..=5),RangeInclusive::new(1,5));
// println!("scussed");
// }


// fn main(){
// for i in 'a'..='z'{
//     println!("{}",i as u8)
// }
// for i in -10 ..10{
//      println!("{}",i as i8)
// }
// }






// fn main(){
// assert!(0.1 as f32 +0.2 as f32 ==0.3 as f32); // this do'snt work with the defalt  f64 pressition
// assert!(0.2 +0.2 ==0.4); // work with f64 pressition
// assert!(0.1_f32 +0.2_f32 ==0.3_f32); // work with f64 pressition
// println!("scussed");
// }

// to cast data type you can use   //  as  f32 or _f32
// fn main(){
// assert_eq!(i8::MAX,127);
// assert_eq!(u8::MAX,255);
// assert_eq!(u8::MIN,0);
// assert_eq!(i8::MIN,-128);
// let x=12;
// let y=13;
// let s=i8::checked_add(x,y).unwrap();
// println!("scussed,sum is {}",s);
// }

// fn main(){
// assert_eq!(i8::MAX,127);
// assert_eq!(u8::MAX,255);
// assert_eq!(u8::MIN,0);
// assert_eq!(i8::MIN,-128);
// println!("scussed");
// }
 

// fn main(){
// //variable casting and geting the type
// let x=20_i32 as u8;
// println!("{}", type_of(&x))
// }

// fn type_of<T>(_:&T) ->String{
// format!("{}",std::any::type_name::<T>())
// }


// fn main(){
// //variable casting
// let x=20_u8 as u32;
// println!("{}",x)
// }


// fn main(){
// //destructuring
// let (x,y);

//  (x,..)=(1,2);
//   [y,..]=[4,5];


//   assert_eq!([x,y],[1,4]);

//     println!("yes");

// }










// fn main(){
//     //mutatiom

// let mut x=3;
// let mut x=x;
// x=7;


// //shadowing
// let a=12;
// let a=15;
// let y:i32=10;
// let y:&str="hellow";
// println!("yes");
// }










// fn main(){
//     let x=5;
//     {
//         let x=12;
//         assert_eq!(x-7,5);
//     }
//     assert_eq!(x+7,12);
//     let x=42;
//     println!("the value of x is {}",x);
// }















// fn scope2() {
//  define_x () 
// }
// fn define_x (){
//     let x:&str="hello";
// println!("the value of x is {}",x);
// }











// fn scope() {
//   let x:i32=5;
//   let y:i32=6;
//   {
    
//     println!("the value of x is {} the value of y is {}" ,x,y);
//   }
//    println!("the value of x is {} the value of y is {}", x,y);
// }

// fn mutt() {
//   let mut x:i32=2;
//   x=x+1;
//   assert_eq!(x,3);
//   println!("scuceed");
// }
