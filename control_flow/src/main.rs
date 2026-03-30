

fn main() {
   let mut count=0;
   for i in 0..100{
    if i==3{
        count+=1;
        continue;
    };
    println!("{}",i);
    if i==5{
       break;
    }
}
 

}


// fn main() {
//    let mut n=0;
//    for i in 0..100{
//     if i!=66{
//         n+=1;
//         continue;
//     };
//     break;
// }
//  println!("{}",n);

// }



// fn main() {
//    let arr:[i32;5]=[1,2,3,4,5];
//    for (i,v) in arr.iter().enumerate(){
//     println!("{} ,{}",i,v)
//    }
// }
