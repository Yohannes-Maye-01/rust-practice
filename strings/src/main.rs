








// fn main() {
//     let mut s:String=String::from("hellow,world!");
//     // let s1=s[0];/* imposible this must be slice,to get a single value 
//     // 1. use slice 
//     // 2. the range  like &s[0..1];,or &s[0..=1];*/
//     let s1=&s[0..1];
//     let s1=&s[0..=1];
//      println!("s[0] ={:?} ",s1); //no ownership transferd
//         println!("s[0:2] ={:?} ",s2);
  
// }






// fn main() {
//     let  s1:String=String::from("hellow,world!");
//     let s2:&str="hey,how are you?";
//     greet1(s1.clone());// we have to clone it to get it bellow
//     greet1(s2.to_string());  // or we can   // &str ->string
//     greet1(String::from(s2));   // &str ->string
//     greet2(s1.as_str()); //or we can  &string->&str
//     greet2(&s1);        // &string->&str
//     greet2(s2);
//  println!("{:?} ",s1);// we have clone S1 to get it here  greet1(s1.clone());
//   println!("{:?} ",s2);
// }
// fn greet1(s:String){
//       println!("{:?} ",s);
// }
// fn greet2(s: &str){
//       println!("{:?} ",s);
// }


// fn main() {
//     let s1:String=String::from("hellow ,");
//     let  s2=String::from("world");
//     let  s3=String::from("!");
// // to concatinate these
//   let s4:String=s1 + &s2 +s3.as_str() ; // S1 the ownership goes  s4 : S1 must be string type
// // string= string + string_slice +  string_slice +string_slice
// // to make string slice we can use &s or s.as_str()

//         // println!("{:?} ",s1); // this is errror  S1 the ownership goes  s4 
//          println!("{:?} ",s2); // other must be &str type or string slice type
//           println!("{:?} ",s4);
  
// }


// fn main() {
//     let mut s:String=String::from("hellow,world!");
//   let s1=s.replace("world!","abebe");
//      println!("{:?} ",s1); //no ownership transferd
//         println!("{:?} ",s);
  
// }




// fn main() {
//     let mut s:String=String::from("");
//     s.push_str("hello ");//push_str() to push string
//      s.push(',');//push to push() char
//      s+="how "; //to push word
//      s.push_str("are  ");
//      s+="you ";
//      s+=" ?";  //to push word to cocatinate thy must have the same type string ==astring
    
//      println!("{:?} ",s);
  
// }



// fn main() {
//     let mut s:String=String::from("");
//     s.push_str("hello,worlld");//push_str() to push string
//      s.push('!');//push to push() char
//      println!("{:?} ",s);
  
// }





















// fn main() {
//     let s1:Box<&str>="hellow Box".into();
//     let s2:&str="hellow &str";
//     greeting(&s1);//we use & to make it string slice
//     greeting(s2 );// we dont use & becouse it self is a string slice
//     println!("s1:{:?}   s2:{:?} ",s1,s2); 
//     println!("s1 ponter:{:p}   s2 ponter:{:p} ",s1,s2); 
  
// }
// fn greeting(s :&str){
// println!("{:?} ",s);
// }
/*$str this is also called string slice. it is effitient,read only or view only,
lithtweight, imutable . this are refference to the string .it is refference no 
ownership.it contain refference type.
******
*ptr*
*****
*len*
*/
/* Sting is mutable,read and write,for huge data,it has owenrship
*/